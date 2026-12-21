using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Threading;
using Newtonsoft.Json;

namespace LumenicMenu.Bridge;

internal sealed class MediaBridgeSnapshot
{
    public bool supported;
    public bool has_session;
    public string title = string.Empty;
    public string artist = string.Empty;
    public string album = string.Empty;
    public string source = string.Empty;
    public string playback_state = string.Empty;
    public string art_key = string.Empty;
    public int position_secs;
    public int duration_secs;

    [JsonIgnore]
    public byte[] art_bytes;
}

/// <summary>
/// Hosts the optional .NET Framework SMTC reader outside Unity Mono. If the helper cannot
/// launch, for example under Proton, callers retain the native media-key fallback.
/// The helper runs only while the Main Menu is visible, is spawned off the main thread,
/// and exits on its own when this process goes away (stdin EOF).
/// </summary>
internal sealed class MediaBridgeService : IDisposable
{
    private const string ResourceName = "LumenicMediaBridge.exe";
    private const string HelperPrefix = "LumenicMediaBridge-";
    private const int MaxFailedStarts = 3;
    private const int RetryCooldownMs = 5000;
    private const double HealthyRunSeconds = 30.0;

    private static readonly object ExtractLock = new object();

    private readonly object _lock = new object();
    private readonly Action _onChanged;
    private Process _process;
    private MediaBridgeSnapshot _snapshot = new MediaBridgeSnapshot();
    private string _helperPath;
    private string _lastArtId = string.Empty;
    private byte[] _lastArtBytes;
    // Bumped on every start and stop so a superseded reader thread can never publish or restart.
    private int _generation;
    private bool _active;
    private bool _disabled;
    private bool _disposed;
    private int _failedStarts;
    private DateTime _startedUtc;

    public MediaBridgeService(Action onChanged)
    {
        _onChanged = onChanged;
        _disabled = IsProtonOrWine();
    }

    public MediaBridgeSnapshot Snapshot
    {
        get
        {
            lock (_lock)
            {
                return Clone(_snapshot);
            }
        }
    }

    public void SetVisible(bool visible)
    {
        lock (_lock)
        {
            if (_disposed)
            {
                return;
            }

            if (!visible)
            {
                StopLocked();
                return;
            }

            if (_disabled || _active)
            {
                return;
            }

            _failedStarts = 0;
            ScheduleStartLocked(0);
        }
    }

    private void ScheduleStartLocked(int delayMs)
    {
        _active = true;
        int generation = ++_generation;
        var worker = new Thread(() => RunHelper(generation, delayMs))
        {
            IsBackground = true,
            Name = "LumenicMediaReader"
        };
        worker.Start();
    }

    private void StopLocked()
    {
        _generation++;
        _active = false;
        _snapshot = new MediaBridgeSnapshot();
        Process process = _process;
        _process = null;
        KillQuietly(process);
    }

    private void RunHelper(int generation, int delayMs)
    {
        Process process = null;
        try
        {
            if (delayMs > 0)
            {
                Thread.Sleep(delayMs);
            }

            string path = EnsureHelperExtracted();
            lock (_lock)
            {
                if (generation != _generation)
                {
                    return;
                }
                _helperPath = path;
            }

            var startInfo = new ProcessStartInfo
            {
                FileName = path,
                UseShellExecute = false,
                CreateNoWindow = true,
                RedirectStandardInput = true,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                StandardOutputEncoding = Encoding.UTF8,
                WorkingDirectory = Native.NativeBridge.UserDataDir
            };
            process = Process.Start(startInfo);
            if (process == null)
            {
                throw new InvalidOperationException("Media helper did not start.");
            }

            lock (_lock)
            {
                if (generation != _generation)
                {
                    KillQuietly(process);
                    return;
                }
                _process = process;
                _startedUtc = DateTime.UtcNow;
            }

            process.ErrorDataReceived += (_, _) => { };
            process.BeginErrorReadLine();
            ReadLoop(process, generation);
        }
        catch
        {
            KillQuietly(process);
        }
        finally
        {
            process?.Dispose();
        }

        OnHelperEnded(generation);
    }

    private void ReadLoop(Process process, int generation)
    {
        try
        {
            _lastArtId = string.Empty;
            _lastArtBytes = null;
            string line;
            while ((line = process.StandardOutput.ReadLine()) != null)
            {
                if (TryParse(line, out MediaBridgeSnapshot next, out string artId, out byte[] artBytes))
                {
                    if (artBytes != null)
                    {
                        _lastArtId = artId;
                        _lastArtBytes = artBytes;
                    }
                    if (artId.Length > 0 && artId == _lastArtId && _lastArtBytes != null)
                    {
                        next.art_key = "media:art:" + artId;
                        next.art_bytes = _lastArtBytes;
                    }
                    Publish(next, generation);
                }
            }
        }
        catch
        {
            // The helper exits under Proton or when its process is being replaced.
        }
    }

    private void OnHelperEnded(int generation)
    {
        int delay;
        lock (_lock)
        {
            if (generation != _generation)
            {
                return;
            }

            _process = null;
            if (_startedUtc != default && (DateTime.UtcNow - _startedUtc).TotalSeconds >= HealthyRunSeconds)
            {
                _failedStarts = 0;
            }

            _failedStarts++;
            if (_failedStarts >= MaxFailedStarts)
            {
                _disabled = true;
                _active = false;
                _generation++;
                delay = -1;
            }
            else
            {
                delay = RetryCooldownMs * _failedStarts;
                ScheduleStartLocked(delay);
            }
        }

        if (delay < 0)
        {
            Publish(new MediaBridgeSnapshot(), -1);
        }
    }

    // generation < 0 publishes unconditionally.
    private void Publish(MediaBridgeSnapshot next, int generation)
    {
        bool changed;
        lock (_lock)
        {
            if (generation >= 0 && generation != _generation)
            {
                return;
            }
            changed = !Equal(_snapshot, next);
            _snapshot = next;
        }
        if (changed)
        {
            _onChanged?.Invoke();
        }
    }

    private static bool TryParse(string line, out MediaBridgeSnapshot snapshot, out string artId, out byte[] artBytes)
    {
        snapshot = null;
        artId = string.Empty;
        artBytes = null;
        string[] parts = line.Split('|');
        if (parts.Length != 11)
        {
            return false;
        }

        snapshot = new MediaBridgeSnapshot
        {
            supported = parts[0] == "1",
            has_session = parts[1] == "1",
            title = Decode(parts[2]),
            artist = Decode(parts[3]),
            album = Decode(parts[4]),
            source = Decode(parts[5]),
            playback_state = Decode(parts[6]),
            position_secs = ParseSeconds(parts[7]),
            duration_secs = ParseSeconds(parts[8])
        };
        artId = Decode(parts[9]);
        if (parts[10].Length > 0)
        {
            try
            {
                artBytes = Convert.FromBase64String(parts[10]);
            }
            catch
            {
                artBytes = null;
            }
        }
        return true;
    }

    private static int ParseSeconds(string value)
    {
        return int.TryParse(value, out int secs) && secs > 0 ? secs : 0;
    }

    private static string Decode(string value)
    {
        if (string.IsNullOrEmpty(value))
        {
            return string.Empty;
        }
        try
        {
            return Encoding.UTF8.GetString(Convert.FromBase64String(value));
        }
        catch
        {
            return string.Empty;
        }
    }

    private static bool Equal(MediaBridgeSnapshot left, MediaBridgeSnapshot right)
    {
        return left.supported == right.supported
            && left.has_session == right.has_session
            && left.title == right.title
            && left.artist == right.artist
            && left.album == right.album
            && left.source == right.source
            && left.playback_state == right.playback_state
            && left.art_key == right.art_key
            && left.position_secs == right.position_secs
            && left.duration_secs == right.duration_secs;
    }

    private static MediaBridgeSnapshot Clone(MediaBridgeSnapshot source)
    {
        return new MediaBridgeSnapshot
        {
            supported = source.supported,
            has_session = source.has_session,
            title = source.title,
            artist = source.artist,
            album = source.album,
            source = source.source,
            playback_state = source.playback_state,
            art_key = source.art_key,
            position_secs = source.position_secs,
            duration_secs = source.duration_secs,
            art_bytes = source.art_bytes
        };
    }

    private static string EnsureHelperExtracted()
    {
        lock (ExtractLock)
        {
            string dir = Native.NativeBridge.UserDataDir;
            Directory.CreateDirectory(dir);
            using Stream resource = Assembly.GetExecutingAssembly().GetManifestResourceStream(ResourceName);
            if (resource == null)
            {
                throw new InvalidOperationException("Embedded media helper is missing.");
            }

            byte[] bytes;
            using (var memory = new MemoryStream())
            {
                resource.CopyTo(memory);
                bytes = memory.ToArray();
            }

            byte[] hash;
            using (var sha = SHA256.Create())
            {
                hash = sha.ComputeHash(bytes);
            }

            // The file name carries the content hash, so a running helper from another version is never overwritten.
            string name = HelperPrefix + BitConverter.ToString(hash, 0, 6).Replace("-", string.Empty).ToLowerInvariant() + ".exe";
            string path = Path.Combine(dir, name);
            if (!Native.NativeBridge.VerifyFileHash(path, hash))
            {
                string tempPath = path + "." + Guid.NewGuid().ToString("N") + ".tmp";
                try
                {
                    File.WriteAllBytes(tempPath, bytes);
                    if (File.Exists(path))
                    {
                        File.Delete(path);
                    }
                    File.Move(tempPath, path);
                }
                finally
                {
                    DeleteQuietly(tempPath);
                }
            }

            DeleteStaleHelpers(dir, name);
            return path;
        }
    }

    private static void DeleteStaleHelpers(string dir, string keepName)
    {
        try
        {
            foreach (string file in Directory.GetFiles(dir, "LumenicMediaBridge*"))
            {
                if (!string.Equals(Path.GetFileName(file), keepName, StringComparison.OrdinalIgnoreCase))
                {
                    DeleteQuietly(file);
                }
            }
        }
        catch
        {
            // Best-effort cleanup only.
        }
    }

    private static void DeleteQuietly(string path)
    {
        try
        {
            if (File.Exists(path))
            {
                File.Delete(path);
            }
        }
        catch
        {
            // A still-running helper keeps its file locked.
        }
    }

    private static bool IsProtonOrWine()
    {
        return !string.IsNullOrEmpty(Environment.GetEnvironmentVariable("WINEPREFIX"))
            || !string.IsNullOrEmpty(Environment.GetEnvironmentVariable("STEAM_COMPAT_DATA_PATH"))
            || !string.IsNullOrEmpty(Environment.GetEnvironmentVariable("STEAM_COMPAT_CLIENT_INSTALL_PATH"));
    }

    private static void KillQuietly(Process process)
    {
        if (process == null)
        {
            return;
        }

        try
        {
            if (!process.HasExited)
            {
                process.Kill();
            }
        }
        catch
        {
            // Ignore process shutdown races.
        }
    }

    public void Dispose()
    {
        string helperPath;
        Process process;
        lock (_lock)
        {
            if (_disposed)
            {
                return;
            }
            _disposed = true;
            process = _process;
            helperPath = _helperPath;
            StopLocked();
        }

        try
        {
            process?.WaitForExit(500);
        }
        catch
        {
            // Process already gone.
        }
        if (helperPath != null)
        {
            DeleteQuietly(helperPath);
        }
    }
}
