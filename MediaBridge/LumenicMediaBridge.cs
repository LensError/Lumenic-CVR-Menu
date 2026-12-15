using System;
using System.Diagnostics;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Threading;

internal static class LumenicMediaBridge
{
    private const string ManagerTypeName =
        "Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows, ContentType=WindowsRuntime";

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
                WriteSnapshot(CreateLine(false, false, null, null, null, null, null));
            }
            Console.Out.Flush();
            Thread.Sleep(1000);
        }
    }

    private static SnapshotLine ReadSnapshot()
    {
        Type managerType = Type.GetType(ManagerTypeName);
        if (managerType == null)
        {
            return CreateLine(false, false, null, null, null, null, null);
        }

        MethodInfo request = managerType
            .GetMethods(BindingFlags.Public | BindingFlags.Static)
            .FirstOrDefault(method => method.Name == "RequestAsync" && method.GetParameters().Length == 0);
        if (request == null)
        {
            return CreateLine(false, false, null, null, null, null, null);
        }

        object manager = Await(request.Invoke(null, null), request.ReturnType);
        if (manager == null)
        {
            return CreateLine(false, false, null, null, null, null, null);
        }

        MethodInfo getSession = managerType.GetMethod("GetCurrentSession");
        object session = getSession.Invoke(manager, null);
        if (session == null)
        {
            return CreateLine(true, false, null, null, null, null, null);
        }

        Type sessionType = getSession.ReturnType;
        MethodInfo getProperties = sessionType
            .GetMethods(BindingFlags.Public | BindingFlags.Instance)
            .FirstOrDefault(method => method.Name == "TryGetMediaPropertiesAsync" && method.GetParameters().Length == 0);
        object properties = getProperties == null
            ? null
            : Await(getProperties.Invoke(session, null), getProperties.ReturnType);
        Type propertiesType = getProperties == null
            ? null
            : getProperties.ReturnType.GetMethod("GetResults").ReturnType;

        string title = ReadString(properties, propertiesType, "Title");
        string artist = ReadString(properties, propertiesType, "Artist");
        string album = ReadString(properties, propertiesType, "AlbumTitle");
        PropertyInfo sourceProperty = sessionType.GetProperty("SourceAppUserModelId");
        string source = ResolveSource(
            sourceProperty == null ? null : sourceProperty.GetValue(session, null) as string);
        string playback = ReadPlaybackState(session, sessionType);
        return CreateLine(true, true, title, artist, album, source, playback);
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

    private static string ReadString(object value, Type valueType, string property)
    {
        if (valueType == null)
        {
            return string.Empty;
        }
        PropertyInfo info = valueType.GetProperty(property);
        return info == null ? string.Empty : info.GetValue(value, null) as string ?? string.Empty;
    }

    private static string ReadPlaybackState(object session, Type sessionType)
    {
        MethodInfo getInfo = sessionType.GetMethod("GetPlaybackInfo");
        if (getInfo == null)
        {
            return string.Empty;
        }
        object info = getInfo.Invoke(session, null);
        PropertyInfo stateProperty = getInfo.ReturnType.GetProperty("PlaybackStatus");
        object status = stateProperty == null ? null : stateProperty.GetValue(info, null);
        return status == null ? string.Empty : status.ToString();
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

        string stem = System.IO.Path.GetFileNameWithoutExtension(sourceAppId);
        bool appId = stem.Length >= 16 && stem.All(character => Uri.IsHexDigit(character));
        return string.IsNullOrWhiteSpace(stem) || stem.Length > 32 || appId
            ? "Media app"
            : stem;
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
            "{0}|{1}|{2}|{3}|{4}|{5}|{6}",
            line.Supported ? "1" : "0",
            line.HasSession ? "1" : "0",
            Encode(line.Title),
            Encode(line.Artist),
            Encode(line.Album),
            Encode(line.Source),
            Encode(line.PlaybackState));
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
    }
}
