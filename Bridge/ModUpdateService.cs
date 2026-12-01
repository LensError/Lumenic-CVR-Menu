using System;
using System.IO;
using System.Net.Http;
using System.Text;
using System.Threading.Tasks;
using MelonLoader;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;

namespace LumenicMenu.Bridge;

internal sealed class UpdateStatusDto
{
    public string status = "idle";
    public string current_version = string.Empty;
    public string latest_version = string.Empty;
    public string release_title = string.Empty;
    public string release_notes = string.Empty;
    public string release_url = string.Empty;
    public string download_url = string.Empty;
    public string error_message = string.Empty;
    public bool show_modal;
}

internal sealed class ModUpdateService
{
    public const string BundledChangelog =
        "What's New in LumenicMenu v" + LumenicMenuMod.ModVersion + ":\n\n" +
        "- Guided Onboarding & Interactive Tour: First-time setup lets you pick your language, adjust text size, opacity, colors, and click sounds with live preview, and take a quick interactive tour across both Main Menu and Quick Menu. Replay anytime in Settings -> LumenicMenu.\n" +
        "- Multi-Language Support (Work in Progress): Choose between English, Suomi (Finnish), Japanese, and Simplified Chinese, or add custom .json language packs in UserData/LumenicMenu/locales/. Note: LumenicMenu is not yet 100% translated and some parts may still appear in English.\n" +
        "- UI Click Volume: Adjust the volume of menu hover and click sounds in Settings -> LumenicMenu and during onboarding.\n" +
        "- Hold-to-Confirm Safety Shortcuts: Hold Exit to disconnect (or tap twice to quit), hold Props for Prop Delete Mode, and hold Go Home, Leave Group, or destructive actions so you never trigger them by accident.\n" +
        "- Join & Leave Groups + Quick Audio Mute: Join or leave groups directly from Group Detail pages, and mute/restore Master, Player Voices, and Video Player channels in one tap.\n" +
        "- Smoother Browsing & VR Controls: Unread counter on Messages, inline search clear buttons, scroll-to-top buttons, smoother VR drag-scrolling, and fixes for Mowods mod settings and wrapped tile labels.";

    private const string LatestReleaseApiUrl = "https://api.github.com/repos/LensError/Lumenic-CVR-Menu/releases/latest";
    private const string DefaultReleasePageUrl = "https://github.com/LensError/Lumenic-CVR-Menu/releases/latest";
    private const string DefaultDownloadUrl = "https://github.com/LensError/Lumenic-CVR-Menu/releases/latest/download/LumenicMenu.dll";

    private static readonly HttpClient Http = new()
    {
        Timeout = TimeSpan.FromSeconds(10),
    };

    private readonly object _lock = new();
    private readonly Action _markDirty;
    private readonly string _currentVersion;

    private string _status = "idle";
    private string _latestVersion = string.Empty;
    private string _releaseTitle = string.Empty;
    private string _releaseNotes = string.Empty;
    private string _releaseUrl = DefaultReleasePageUrl;
    private string _downloadUrl = DefaultDownloadUrl;
    private string _errorMessage = string.Empty;
    private bool _sessionDismissed;
    private bool _checkInFlight;

    static ModUpdateService()
    {
        Http.DefaultRequestHeaders.UserAgent.ParseAdd($"LumenicMenu/{LumenicMenuMod.ModVersion}");
        Http.DefaultRequestHeaders.Accept.ParseAdd("application/vnd.github+json");
    }

    public ModUpdateService(string currentVersion, Action markDirty)
    {
        _currentVersion = NormalizeVersion(currentVersion);
        _markDirty = markDirty;
    }

    public void CheckForUpdates(bool manual)
    {
        lock (_lock)
        {
            if (_checkInFlight)
                return;

            _checkInFlight = true;
            _status = "checking";
            _errorMessage = string.Empty;
            if (manual)
                _sessionDismissed = false;
        }
        _markDirty?.Invoke();

        Task.Run(() => RunCheckAsync(manual));
    }

    public void DismissForSession()
    {
        lock (_lock)
        {
            _sessionDismissed = true;
        }
        _markDirty?.Invoke();
    }

    public UpdateStatusDto BuildSnapshot()
    {
        lock (_lock)
        {
            string dismissed = NormalizeVersion(Settings.DismissedUpdateVersion);
            bool updateAvailable = string.Equals(_status, "update_available", StringComparison.Ordinal);
            bool showModal = updateAvailable
                && !_sessionDismissed
                && !string.IsNullOrEmpty(_latestVersion)
                && !string.Equals(_latestVersion, dismissed, StringComparison.OrdinalIgnoreCase);

            return new UpdateStatusDto
            {
                status = _status,
                current_version = _currentVersion,
                latest_version = _latestVersion,
                release_title = _releaseTitle,
                release_notes = _releaseNotes,
                release_url = _releaseUrl,
                download_url = _downloadUrl,
                error_message = _errorMessage,
                show_modal = showModal,
            };
        }
    }

    private async Task RunCheckAsync(bool manual)
    {
        try
        {
            using HttpResponseMessage resp = await Http.GetAsync(LatestReleaseApiUrl, HttpCompletionOption.ResponseHeadersRead).ConfigureAwait(false);
            if (!resp.IsSuccessStatusCode)
            {
                SetError($"GitHub API returned HTTP {(int)resp.StatusCode}.");
                return;
            }

            string json = await ReadBoundedStringAsync(resp.Content, 1024 * 1024).ConfigureAwait(false);
            JObject root;
            using (var sr = new StringReader(json))
            using (var jr = new JsonTextReader(sr) { MaxDepth = 32 })
            {
                root = JObject.Load(jr);
            }

            string tag = root.Value<string>("tag_name") ?? string.Empty;
            string latest = NormalizeVersion(tag);
            if (string.IsNullOrEmpty(latest))
            {
                SetError("Latest release tag is empty.");
                return;
            }

            string title = (root.Value<string>("name") ?? tag).Trim();
            string notes = (root.Value<string>("body") ?? string.Empty).Trim();
            if (notes.Length > 1800)
                notes = notes.Substring(0, 1797) + "...";

            string rawHtmlUrl = root.Value<string>("html_url") ?? string.Empty;
            string htmlUrl = IsAllowedGitHubRepoUrl(rawHtmlUrl) ? rawHtmlUrl : DefaultReleasePageUrl;
            string dllUrl = DefaultDownloadUrl;
            if (root["assets"] is JArray assets)
            {
                foreach (JToken token in assets)
                {
                    string assetName = token.Value<string>("name") ?? string.Empty;
                    string browserUrl = token.Value<string>("browser_download_url") ?? string.Empty;
                    if (assetName.EndsWith(".dll", StringComparison.OrdinalIgnoreCase) && IsAllowedGitHubRepoUrl(browserUrl))
                    {
                        dllUrl = browserUrl;
                        break;
                    }
                }
            }

            bool isNewer = IsRemoteNewer(_currentVersion, latest);
            lock (_lock)
            {
                _latestVersion = latest;
                _releaseTitle = title;
                _releaseNotes = notes;
                _releaseUrl = htmlUrl;
                _downloadUrl = dllUrl;
                _errorMessage = string.Empty;
                _status = isNewer ? "update_available" : "up_to_date";
                if (manual && isNewer)
                {
                    _sessionDismissed = false;
                    if (string.Equals(NormalizeVersion(Settings.DismissedUpdateVersion), latest, StringComparison.OrdinalIgnoreCase))
                        Settings.SetDismissedUpdateVersion(string.Empty);
                }
                _checkInFlight = false;
            }

            if (isNewer)
                MelonLogger.Msg($"[LumenicMenu] Update available: v{latest} (current v{_currentVersion})");
        }
        catch (Exception ex)
        {
            SetError(ex.Message);
        }
        finally
        {
            _markDirty?.Invoke();
        }
    }

    private void SetError(string message)
    {
        lock (_lock)
        {
            _status = "error";
            _errorMessage = string.IsNullOrWhiteSpace(message) ? "Update check failed." : message;
            _checkInFlight = false;
        }
        MelonLogger.Warning($"[LumenicMenu] Update check failed: {_errorMessage}");
    }

    private static string NormalizeVersion(string raw)
    {
        if (string.IsNullOrWhiteSpace(raw))
            return string.Empty;

        string trimmed = raw.Trim();
        if (trimmed.StartsWith("v", StringComparison.OrdinalIgnoreCase))
            trimmed = trimmed.Substring(1);
        int dash = trimmed.IndexOf('-');
        if (dash >= 0)
            trimmed = trimmed.Substring(0, dash);
        return trimmed.Trim();
    }

    private static bool IsAllowedGitHubRepoUrl(string url)
    {
        if (string.IsNullOrWhiteSpace(url)
            || !Uri.TryCreate(url, UriKind.Absolute, out Uri uri)
            || uri.Scheme != Uri.UriSchemeHttps
            || uri.IsFile
            || uri.IsUnc)
        {
            return false;
        }
        return string.Equals(uri.Host, "github.com", StringComparison.OrdinalIgnoreCase)
            && uri.AbsolutePath.StartsWith("/LensError/Lumenic-CVR-Menu/", StringComparison.OrdinalIgnoreCase);
    }

    private static async Task<string> ReadBoundedStringAsync(HttpContent content, int maxBytes)
    {
        long? contentLen = content.Headers.ContentLength;
        if (contentLen.HasValue && contentLen.Value > maxBytes)
            throw new Exception("Update check response exceeded maximum size.");

        using Stream stream = await content.ReadAsStreamAsync().ConfigureAwait(false);
        using var ms = new MemoryStream();
        byte[] buffer = new byte[8192];
        int total = 0;
        while (true)
        {
            int read = await stream.ReadAsync(buffer, 0, buffer.Length).ConfigureAwait(false);
            if (read <= 0)
                break;
            total += read;
            if (total > maxBytes)
                throw new Exception("Update check response exceeded maximum size.");
            ms.Write(buffer, 0, read);
        }
        return Encoding.UTF8.GetString(ms.GetBuffer(), 0, (int)ms.Length);
    }

    private static bool IsRemoteNewer(string current, string remote)
    {
        if (Version.TryParse(current, out Version curVer) && Version.TryParse(remote, out Version remVer))
            return remVer > curVer;
        return !string.Equals(current, remote, StringComparison.OrdinalIgnoreCase) && !string.IsNullOrEmpty(remote);
    }
}
