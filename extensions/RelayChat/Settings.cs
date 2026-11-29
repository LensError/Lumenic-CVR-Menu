using System;
using MelonLoader;

namespace RelayChat
{
    public enum ChatRequestPolicy
    {
        FriendsOnly = 0,
        Everyone = 1,
        Nobody = 2
    }

    internal static class Settings
    {
        public const string DefaultRelayUrl = "wss://relaychat-worker.lenserror.workers.dev";

        private static MelonPreferences_Category _category;
        private static MelonPreferences_Entry<bool> _hasCompletedSetup;
        private static MelonPreferences_Entry<string> _relayUrl;
        private static MelonPreferences_Entry<int> _requestPolicy;
        private static MelonPreferences_Entry<bool> _joinPublicRoom;
        private static MelonPreferences_Entry<bool> _publicNotifications;
        private static MelonPreferences_Entry<bool> _privateNotifications;
        private static MelonPreferences_Entry<bool> _privateHudIcon;
        private static MelonPreferences_Entry<bool> _publicHudIcon;
        private static MelonPreferences_Entry<bool> _privateSound;
        private static MelonPreferences_Entry<bool> _publicSound;
        private static MelonPreferences_Entry<float> _soundVolume;
        private static MelonPreferences_Entry<string> _displayNameOverride;
        private static MelonPreferences_Entry<bool> _padMessages;
        private static MelonPreferences_Entry<string> _blockedHashes;

        public static event Action OnSettingsChanged;

        public static bool HasCompletedSetup => _hasCompletedSetup?.Value ?? false;
        public static string RelayUrl => _relayUrl?.Value ?? DefaultRelayUrl;
        public static ChatRequestPolicy RequestPolicy => ClampPolicy(_requestPolicy?.Value ?? 0);
        public static bool JoinPublicRoom => _joinPublicRoom?.Value ?? false;
        public static bool PublicNotifications => _publicNotifications?.Value ?? false;
        public static bool PrivateNotifications => _privateNotifications?.Value ?? true;
        public static bool PrivateHudIcon => _privateHudIcon?.Value ?? true;
        public static bool PublicHudIcon => _publicHudIcon?.Value ?? false;
        public static bool PrivateSound => _privateSound?.Value ?? true;
        public static bool PublicSound => _publicSound?.Value ?? false;
        public static float SoundVolume => Math.Max(0.05f, Math.Min(1.0f, _soundVolume?.Value ?? 0.55f));
        public static string DisplayNameOverride => _displayNameOverride?.Value ?? string.Empty;
        public static bool PadMessages => _padMessages?.Value ?? true;
        public static string BlockedHashesRaw => _blockedHashes?.Value ?? string.Empty;

        private static MelonPreferences_Entry<T> CreateHiddenEntry<T>(
            string identifier,
            T defaultValue,
            string displayName)
            => _category.CreateEntry(identifier, defaultValue, displayName, description: null, is_hidden: true, dont_save_default: false);

        public static void Init()
        {
            // Hidden from external MelonPreferences UIs (UIExpansionKit, LumenicMenu Mod Settings, etc.);
            // managed exclusively via RelayChat's in-menu Settings tab.
            _category = MelonPreferences.CreateCategory("RelayChat", "RelayChat", is_hidden: true, should_save: true);
            _hasCompletedSetup = CreateHiddenEntry("HasCompletedSetup", false, "Completed First-Time Setup");
            _relayUrl = CreateHiddenEntry("RelayUrl", DefaultRelayUrl, "Relay WebSocket URL (wss://...)");
            _requestPolicy = CreateHiddenEntry("RequestPolicy", (int)ChatRequestPolicy.FriendsOnly, "Incoming Chat Requests (0=Friends, 1=Everyone, 2=Nobody)");
            _joinPublicRoom = CreateHiddenEntry("JoinPublicRoom", false, "Opt-In Public Chat Room");
            _publicNotifications = CreateHiddenEntry("PublicNotifications", false, "Public Room Notifications");
            _privateNotifications = CreateHiddenEntry("PrivateNotifications", true, "Private DM & Request Notifications");
            _privateHudIcon = CreateHiddenEntry("PrivateHudIcon", true, "Private DM & Request HUD Icon");
            _publicHudIcon = CreateHiddenEntry("PublicHudIcon", false, "Public Lounge HUD Icon");
            _privateSound = CreateHiddenEntry("PrivateSound", true, "Private DM & Request Sound");
            _publicSound = CreateHiddenEntry("PublicSound", false, "Public Lounge Sound");
            _soundVolume = CreateHiddenEntry("SoundVolume", 0.55f, "Notification Sound Volume");
            _displayNameOverride = CreateHiddenEntry("DisplayNameOverride", string.Empty, "Display Name Override (blank = CVR username)");
            _padMessages = CreateHiddenEntry("PadMessages", true, "Pad Encrypted Messages to Fixed Buckets");
            _blockedHashes = CreateHiddenEntry("BlockedUserHashes", string.Empty, "Locally Blocked User Hashes (comma-separated)");
        }

        public static void CompleteSetup(
            ChatRequestPolicy policy,
            bool joinPublicRoom,
            bool publicNotifications,
            bool privateNotifications,
            bool privateHudIcon,
            bool publicHudIcon,
            bool privateSound,
            bool publicSound,
            float soundVolume,
            string relayUrl)
        {
            if (_hasCompletedSetup == null)
                return;

            _requestPolicy.Value = (int)policy;
            _joinPublicRoom.Value = joinPublicRoom;
            _publicNotifications.Value = joinPublicRoom && publicNotifications;
            _privateNotifications.Value = privateNotifications;
            _privateHudIcon.Value = privateHudIcon;
            _publicHudIcon.Value = joinPublicRoom && publicHudIcon;
            _privateSound.Value = privateSound;
            _publicSound.Value = joinPublicRoom && publicSound;
            _soundVolume.Value = Math.Max(0.05f, Math.Min(1.0f, soundVolume));
            if (!string.IsNullOrWhiteSpace(relayUrl))
                _relayUrl.Value = NormalizeRelayUrl(relayUrl);
            _hasCompletedSetup.Value = true;
            Save();
        }

        public static void SetRelayUrl(string url)
        {
            if (_relayUrl == null)
                return;
            _relayUrl.Value = NormalizeRelayUrl(url);
            Save();
        }

        public static void SetRequestPolicy(ChatRequestPolicy policy)
        {
            if (_requestPolicy == null)
                return;
            _requestPolicy.Value = (int)policy;
            Save();
        }

        public static void SetJoinPublicRoom(bool enabled)
        {
            if (_joinPublicRoom == null)
                return;
            _joinPublicRoom.Value = enabled;
            Save();
        }

        public static void SetPublicNotifications(bool enabled)
        {
            if (_publicNotifications == null)
                return;
            _publicNotifications.Value = enabled;
            Save();
        }

        public static void SetPrivateNotifications(bool enabled)
        {
            if (_privateNotifications == null)
                return;
            _privateNotifications.Value = enabled;
            Save();
        }

        public static void SetPrivateHudIcon(bool enabled)
        {
            if (_privateHudIcon == null)
                return;
            _privateHudIcon.Value = enabled;
            Save();
        }

        public static void SetPublicHudIcon(bool enabled)
        {
            if (_publicHudIcon == null)
                return;
            _publicHudIcon.Value = enabled;
            Save();
        }

        public static void SetPrivateSound(bool enabled)
        {
            if (_privateSound == null)
                return;
            _privateSound.Value = enabled;
            Save();
        }

        public static void SetPublicSound(bool enabled)
        {
            if (_publicSound == null)
                return;
            _publicSound.Value = enabled;
            Save();
        }

        public static void SetSoundVolume(float volume)
        {
            if (_soundVolume == null)
                return;
            _soundVolume.Value = Math.Max(0.05f, Math.Min(1.0f, volume));
            Save();
        }

        public static void SetDisplayNameOverride(string name)
        {
            if (_displayNameOverride == null)
                return;
            string cleaned = (name ?? string.Empty).Trim();
            if (cleaned.Length > 28)
                cleaned = cleaned.Substring(0, 28);
            _displayNameOverride.Value = cleaned;
            Save();
        }

        public static void SetPadMessages(bool enabled)
        {
            if (_padMessages == null)
                return;
            _padMessages.Value = enabled;
            Save();
        }

        public static void SetBlockedHashesRaw(string csv)
        {
            if (_blockedHashes == null)
                return;
            _blockedHashes.Value = csv ?? string.Empty;
            Save();
        }

        public static string PolicyToWireString(ChatRequestPolicy policy)
        {
            return policy switch
            {
                ChatRequestPolicy.Everyone => "everyone",
                ChatRequestPolicy.Nobody => "none",
                _ => "friends"
            };
        }

        public static string NormalizeRelayUrl(string raw)
        {
            string trimmed = (raw ?? string.Empty).Trim().TrimEnd('/');
            if (string.IsNullOrEmpty(trimmed))
                return DefaultRelayUrl;

            if (trimmed.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
                trimmed = "wss://" + trimmed.Substring("https://".Length);
            else if (trimmed.StartsWith("http://", StringComparison.OrdinalIgnoreCase))
                trimmed = "ws://" + trimmed.Substring("http://".Length);
            else if (!trimmed.StartsWith("wss://", StringComparison.OrdinalIgnoreCase) &&
                     !trimmed.StartsWith("ws://", StringComparison.OrdinalIgnoreCase))
                trimmed = "wss://" + trimmed;

            return trimmed;
        }

        public static bool IsValidRelayUrl(string url)
        {
            if (string.IsNullOrWhiteSpace(url))
                return false;
            if (!Uri.TryCreate(url, UriKind.Absolute, out Uri uri))
                return false;
            if (string.IsNullOrWhiteSpace(uri.Host))
                return false;
            if (string.Equals(uri.Host, "chat.yourdomain.com", StringComparison.OrdinalIgnoreCase))
                return false;

            if (string.Equals(uri.Scheme, "wss", StringComparison.OrdinalIgnoreCase))
                return true;

            // Plaintext ws:// is only allowed for local loopback development.
            if (string.Equals(uri.Scheme, "ws", StringComparison.OrdinalIgnoreCase))
                return uri.IsLoopback;

            return false;
        }

        private static ChatRequestPolicy ClampPolicy(int raw)
        {
            if (raw < 0 || raw > 2)
                return ChatRequestPolicy.FriendsOnly;
            return (ChatRequestPolicy)raw;
        }

        private static void Save()
        {
            MelonPreferences.Save();
            OnSettingsChanged?.Invoke();
        }
    }
}
