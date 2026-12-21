using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Threading;

internal static class LumenicMediaBridge
{
    private const string ManagerTypeName =
        "Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows, ContentType=WindowsRuntime";

    private static Type _managerType;
    private static MethodInfo _requestAsync;
    private static MethodInfo _getCurrentSession;
    private static Type _sessionType;
    private static MethodInfo _tryGetMediaPropertiesAsync;
    private static MethodInfo _getPlaybackInfo;
    private static PropertyInfo _sourceAppProperty;
    private static PropertyInfo _titleProperty;
    private static PropertyInfo _artistProperty;
    private static PropertyInfo _albumProperty;
    private static PropertyInfo _playbackStatusProperty;
    private static PropertyInfo _thumbnailProperty;
    private static MethodInfo _openReadAsync;
    private static MethodInfo _asStreamForRead;
    private static MethodInfo _getTimelineProperties;
    private static PropertyInfo _positionProperty;
    private static PropertyInfo _startTimeProperty;
    private static PropertyInfo _endTimeProperty;
    private static PropertyInfo _lastUpdatedProperty;
    private const int MaxArtBytes = 3 * 1024 * 1024;
    private const int MaxArtAttempts = 10;
    private static string _artTrackKey = string.Empty;
    private static int _artAttempts;
    private static string _artId = string.Empty;
    private static bool _reflectionInitialized;
    private static bool _reflectionSupported;
    private static object _manager;

    private static void Main()
    {
        // The parent holds our stdin open; EOF means it exited or closed the pipe.
        var parentWatcher = new Thread(() =>
        {
            try
            {
                var input = Console.OpenStandardInput();
                var buffer = new byte[64];
                while (input.Read(buffer, 0, buffer.Length) > 0)
                {
                }
            }
            catch
            {
            }
            Environment.Exit(0);
        })
        {
            IsBackground = true
        };
        parentWatcher.Start();

        while (true)
        {
            try
            {
                WriteSnapshot(ReadSnapshot());
            }
            catch
            {
                _manager = null;
                WriteSnapshot(CreateLine(false, false, null, null, null, null, null));
            }
            Console.Out.Flush();
            Thread.Sleep(1000);
        }
    }

    private static bool EnsureReflection()
    {
        if (_reflectionInitialized)
        {
            return _reflectionSupported;
        }
        _reflectionInitialized = true;

        _managerType = Type.GetType(ManagerTypeName);
        if (_managerType == null)
        {
            return false;
        }

        _requestAsync = _managerType
            .GetMethods(BindingFlags.Public | BindingFlags.Static)
            .FirstOrDefault(method => method.Name == "RequestAsync" && method.GetParameters().Length == 0);
        _getCurrentSession = _managerType.GetMethod("GetCurrentSession");
        if (_requestAsync == null || _getCurrentSession == null)
        {
            return false;
        }

        _sessionType = _getCurrentSession.ReturnType;
        _tryGetMediaPropertiesAsync = _sessionType
            .GetMethods(BindingFlags.Public | BindingFlags.Instance)
            .FirstOrDefault(method => method.Name == "TryGetMediaPropertiesAsync" && method.GetParameters().Length == 0);
        if (_tryGetMediaPropertiesAsync != null)
        {
            MethodInfo getResults = _tryGetMediaPropertiesAsync.ReturnType.GetMethod("GetResults");
            Type propertiesType = getResults == null ? null : getResults.ReturnType;
            if (propertiesType != null)
            {
                _titleProperty = propertiesType.GetProperty("Title");
                _artistProperty = propertiesType.GetProperty("Artist");
                _albumProperty = propertiesType.GetProperty("AlbumTitle");
                _thumbnailProperty = propertiesType.GetProperty("Thumbnail");
                if (_thumbnailProperty != null)
                {
                    _openReadAsync = _thumbnailProperty.PropertyType.GetMethod("OpenReadAsync");
                }
            }
        }

        _getTimelineProperties = _sessionType.GetMethod("GetTimelineProperties");
        if (_getTimelineProperties != null)
        {
            Type timelineType = _getTimelineProperties.ReturnType;
            _positionProperty = timelineType.GetProperty("Position");
            _startTimeProperty = timelineType.GetProperty("StartTime");
            _endTimeProperty = timelineType.GetProperty("EndTime");
            _lastUpdatedProperty = timelineType.GetProperty("LastUpdatedTime");
        }

        try
        {
            Type streamExtensions = Type.GetType(
                "System.IO.WindowsRuntimeStreamExtensions, System.Runtime.WindowsRuntime, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089");
            if (streamExtensions != null)
            {
                _asStreamForRead = streamExtensions
                    .GetMethods(BindingFlags.Public | BindingFlags.Static)
                    .FirstOrDefault(method =>
                        method.Name == "AsStreamForRead"
                        && method.GetParameters().Length == 1
                        && method.GetParameters()[0].ParameterType.Name == "IInputStream");
            }
        }
        catch
        {
            _asStreamForRead = null;
        }

        _sourceAppProperty = _sessionType.GetProperty("SourceAppUserModelId");
        _getPlaybackInfo = _sessionType.GetMethod("GetPlaybackInfo");
        if (_getPlaybackInfo != null)
        {
            _playbackStatusProperty = _getPlaybackInfo.ReturnType.GetProperty("PlaybackStatus");
        }

        _reflectionSupported = true;
        return true;
    }

    private static SnapshotLine ReadSnapshot()
    {
        if (!EnsureReflection())
        {
            return CreateLine(false, false, null, null, null, null, null);
        }

        if (_manager == null)
        {
            _manager = Await(_requestAsync.Invoke(null, null), _requestAsync.ReturnType);
            if (_manager == null)
            {
                return CreateLine(false, false, null, null, null, null, null);
            }
        }

        object session;
        try
        {
            session = _getCurrentSession.Invoke(_manager, null);
        }
        catch
        {
            _manager = null;
            return CreateLine(true, false, null, null, null, null, null);
        }

        if (session == null)
        {
            return CreateLine(true, false, null, null, null, null, null);
        }

        object properties = null;
        if (_tryGetMediaPropertiesAsync != null)
        {
            try
            {
                properties = Await(
                    _tryGetMediaPropertiesAsync.Invoke(session, null),
                    _tryGetMediaPropertiesAsync.ReturnType);
            }
            catch
            {
                properties = null;
            }
        }

        string title = ReadString(properties, _titleProperty);
        string artist = ReadString(properties, _artistProperty);
        string album = ReadString(properties, _albumProperty);
        string rawSource = _sourceAppProperty == null ? null : _sourceAppProperty.GetValue(session, null) as string;
        string source = ResolveSource(rawSource);
        string playback = ReadPlaybackState(session);
        SnapshotLine line = CreateLine(true, true, title, artist, album, source, playback);
        ReadTimeline(session, playback, ref line);
        ReadArt(properties, title + "|" + artist + "|" + album + "|" + source, ref line);
        return line;
    }

    private static object Await(object operation, Type operationType)
    {
        if (operation == null || operationType == null)
        {
            return null;
        }

        Type asyncInfo = operationType
            .GetInterfaces()
            .FirstOrDefault(type => type.Name == "IAsyncInfo");
        MethodInfo status = asyncInfo == null ? null : asyncInfo.GetMethod("get_Status");
        MethodInfo results = operationType.GetMethod("GetResults");
        if (status == null || results == null)
        {
            return null;
        }

        Stopwatch timeout = Stopwatch.StartNew();
        while (timeout.ElapsedMilliseconds < 4000)
        {
            object rawValue = status.Invoke(operation, null);
            string value = rawValue == null ? string.Empty : rawValue.ToString();
            if (value == "Completed")
            {
                return results.Invoke(operation, null);
            }
            if (value == "Error" || value == "Canceled" || value == "Closed")
            {
                return null;
            }
            Thread.Sleep(20);
        }
        return null;
    }

    private static string ReadString(object value, PropertyInfo info)
    {
        if (value == null || info == null)
        {
            return string.Empty;
        }
        try
        {
            return info.GetValue(value, null) as string ?? string.Empty;
        }
        catch
        {
            return string.Empty;
        }
    }

    private static string ReadPlaybackState(object session)
    {
        if (_getPlaybackInfo == null || _playbackStatusProperty == null)
        {
            return string.Empty;
        }
        try
        {
            object info = _getPlaybackInfo.Invoke(session, null);
            if (info == null)
            {
                return string.Empty;
            }
            object status = _playbackStatusProperty.GetValue(info, null);
            return status == null ? string.Empty : status.ToString();
        }
        catch
        {
            return string.Empty;
        }
    }

    private static void ReadTimeline(object session, string playback, ref SnapshotLine line)
    {
        if (_getTimelineProperties == null)
        {
            return;
        }
        try
        {
            object timeline = _getTimelineProperties.Invoke(session, null);
            if (timeline == null || !(_positionProperty != null && _endTimeProperty != null))
            {
                return;
            }

            double start = _startTimeProperty == null ? 0.0 : ToSeconds(_startTimeProperty.GetValue(timeline, null));
            double end = ToSeconds(_endTimeProperty.GetValue(timeline, null));
            double position = ToSeconds(_positionProperty.GetValue(timeline, null));
            double duration = end - start;
            if (duration <= 0.5)
            {
                return;
            }

            // Apps update Position only occasionally; extrapolate from LastUpdatedTime while playing.
            if (playback == "Playing" && _lastUpdatedProperty != null)
            {
                object updated = _lastUpdatedProperty.GetValue(timeline, null);
                if (updated is DateTimeOffset)
                {
                    double age = (DateTimeOffset.UtcNow - (DateTimeOffset)updated).TotalSeconds;
                    if (age > 0 && age < 6 * 3600)
                    {
                        position += age;
                    }
                }
            }

            position = Math.Max(0.0, Math.Min(position - start, duration));
            line.PositionSecs = (int)position;
            line.DurationSecs = (int)duration;
        }
        catch
        {
            line.PositionSecs = 0;
            line.DurationSecs = 0;
        }
    }

    private static double ToSeconds(object timeSpan)
    {
        return timeSpan is TimeSpan ? ((TimeSpan)timeSpan).TotalSeconds : 0.0;
    }

    // The artwork bytes travel once per track; later lines only repeat the id.
    private static void ReadArt(object properties, string trackKey, ref SnapshotLine line)
    {
        if (trackKey != _artTrackKey)
        {
            _artTrackKey = trackKey;
            _artAttempts = 0;
            _artId = string.Empty;
        }

        line.ArtId = _artId;
        if (_artId.Length > 0 || _artAttempts >= MaxArtAttempts
            || properties == null || _thumbnailProperty == null || _openReadAsync == null || _asStreamForRead == null)
        {
            return;
        }

        _artAttempts++;
        try
        {
            object reference = _thumbnailProperty.GetValue(properties, null);
            if (reference == null)
            {
                return;
            }

            object stream = Await(_openReadAsync.Invoke(reference, null), _openReadAsync.ReturnType);
            if (stream == null)
            {
                return;
            }

            try
            {
                using (Stream input = (Stream)_asStreamForRead.Invoke(null, new[] { stream }))
                using (var memory = new MemoryStream())
                {
                    var buffer = new byte[16384];
                    int read;
                    while ((read = input.Read(buffer, 0, buffer.Length)) > 0)
                    {
                        memory.Write(buffer, 0, read);
                        if (memory.Length > MaxArtBytes)
                        {
                            return;
                        }
                    }

                    if (memory.Length > 0)
                    {
                        byte[] bytes = memory.ToArray();
                        _artId = ((uint)trackKey.GetHashCode()).ToString() + "-" + bytes.Length;
                        line.ArtId = _artId;
                        line.ArtBytes = bytes;
                    }
                }
            }
            finally
            {
                IDisposable closable = stream as IDisposable;
                if (closable != null)
                {
                    closable.Dispose();
                }
            }
        }
        catch
        {
            // Artwork is optional; the card falls back to the note glyph.
        }
    }

    private static string ResolveSource(string sourceAppId)
    {
        if (string.IsNullOrWhiteSpace(sourceAppId))
        {
            return string.Empty;
        }

        string id = sourceAppId.ToLowerInvariant();
        if (id.Contains("spotify")) return "Spotify";
        if (id.Contains("msedge")) return "Edge";
        if (id.Contains("chrome") || id.Contains("chromium")) return "Chrome";
        if (id.Contains("firefox")) return "Firefox";
        if (id.Contains("zen")) return "Zen";
        if (id.Contains("vlc")) return "VLC";

        string stem = ExtractSafeStem(sourceAppId);
        bool appId = stem.Length >= 16 && stem.All(character => Uri.IsHexDigit(character));
        return string.IsNullOrWhiteSpace(stem) || stem.Length > 32 || appId
            ? "Media app"
            : stem;
    }

    private static string ExtractSafeStem(string raw)
    {
        int slash = raw.LastIndexOfAny(new[] { '\\', '/', '!' });
        string tail = slash >= 0 ? raw.Substring(slash + 1) : raw;
        int dot = tail.LastIndexOf('.');
        if (dot > 0)
        {
            tail = tail.Substring(0, dot);
        }
        return tail.Trim();
    }

    private static SnapshotLine CreateLine(
        bool supported,
        bool hasSession,
        string title,
        string artist,
        string album,
        string source,
        string playbackState)
    {
        return new SnapshotLine
        {
            Supported = supported,
            HasSession = hasSession,
            Title = title,
            Artist = artist,
            Album = album,
            Source = source,
            PlaybackState = playbackState
        };
    }

    private static void WriteSnapshot(SnapshotLine line)
    {
        Console.WriteLine(
            "{0}|{1}|{2}|{3}|{4}|{5}|{6}|{7}|{8}|{9}|{10}",
            line.Supported ? "1" : "0",
            line.HasSession ? "1" : "0",
            Encode(line.Title),
            Encode(line.Artist),
            Encode(line.Album),
            Encode(line.Source),
            Encode(line.PlaybackState),
            line.PositionSecs,
            line.DurationSecs,
            Encode(line.ArtId),
            line.ArtBytes == null ? string.Empty : Convert.ToBase64String(line.ArtBytes));
    }

    private static string Encode(string value)
    {
        return string.IsNullOrEmpty(value)
            ? string.Empty
            : Convert.ToBase64String(Encoding.UTF8.GetBytes(value));
    }

    private struct SnapshotLine
    {
        public bool Supported;
        public bool HasSession;
        public string Title;
        public string Artist;
        public string Album;
        public string Source;
        public string PlaybackState;
        public int PositionSecs;
        public int DurationSecs;
        public string ArtId;
        public byte[] ArtBytes;
    }
}
