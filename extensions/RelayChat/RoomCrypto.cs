using System;
using System.IO;
using System.Security.Cryptography;
using System.Text;
using Newtonsoft.Json;

namespace RelayChat
{
    internal static class RoomCrypto
    {
        private const byte EnvelopeVersion = 0x01;
        private const int KeyBytes = 32;
        private const int IvBytes = 16;
        private const int MacBytes = 32;
        private const int BucketSize = 256;

        public static readonly byte[] PublicLoungeKey = ComputeSha256("relaychat-public-lounge-v1");

        public static byte[] GenerateRoomKey()
        {
            byte[] key = new byte[KeyBytes];
            using (var rng = RandomNumberGenerator.Create())
            {
                rng.GetBytes(key);
            }
            return key;
        }

        public static string EncodeRoomKey(byte[] key)
        {
            return ToBase64Url(key);
        }

        public static bool TryDecodeRoomKey(string code, out byte[] key)
        {
            key = null;
            if (string.IsNullOrWhiteSpace(code))
                return false;

            string cleaned = code.Trim();
            if (cleaned.StartsWith("RC1:", StringComparison.OrdinalIgnoreCase))
                cleaned = cleaned.Substring(4).Trim();

            if (!TryFromBase64Url(cleaned, out byte[] raw) || raw.Length != KeyBytes)
                return false;

            key = raw;
            return true;
        }

        public static string DeriveRoomId(byte[] roomKey)
        {
            return ToBase64Url(ComputeTaggedHash("rc-room-v1:", roomKey));
        }

        public static string DeriveUserHash(string cvrUserId)
        {
            byte[] idBytes = Encoding.UTF8.GetBytes(cvrUserId ?? string.Empty);
            return ToBase64Url(ComputeTaggedHash("rc-user-v1:", idBytes));
        }

        public static string DeriveSafetyCode(byte[] roomKey)
        {
            byte[] hash = ComputeTaggedHash("rc-safety-v1:", roomKey);
            return $"{hash[0]:X2}{hash[1]:X1}-{hash[2]:X2}{hash[3]:X1}";
        }

        public static string EncryptRoomPayload(byte[] roomKey, string roomId, string plaintextJson, bool padToBucket)
        {
            byte[] encKey = ComputeHmac(roomKey, "rc-enc-v1");
            byte[] macKey = ComputeHmac(roomKey, "rc-mac-v1");

            byte[] utf8 = Encoding.UTF8.GetBytes(plaintextJson ?? string.Empty);
            if (utf8.Length > 4096)
                throw new InvalidOperationException("Message payload too large.");

            int rawLen = 2 + utf8.Length;
            int totalLen = padToBucket ? ((rawLen + BucketSize - 1) / BucketSize) * BucketSize : rawLen;
            byte[] framed = new byte[totalLen];
            framed[0] = (byte)((utf8.Length >> 8) & 0xFF);
            framed[1] = (byte)(utf8.Length & 0xFF);
            Buffer.BlockCopy(utf8, 0, framed, 2, utf8.Length);

            if (totalLen > rawLen)
            {
                byte[] pad = new byte[totalLen - rawLen];
                using (var rng = RandomNumberGenerator.Create())
                {
                    rng.GetBytes(pad);
                }
                Buffer.BlockCopy(pad, 0, framed, rawLen, pad.Length);
            }

            byte[] iv = new byte[IvBytes];
            using (var rng = RandomNumberGenerator.Create())
            {
                rng.GetBytes(iv);
            }

            byte[] ciphertext;
            using (var aes = Aes.Create())
            {
                aes.KeySize = 256;
                aes.Mode = CipherMode.CBC;
                aes.Padding = PaddingMode.PKCS7;
                aes.Key = encKey;
                aes.IV = iv;

                using (var ms = new MemoryStream())
                using (var cs = new CryptoStream(ms, aes.CreateEncryptor(), CryptoStreamMode.Write))
                {
                    cs.Write(framed, 0, framed.Length);
                    cs.FlushFinalBlock();
                    ciphertext = ms.ToArray();
                }
            }

            byte[] tag = ComputeEnvelopeMac(macKey, roomId, iv, ciphertext);

            byte[] packet = new byte[1 + IvBytes + MacBytes + ciphertext.Length];
            packet[0] = EnvelopeVersion;
            Buffer.BlockCopy(iv, 0, packet, 1, IvBytes);
            Buffer.BlockCopy(tag, 0, packet, 1 + IvBytes, MacBytes);
            Buffer.BlockCopy(ciphertext, 0, packet, 1 + IvBytes + MacBytes, ciphertext.Length);

            return Convert.ToBase64String(packet);
        }

        public static bool TryDecryptRoomPayload(byte[] roomKey, string roomId, string base64Blob, out string plaintextJson)
        {
            plaintextJson = null;
            if (roomKey == null || roomKey.Length != KeyBytes || string.IsNullOrWhiteSpace(base64Blob))
                return false;

            byte[] packet;
            try
            {
                packet = Convert.FromBase64String(base64Blob);
            }
            catch
            {
                return false;
            }

            int headerLen = 1 + IvBytes + MacBytes;
            if (packet.Length <= headerLen || packet[0] != EnvelopeVersion)
                return false;

            byte[] iv = new byte[IvBytes];
            byte[] tag = new byte[MacBytes];
            byte[] ciphertext = new byte[packet.Length - headerLen];

            Buffer.BlockCopy(packet, 1, iv, 0, IvBytes);
            Buffer.BlockCopy(packet, 1 + IvBytes, tag, 0, MacBytes);
            Buffer.BlockCopy(packet, headerLen, ciphertext, 0, ciphertext.Length);

            byte[] encKey = ComputeHmac(roomKey, "rc-enc-v1");
            byte[] macKey = ComputeHmac(roomKey, "rc-mac-v1");

            byte[] expectedTag = ComputeEnvelopeMac(macKey, roomId, iv, ciphertext);
            if (!FixedTimeEquals(tag, expectedTag))
                return false;

            try
            {
                byte[] framed;
                using (var aes = Aes.Create())
                {
                    aes.KeySize = 256;
                    aes.Mode = CipherMode.CBC;
                    aes.Padding = PaddingMode.PKCS7;
                    aes.Key = encKey;
                    aes.IV = iv;

                    using (var ms = new MemoryStream(ciphertext))
                    using (var cs = new CryptoStream(ms, aes.CreateDecryptor(), CryptoStreamMode.Read))
                    using (var outMs = new MemoryStream())
                    {
                        cs.CopyTo(outMs);
                        framed = outMs.ToArray();
                    }
                }

                if (framed.Length < 2)
                    return false;

                int msgLen = (framed[0] << 8) | framed[1];
                if (msgLen < 0 || 2 + msgLen > framed.Length)
                    return false;

                plaintextJson = Encoding.UTF8.GetString(framed, 2, msgLen);
                return true;
            }
            catch
            {
                return false;
            }
        }

        private static byte[] ComputeEnvelopeMac(byte[] macKey, string roomId, byte[] iv, byte[] ciphertext)
        {
            byte[] roomBytes = Encoding.UTF8.GetBytes(roomId ?? string.Empty);
            using (var hmac = new HMACSHA256(macKey))
            {
                byte[] combined = new byte[1 + roomBytes.Length + iv.Length + ciphertext.Length];
                combined[0] = EnvelopeVersion;
                Buffer.BlockCopy(roomBytes, 0, combined, 1, roomBytes.Length);
                Buffer.BlockCopy(iv, 0, combined, 1 + roomBytes.Length, iv.Length);
                Buffer.BlockCopy(ciphertext, 0, combined, 1 + roomBytes.Length + iv.Length, ciphertext.Length);
                return hmac.ComputeHash(combined);
            }
        }

        private static byte[] ComputeHmac(byte[] key, string domain)
        {
            using (var hmac = new HMACSHA256(key))
            {
                return hmac.ComputeHash(Encoding.UTF8.GetBytes(domain));
            }
        }

        private static byte[] ComputeTaggedHash(string tag, byte[] data)
        {
            byte[] tagBytes = Encoding.UTF8.GetBytes(tag);
            byte[] combined = new byte[tagBytes.Length + data.Length];
            Buffer.BlockCopy(tagBytes, 0, combined, 0, tagBytes.Length);
            Buffer.BlockCopy(data, 0, combined, tagBytes.Length, data.Length);
            using (var sha = SHA256.Create())
            {
                return sha.ComputeHash(combined);
            }
        }

        private static byte[] ComputeSha256(string text)
        {
            using (var sha = SHA256.Create())
            {
                return sha.ComputeHash(Encoding.UTF8.GetBytes(text));
            }
        }

        private static bool FixedTimeEquals(byte[] a, byte[] b)
        {
            if (a == null || b == null || a.Length != b.Length)
                return false;
            int diff = 0;
            for (int i = 0; i < a.Length; i++)
                diff |= a[i] ^ b[i];
            return diff == 0;
        }

        public static string ToBase64Url(byte[] bytes)
        {
            return Convert.ToBase64String(bytes).TrimEnd('=').Replace('+', '-').Replace('/', '_');
        }

        public static bool TryFromBase64Url(string input, out byte[] bytes)
        {
            bytes = null;
            if (string.IsNullOrWhiteSpace(input))
                return false;

            string s = input.Replace('-', '+').Replace('_', '/');
            switch (s.Length % 4)
            {
                case 2: s += "=="; break;
                case 3: s += "="; break;
                case 1: return false;
            }

            try
            {
                bytes = Convert.FromBase64String(s);
                return true;
            }
            catch
            {
                return false;
            }
        }
    }

    /// <summary>
    /// Ephemeral in-RAM RSA-2048 identity used only to encrypt/decrypt incoming chat room invites.
    /// Regenerated every launch; never persisted to disk.
    /// </summary>
    internal sealed class SessionRsaIdentity : IDisposable
    {
        private sealed class WirePublicKey
        {
            [JsonProperty("n")] public string Modulus;
            [JsonProperty("e")] public string Exponent;
        }

        private readonly RSA _rsa;

        public string PublicKeyBase64 { get; }

        public SessionRsaIdentity()
        {
            _rsa = RSA.Create(2048);

            RSAParameters pub = _rsa.ExportParameters(false);
            string json = JsonConvert.SerializeObject(new WirePublicKey
            {
                Modulus = Convert.ToBase64String(pub.Modulus),
                Exponent = Convert.ToBase64String(pub.Exponent)
            });
            PublicKeyBase64 = Convert.ToBase64String(Encoding.UTF8.GetBytes(json));
        }

        public static bool TryEncryptForPeer(string peerPublicKeyBase64, string plaintextJson, out string encryptedBase64)
        {
            encryptedBase64 = null;
            if (string.IsNullOrWhiteSpace(peerPublicKeyBase64) || string.IsNullOrWhiteSpace(plaintextJson))
                return false;

            try
            {
                string json = Encoding.UTF8.GetString(Convert.FromBase64String(peerPublicKeyBase64));
                var wire = JsonConvert.DeserializeObject<WirePublicKey>(json);
                if (wire == null || string.IsNullOrEmpty(wire.Modulus) || string.IsNullOrEmpty(wire.Exponent))
                    return false;

                var parameters = new RSAParameters
                {
                    Modulus = Convert.FromBase64String(wire.Modulus),
                    Exponent = Convert.FromBase64String(wire.Exponent)
                };

                // Validate RSA modulus (1024..4096-bit) and public exponent bounds.
                if (parameters.Modulus.Length < 128 || parameters.Modulus.Length > 512 || parameters.Exponent.Length < 1 || parameters.Exponent.Length > 8)
                    return false;

                using (var peerRsa = RSA.Create())
                {
                    peerRsa.ImportParameters(parameters);
                    byte[] data = Encoding.UTF8.GetBytes(plaintextJson);
                    byte[] encrypted = peerRsa.Encrypt(data, RSAEncryptionPadding.OaepSHA256);
                    encryptedBase64 = Convert.ToBase64String(encrypted);
                    return true;
                }
            }
            catch (Exception ex)
            {
                MelonLoader.MelonLogger.Warning($"[RelayChat] TryEncryptForPeer failed: {ex.GetType().Name}: {ex.Message}");
                return false;
            }
        }

        public bool TryDecrypt(string encryptedBase64, out string plaintextJson)
        {
            plaintextJson = null;
            if (string.IsNullOrWhiteSpace(encryptedBase64))
                return false;

            try
            {
                byte[] cipher = Convert.FromBase64String(encryptedBase64);
                byte[] plain = _rsa.Decrypt(cipher, RSAEncryptionPadding.OaepSHA256);
                plaintextJson = Encoding.UTF8.GetString(plain);
                return true;
            }
            catch
            {
                return false;
            }
        }

        public void Dispose()
        {
            _rsa?.Dispose();
        }
    }
}
