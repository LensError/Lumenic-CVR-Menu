using System;
using MelonLoader;
using UnityEngine;

namespace LumenicMenu;

internal static class Settings
{
    private static MelonPreferences_Category _category;

    private static MelonPreferences_Entry<bool> _enableMainMenu;
    private static MelonPreferences_Entry<bool> _enableQuickMenu;
    private static MelonPreferences_Entry<bool> _enableHud;
    private static MelonPreferences_Entry<int> _maxRefreshHz;
    private static MelonPreferences_Entry<float> _fontScale;
    private static MelonPreferences_Entry<int> _fontScaleBaseline;
    private static MelonPreferences_Entry<float> _desktopScrollMultiplier;
    private static MelonPreferences_Entry<float> _vrScrollMultiplier;
    private static MelonPreferences_Entry<float> _hudSpreadDesktop;
    private static MelonPreferences_Entry<float> _hudSpreadYDesktop;
    private static MelonPreferences_Entry<float> _hudSpreadVr;
    private static MelonPreferences_Entry<float> _hudSpreadYVr;
    private static MelonPreferences_Entry<float> _hudAlertsScaleDesktop;
    private static MelonPreferences_Entry<float> _hudMicScaleDesktop;
    private static MelonPreferences_Entry<float> _hudNotificationsScaleDesktop;
    private static MelonPreferences_Entry<float> _hudChatboxScaleDesktop;
    private static MelonPreferences_Entry<float> _hudAlertsScaleVr;
    private static MelonPreferences_Entry<float> _hudMicScaleVr;
    private static MelonPreferences_Entry<float> _hudNotificationsScaleVr;
    private static MelonPreferences_Entry<float> _hudChatboxScaleVr;
    private static MelonPreferences_Entry<bool> _linearTextureMode;
    private static MelonPreferences_Entry<bool> _perfLogging;
    private static MelonPreferences_Entry<bool> _uiClickSounds;
    private static MelonPreferences_Entry<float> _uiClickVolume;
    private static MelonPreferences_Entry<string> _uiSoundPack;
    private static MelonPreferences_Entry<bool> _enableRecentHistory;
    private static MelonPreferences_Entry<bool> _enableMediaMetadata;
    private static MelonPreferences_Entry<bool> _menuOpenDust;
    private static MelonPreferences_Entry<bool> _qmModTabsIconOnly;
    private static MelonPreferences_Entry<string> _qmPresetConfirmMode;
    private static MelonPreferences_Entry<float> _panelOpacity;
    private static MelonPreferences_Entry<bool> _cursorGlow;
    private static MelonPreferences_Entry<float> _vrMainMenuScale;
    private static MelonPreferences_Entry<float> _vrMainMenuDistance;
    private static MelonPreferences_Entry<float> _vrQuickMenuScale;
    private static MelonPreferences_Entry<bool> _disclaimerAccepted;
    private static MelonPreferences_Entry<bool> _onboardingCompleted;
    private static MelonPreferences_Entry<bool> _extTabsHintSeen;
    private static MelonPreferences_Entry<string> _uiLanguage;
    private static MelonPreferences_Entry<string> _lastSeenVersion;
    private static MelonPreferences_Entry<string> _dismissedUpdateVersion;
    private static MelonPreferences_Entry<string> _qmQuickActionsOrder;
    private static MelonPreferences_Entry<string> _mmQuickToolsOrder;
    private static MelonPreferences_Entry<string> _defaultInstancePrivacy;
    private static MelonPreferences_Entry<string> _defaultInstanceRegion;
    private static MelonPreferences_Entry<string> _defaultInstanceGroupId;
    private static MelonPreferences_Entry<string> _quickJoinInstancePrivacy;

    private const float SaveDebounceSeconds = 0.5f;
    private static bool _savePending;
    private static float _lastDirtyTime;

    public static event Action OnSettingsChanged;

    // Native failures disable the menus for this session only; the saved preference is left alone.
    private static bool _sessionFallbackMain;
    private static bool _sessionFallbackQuick;

    public static bool EnableMainMenu => !_sessionFallbackMain && (_enableMainMenu?.Value ?? true);
    public static bool EnableQuickMenu => !_sessionFallbackQuick && (_enableQuickMenu?.Value ?? true);
    public static bool EnableHud => _enableHud?.Value ?? true;
    public static int MaxRefreshHz => Mathf.Clamp(_maxRefreshHz?.Value ?? 60, 15, 144);
    public static float UiScale => 1.0f;
    public static float FontScale => Mathf.Clamp(_fontScale?.Value ?? 1.0f, 0.5f, 2.5f);
    public static float DesktopScrollMultiplier => Mathf.Clamp(_desktopScrollMultiplier?.Value ?? 24.0f, 4.0f, 64.0f);
    public static float VrScrollMultiplier => Mathf.Clamp(_vrScrollMultiplier?.Value ?? 3.0f, 0.5f, 12.0f);
    public static float HudSpreadDesktop => Mathf.Clamp(_hudSpreadDesktop?.Value ?? 1.0f, 0.5f, 1.5f);
    public static float HudSpreadYDesktop => Mathf.Clamp(_hudSpreadYDesktop?.Value ?? 1.0f, 0.5f, 1.5f);
    public static float HudSpreadVr => Mathf.Clamp(_hudSpreadVr?.Value ?? 1.0f, 0.5f, 1.5f);
    public static float HudSpreadYVr => Mathf.Clamp(_hudSpreadYVr?.Value ?? 1.0f, 0.5f, 1.5f);
    public static float HudAlertsScaleDesktop => Mathf.Clamp(_hudAlertsScaleDesktop?.Value ?? 1.0f, 0.5f, 2.0f);
    public static float HudMicScaleDesktop => Mathf.Clamp(_hudMicScaleDesktop?.Value ?? 1.0f, 0.5f, 2.0f);
    public static float HudNotificationsScaleDesktop => Mathf.Clamp(_hudNotificationsScaleDesktop?.Value ?? 1.0f, 0.5f, 2.0f);
    public static float HudChatboxScaleDesktop => Mathf.Clamp(_hudChatboxScaleDesktop?.Value ?? 1.0f, 0.5f, 2.0f);
    public static float HudAlertsScaleVr => Mathf.Clamp(_hudAlertsScaleVr?.Value ?? 1.0f, 0.5f, 2.0f);
    public static float HudMicScaleVr => Mathf.Clamp(_hudMicScaleVr?.Value ?? 1.0f, 0.5f, 2.0f);
    public static float HudNotificationsScaleVr => Mathf.Clamp(_hudNotificationsScaleVr?.Value ?? 1.0f, 0.5f, 2.0f);
    public static float HudChatboxScaleVr => Mathf.Clamp(_hudChatboxScaleVr?.Value ?? 1.0f, 0.5f, 2.0f);
    public static bool LinearTextureMode => _linearTextureMode?.Value ?? false;
    public static bool PerfLogging => _perfLogging?.Value ?? false;
    public static bool UiClickSounds => _uiClickSounds?.Value ?? true;
    public static float UiClickVolume => Mathf.Clamp(_uiClickVolume?.Value ?? 1.0f, 0.0f, 1.0f);
    public static string UiSoundPack => _uiSoundPack?.Value ?? "SoftSub";
    public static bool EnableRecentHistory => _enableRecentHistory?.Value ?? true;
    public static bool EnableMediaMetadata => _enableMediaMetadata?.Value ?? true;
    public static bool MenuOpenDust => _menuOpenDust?.Value ?? true;
    public static bool QmModTabsIconOnly => _qmModTabsIconOnly?.Value ?? false;
    public static string QmPresetConfirmMode => NormalizePresetConfirmMode(_qmPresetConfirmMode?.Value);
    public static float PanelOpacity
    {
        get
        {
            var cvr = ABI_RC.Core.Savior.MetaPort.Instance?.settings;
            if (cvr != null)
            {
                float nativePct = cvr.GetSettingsFloat("GraphicsUIOpacity", 90f);
                return Mathf.Clamp(nativePct / 100f, 0.50f, 1.0f);
            }
            return Mathf.Clamp(_panelOpacity?.Value ?? 0.90f, 0.50f, 1.0f);
        }
    }
    public static bool CursorGlow => _cursorGlow?.Value ?? true;
    public static float VrMainMenuScale => Mathf.Clamp(_vrMainMenuScale?.Value ?? 1.0f, 0.70f, 1.50f);
    public static float VrMainMenuDistance => Mathf.Clamp(_vrMainMenuDistance?.Value ?? 1.0f, 0.70f, 1.60f);
    public static float VrQuickMenuScale => Mathf.Clamp(_vrQuickMenuScale?.Value ?? 1.0f, 0.70f, 1.50f);
    public static bool DisclaimerAccepted => _disclaimerAccepted?.Value ?? false;
    public static bool OnboardingCompleted => _onboardingCompleted?.Value ?? false;
    public static bool ExtTabsHintSeen => _extTabsHintSeen?.Value ?? false;
    public static string UiLanguage => string.IsNullOrWhiteSpace(_uiLanguage?.Value) ? "en" : _uiLanguage.Value.Trim();
    public static string LastSeenVersion => _lastSeenVersion?.Value ?? string.Empty;
    public static string DismissedUpdateVersion => _dismissedUpdateVersion?.Value ?? string.Empty;
    public static string QmQuickActionsOrder => _qmQuickActionsOrder?.Value ?? string.Empty;
    public static string MmQuickToolsOrder => _mmQuickToolsOrder?.Value ?? string.Empty;
    public static string DefaultInstancePrivacy => NormalizeInstancePrivacy(_defaultInstancePrivacy?.Value);
    public static string DefaultInstanceRegion => NormalizeInstanceRegion(_defaultInstanceRegion?.Value);
    public static string DefaultInstanceGroupId => _defaultInstanceGroupId?.Value ?? string.Empty;
    public static string QuickJoinInstancePrivacy => NormalizeQuickJoinPrivacy(_quickJoinInstancePrivacy?.Value);

    private static MelonPreferences_Entry<T> CreateHiddenEntry<T>(
        string identifier,
        T defaultValue,
        string displayName,
        string description)
    {
        var entry = _category.CreateEntry(identifier, defaultValue, displayName, description, is_hidden: true, dont_save_default: false);
        entry.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        return entry;
    }

    public static void Initialize()
    {
        // Hidden from external MelonPreferences UIs (UIExpansionKit, Mowods, etc.);
        // managed exclusively via LumenicMenu's Quick Menu toggles and native Settings panel.
        _category = MelonPreferences.CreateCategory("LumenicMenu", "LumenicMenu", is_hidden: true, should_save: true);

        _enableMainMenu = CreateHiddenEntry(
            "EnableMainMenu",
            true,
            "Enable Lumenic Main Menu",
            "Replace CVR's Main Menu with Lumenic UI.");

        _enableQuickMenu = CreateHiddenEntry(
            "EnableQuickMenu",
            true,
            "Enable Lumenic Quick Menu",
            "Replace CVR's Quick Menu with Lumenic UI.");

        _enableHud = CreateHiddenEntry(
            "EnableHud",
            true,
            "Enable Lumenic HUD",
            "Replace CVR's HUD, ChatBox HUD, and Portal indicator with unified Lumenic UGUI HUD.");

        _maxRefreshHz = CreateHiddenEntry(
            "MaxRefreshHz",
            60,
            "Max Redraw Refresh Rate (Hz)",
            "Caps dirty-frame pixel readback frequency (15-144 Hz) to preserve VR frametime.");

        _fontScale = CreateHiddenEntry(
            "FontScale",
            1.0f,
            "Text Size",
            "Global text size multiplier across Lumenic menus (presets: 80%, 100%, 120%, 140%; range 0.5-2.5).");

        // 100% was rebased to the old 125% look; saved sizes from before keep their on-screen size.
        _fontScaleBaseline = CreateHiddenEntry(
            "FontScaleBaseline",
            0,
            "Text Size Baseline",
            "Internal migration marker for the Text Size rebase.");
        if (_fontScaleBaseline.Value < 1)
        {
            if (Math.Abs(_fontScale.Value - 1.0f) > 0.001f)
                _fontScale.Value = Mathf.Clamp(Mathf.Round(_fontScale.Value / 1.25f * 20f) / 20f, 0.5f, 2.5f);
            _fontScaleBaseline.Value = 1;
            ScheduleSave();
        }

        _desktopScrollMultiplier = CreateHiddenEntry(
            "DesktopScrollMultiplier",
            24.0f,
            "Desktop Scroll Multiplier",
            "Multiplier converting CVR desktop mouse scrollValue (+/-0.12/notch) into Lumenic scroll lines.");

        _vrScrollMultiplier = CreateHiddenEntry(
            "VrScrollMultiplier",
            3.0f,
            "VR Stick Scroll Multiplier",
            "Multiplier converting CVR VR thumbstick per-frame scrollValue into Lumenic scroll lines.");

        _hudSpreadDesktop = CreateHiddenEntry(
            "HudSpreadDesktop",
            1.0f,
            "HUD Horizontal Spread (Desktop)",
            "Horizontal spread factor for edge-anchored HUD elements in Desktop mode (0.5-1.5).");

        _hudSpreadYDesktop = CreateHiddenEntry(
            "HudSpreadYDesktop",
            1.0f,
            "HUD Vertical Spread (Desktop)",
            "Vertical spread factor for top/bottom HUD elements in Desktop mode (0.5-1.5).");

        _hudSpreadVr = CreateHiddenEntry(
            "HudSpreadVr",
            1.0f,
            "HUD Horizontal Spread (VR)",
            "Horizontal spread factor for edge-anchored HUD elements in VR mode (0.5-1.5).");

        _hudSpreadYVr = CreateHiddenEntry(
            "HudSpreadYVr",
            1.0f,
            "HUD Vertical Spread (VR)",
            "Vertical spread factor for top/bottom HUD elements in VR mode (0.5-1.5).");

        _hudAlertsScaleDesktop = CreateHiddenEntry("HudAlertsScaleDesktop", 1.0f, "HUD Alerts & Icons Scale (Desktop)", "Scale for alert badges and status icons in Desktop mode (0.5-2.0).");
        _hudMicScaleDesktop = CreateHiddenEntry("HudMicScaleDesktop", 1.0f, "HUD Mic Icon Scale (Desktop)", "Scale for the mic pill in Desktop mode (0.5-2.0).");
        _hudNotificationsScaleDesktop = CreateHiddenEntry("HudNotificationsScaleDesktop", 1.0f, "HUD Notifications Scale (Desktop)", "Scale for notification toasts and join feed in Desktop mode (0.5-2.0).");
        _hudChatboxScaleDesktop = CreateHiddenEntry("HudChatboxScaleDesktop", 1.0f, "HUD ChatBox Scale (Desktop)", "Scale for the ChatBox / Portal card in Desktop mode (0.5-2.0).");
        _hudAlertsScaleVr = CreateHiddenEntry("HudAlertsScaleVr", 1.0f, "HUD Alerts & Icons Scale (VR)", "Scale for alert badges and status icons in VR mode (0.5-2.0).");
        _hudMicScaleVr = CreateHiddenEntry("HudMicScaleVr", 1.0f, "HUD Mic Icon Scale (VR)", "Scale for the mic pill in VR mode (0.5-2.0).");
        _hudNotificationsScaleVr = CreateHiddenEntry("HudNotificationsScaleVr", 1.0f, "HUD Notifications Scale (VR)", "Scale for notification toasts and join feed in VR mode (0.5-2.0).");
        _hudChatboxScaleVr = CreateHiddenEntry("HudChatboxScaleVr", 1.0f, "HUD ChatBox Scale (VR)", "Scale for the ChatBox / Portal card in VR mode (0.5-2.0).");

        _linearTextureMode = CreateHiddenEntry(
            "LinearTextureMode",
            false,
            "Texture2D Linear Color Space",
            "Milestone 1 calibration toggle: false = sRGB Texture2D, true = Linear Texture2D.");

        _perfLogging = CreateHiddenEntry(
            "PerfLogging",
            false,
            "Stopwatch Perf Logging",
            "Logs step, readback, upload, and blit timings in ms on active frames.");

        _uiClickSounds = CreateHiddenEntry(
            "UiClickSounds",
            true,
            "CVR UI Click & Hover Sounds",
            "Plays UI feedback sounds on Lumenic hover and button clicks.");

        _uiClickVolume = CreateHiddenEntry(
            "UiClickVolume",
            1.0f,
            "UI Click Sound Volume",
            "Volume multiplier (0.0-1.0) for LumenicMenu UI hover and click sounds.");

        _uiSoundPack = CreateHiddenEntry(
            "UiSoundPack",
            "SoftSub",
            "UI Sound Pack (SoftSub | Glass | Vanilla)",
            "Selects the Lumenic UI sound pack: 'SoftSub' (default warm click), 'Glass', or 'Vanilla' (CVR InterfaceAudio).");

        _enableRecentHistory = CreateHiddenEntry(
            "EnableRecentHistory",
            true,
            "Track Local Recent History",
            "Records and shows local Recent categories (Worlds, Avatars, Props, Users) in UserData/LumenicMenu/recent-history.json.");

        _enableMediaMetadata = CreateHiddenEntry(
            "EnableMediaMetadata",
            true,
            "Show Now Playing In Main Menu",
            "Reads the current Windows media session (title, artist) for the Main Menu Home Media card by running a small helper exe extracted to UserData/LumenicMenu.");

        _menuOpenDust = CreateHiddenEntry(
            "MenuOpenDust",
            true,
            "Menu Open Dust Animation",
            "Plays a short dust and smoke animation that forms each menu when it opens.");

        _qmModTabsIconOnly = CreateHiddenEntry(
            "QmModTabsIconOnly",
            false,
            "Quick Menu Mod Tabs Icons Only",
            "Show only icons for added mod tabs in the Quick Menu tab bar, with the mod name shown in a hover tooltip.");

        _qmPresetConfirmMode = CreateHiddenEntry(
            "QmPresetConfirmMode",
            "sync",
            "Quick Menu Outfit Preset Confirm Mode",
            "Controls whether selecting an outfit preset in Quick Menu requires Confirm: sync (follow Main Menu Auto Apply), on (always confirm), or off (instant apply).");

        _panelOpacity = CreateHiddenEntry(
            "PanelOpacity",
            0.90f,
            "Menu & HUD Panel Opacity",
            "Fallback background opacity multiplier when CVR's native GraphicsUIOpacity is unavailable (0.50 - 1.00).");

        _cursorGlow = CreateHiddenEntry(
            "CursorGlow",
            true,
            "Menu Cursor Glow",
            "Render the subtle cursor-follow hex-glow shader behind menu cards.");

        _vrMainMenuScale = CreateHiddenEntry(
            "VrMainMenuScale",
            1.0f,
            "VR Main Menu Scale",
            "Scale multiplier for Main Menu and its Virtual Keyboard in VR (0.70-1.50).");

        _vrMainMenuDistance = CreateHiddenEntry(
            "VrMainMenuDistance",
            1.0f,
            "VR Main Menu Distance",
            "Distance multiplier for Main Menu and its Virtual Keyboard in VR (0.70-1.60).");

        _vrQuickMenuScale = CreateHiddenEntry(
            "VrQuickMenuScale",
            1.0f,
            "VR Quick Menu Scale",
            "Scale multiplier for Quick Menu and its Virtual Keyboard in VR (0.70-1.50).");

        _disclaimerAccepted = CreateHiddenEntry(
            "DisclaimerAccepted",
            false,
            "First-Use Disclaimer Accepted",
            "Tracks whether the LumenicMenu first-use support and bug-reporting disclaimer modal has been acknowledged.");

        _onboardingCompleted = CreateHiddenEntry(
            "OnboardingCompleted",
            false,
            "Onboarding Completed",
            "Tracks whether the LumenicMenu onboarding wizard and guided tour have been completed or skipped.");

        _extTabsHintSeen = CreateHiddenEntry(
            "ExtTabsHintSeen",
            false,
            "Extension Tabs Hint Seen",
            "Tracks whether the Main Menu hint pointing at the mod and extension tabs has been dismissed.");

        _uiLanguage = CreateHiddenEntry(
            "UiLanguage",
            "en",
            "UI Language",
            "Active LumenicMenu interface language code (e.g. en, fi, ja, zh-CN).");

        _lastSeenVersion = CreateHiddenEntry(
            "LastSeenVersion",
            string.Empty,
            "Last Seen Mod Version",
            "Tracks the last LumenicMenu version whose bundled changelog modal was shown.");

        _dismissedUpdateVersion = CreateHiddenEntry(
            "DismissedUpdateVersion",
            string.Empty,
            "Dismissed Update Version",
            "Version string skipped by the user so the update modal does not reopen for that release.");

        _qmQuickActionsOrder = CreateHiddenEntry(
            "QmQuickActionsOrder",
            string.Empty,
            "Quick Menu Quick Actions Tile Order",
            "Comma-separated custom tile order for the Quick Menu Quick Actions 3x3 grid.");

        _mmQuickToolsOrder = CreateHiddenEntry(
            "MmQuickToolsOrder",
            string.Empty,
            "Main Menu Quick Tools Tile Order",
            "Comma-separated custom tile order for the Main Menu Quick Tools grid.");

        _defaultInstancePrivacy = CreateHiddenEntry(
            "DefaultInstancePrivacy",
            "Friends",
            "Default Instance Privacy",
            "Last selected privacy setting when creating a new instance.");

        _defaultInstanceRegion = CreateHiddenEntry(
            "DefaultInstanceRegion",
            "Eu",
            "Default Instance Region",
            "Last selected region when creating a new instance.");

        _defaultInstanceGroupId = CreateHiddenEntry(
            "DefaultInstanceGroupId",
            string.Empty,
            "Default Instance Group ID",
            "Last selected group ID when creating a group instance.");

        _quickJoinInstancePrivacy = CreateHiddenEntry(
            "QuickJoinInstancePrivacy",
            "Public",
            "Quick Join Fallback Instance Privacy",
            "Instance privacy used when Quick Join creates a new instance because none are available.");
    }

    private static void SetBool(MelonPreferences_Entry<bool> entry, bool value)
    {
        if (entry != null && entry.Value != value)
        {
            entry.Value = value;
            ScheduleSave();
        }
    }

    private static void SetString(MelonPreferences_Entry<string> entry, string value)
    {
        string safe = value ?? string.Empty;
        if (entry != null && !string.Equals(entry.Value, safe, StringComparison.Ordinal))
        {
            entry.Value = safe;
            ScheduleSave();
        }
    }

    private static void SetInt(MelonPreferences_Entry<int> entry, int value, int min, int max)
    {
        int clamped = Mathf.Clamp(value, min, max);
        if (entry != null && entry.Value != clamped)
        {
            entry.Value = clamped;
            ScheduleSave();
        }
    }

    private static void SetFloat(MelonPreferences_Entry<float> entry, float value, float min, float max, float eps = 0.001f)
    {
        float clamped = Mathf.Clamp(value, min, max);
        if (entry != null && Math.Abs(entry.Value - clamped) > eps)
        {
            entry.Value = clamped;
            ScheduleSave();
        }
    }

    private static string NormalizePresetConfirmMode(string mode) => mode switch
    {
        "on" => "on",
        "off" => "off",
        _ => "sync",
    };

    private static string NormalizeInstancePrivacy(string privacy) => privacy switch
    {
        "Public" => "Public",
        "FriendsOfFriends" => "FriendsOfFriends",
        "Friends" => "Friends",
        "EveryoneCanInvite" => "EveryoneCanInvite",
        "OwnerMustInvite" => "OwnerMustInvite",
        "Group" => "Group",
        "GroupPlus" => "GroupPlus",
        "GroupPublic" => "GroupPublic",
        _ => "Friends",
    };

    private static string NormalizeQuickJoinPrivacy(string privacy) => privacy switch
    {
        "Public" => "Public",
        "FriendsOfFriends" => "FriendsOfFriends",
        "Friends" => "Friends",
        "EveryoneCanInvite" => "EveryoneCanInvite",
        "OwnerMustInvite" => "OwnerMustInvite",
        _ => "Public",
    };

    private static string NormalizeInstanceRegion(string region) => region switch
    {
        "Eu" => "Eu",
        "Us" => "Us",
        "As" => "As",
        _ => "Eu",
    };

    public static void SetQuickJoinInstancePrivacy(string privacy)
    {
        SetString(_quickJoinInstancePrivacy, NormalizeQuickJoinPrivacy(privacy));
    }

    public static void SetInstanceDefaults(string privacy, string region, string groupId)
    {
        SetString(_defaultInstancePrivacy, NormalizeInstancePrivacy(privacy));
        SetString(_defaultInstanceRegion, NormalizeInstanceRegion(region));
        if (groupId != null)
            SetString(_defaultInstanceGroupId, groupId.Trim());
    }

    public static void SetQmQuickActionsOrder(string csv) => SetString(_qmQuickActionsOrder, csv);
    public static void SetMmQuickToolsOrder(string csv) => SetString(_mmQuickToolsOrder, csv);
    public static void SetUiClickSounds(bool value) => SetBool(_uiClickSounds, value);
    public static void SetUiClickVolume(float volume) => SetFloat(_uiClickVolume, volume, 0.0f, 1.0f, 0.005f);
    public static void SetMaxRefreshHz(int hz) => SetInt(_maxRefreshHz, hz, 15, 144);
    public static void SetFontScale(float scale) => SetFloat(_fontScale, scale, 0.5f, 2.5f);
    public static void SetEnableMainMenu(bool value)
    {
        bool wasFallback = _sessionFallbackMain;
        if (value) _sessionFallbackMain = false;
        SetBool(_enableMainMenu, value);
        if (wasFallback && !_sessionFallbackMain && _enableMainMenu?.Value == true)
            NotifyChanged();
    }

    public static void SetEnableQuickMenu(bool value)
    {
        bool wasFallback = _sessionFallbackQuick;
        if (value) _sessionFallbackQuick = false;
        SetBool(_enableQuickMenu, value);
        if (wasFallback && !_sessionFallbackQuick && _enableQuickMenu?.Value == true)
            NotifyChanged();
    }

    public static void SetSessionFallback()
    {
        _sessionFallbackMain = true;
        _sessionFallbackQuick = true;
        NotifyChanged();
    }
    public static void SetEnableHud(bool value) => SetBool(_enableHud, value);
    public static void SetEnableRecentHistory(bool value) => SetBool(_enableRecentHistory, value);
    public static void SetEnableMediaMetadata(bool value) => SetBool(_enableMediaMetadata, value);
    public static void SetMenuOpenDust(bool value) => SetBool(_menuOpenDust, value);
    public static void SetQmModTabsIconOnly(bool value) => SetBool(_qmModTabsIconOnly, value);
    public static void SetQmPresetConfirmMode(string mode) => SetString(_qmPresetConfirmMode, NormalizePresetConfirmMode(mode));
    public static void SetPanelOpacity(float opacity)
    {
        float clamped = Mathf.Clamp(opacity, 0.50f, 1.0f);
        var cvr = ABI_RC.Core.Savior.MetaPort.Instance?.settings;
        if (cvr != null)
        {
            cvr.SetSettingsFloat("GraphicsUIOpacity", Mathf.Round(clamped * 100f));
        }
        SetFloat(_panelOpacity, clamped, 0.50f, 1.0f);
        NotifyChanged();
    }
    public static void SetCursorGlow(bool enabled) => SetBool(_cursorGlow, enabled);
    public static void SetVrMainMenuScale(float value) => SetFloat(_vrMainMenuScale, Mathf.Round(value * 20f) / 20f, 0.7f, 1.5f);
    public static void SetVrMainMenuDistance(float value) => SetFloat(_vrMainMenuDistance, Mathf.Round(value * 20f) / 20f, 0.7f, 1.6f);
    public static void SetVrQuickMenuScale(float value) => SetFloat(_vrQuickMenuScale, Mathf.Round(value * 20f) / 20f, 0.7f, 1.5f);
    public static void SetDisclaimerAccepted(bool value) => SetBool(_disclaimerAccepted, value);
    public static void SetOnboardingCompleted(bool value) => SetBool(_onboardingCompleted, value);
    public static void SetExtTabsHintSeen(bool value) => SetBool(_extTabsHintSeen, value);
    public static void SetUiLanguage(string code)
    {
        string normalized = string.IsNullOrWhiteSpace(code) ? "en" : code.Trim();
        SetString(_uiLanguage, normalized);
    }
    public static void SetLastSeenVersion(string version) => SetString(_lastSeenVersion, version);
    public static void SetDismissedUpdateVersion(string version) => SetString(_dismissedUpdateVersion, version);
    public static void SetDesktopScrollMultiplier(float value) => SetFloat(_desktopScrollMultiplier, value, 4.0f, 64.0f, 0.01f);
    public static void SetVrScrollMultiplier(float value) => SetFloat(_vrScrollMultiplier, value, 0.5f, 12.0f, 0.01f);
    public static void SetHudSpread(bool isVr, float value) => SetFloat(isVr ? _hudSpreadVr : _hudSpreadDesktop, value, 0.5f, 1.5f, 0.005f);
    public static void SetHudSpreadY(bool isVr, float value) => SetFloat(isVr ? _hudSpreadYVr : _hudSpreadYDesktop, value, 0.5f, 1.5f, 0.005f);

    public static void SetUiSoundPack(string pack)
    {
        if (!string.IsNullOrWhiteSpace(pack))
            SetString(_uiSoundPack, pack);
    }

    public static void ResetVrMenuLayout()
    {
        if (_vrMainMenuScale != null) _vrMainMenuScale.Value = 1.0f;
        if (_vrMainMenuDistance != null) _vrMainMenuDistance.Value = 1.0f;
        if (_vrQuickMenuScale != null) _vrQuickMenuScale.Value = 1.0f;
        ScheduleSave();
    }

    public static void ResetHudLayout(bool isVr)
    {
        SetHudSpread(isVr, 1.0f);
        SetHudSpreadY(isVr, 1.0f);
        SetHudElementScale(isVr, "alerts", 1.0f);
        SetHudElementScale(isVr, "mic", 1.0f);
        SetHudElementScale(isVr, "notifications", 1.0f);
        SetHudElementScale(isVr, "chatbox", 1.0f);
    }

    public static void SetHudElementScale(bool isVr, string element, float value)
    {
        MelonPreferences_Entry<float> entry = element switch
        {
            "alerts" => isVr ? _hudAlertsScaleVr : _hudAlertsScaleDesktop,
            "mic" => isVr ? _hudMicScaleVr : _hudMicScaleDesktop,
            "notifications" => isVr ? _hudNotificationsScaleVr : _hudNotificationsScaleDesktop,
            "chatbox" => isVr ? _hudChatboxScaleVr : _hudChatboxScaleDesktop,
            _ => null
        };
        SetFloat(entry, value, 0.5f, 2.0f, 0.005f);
    }

    private static void ScheduleSave()
    {
        _savePending = true;
        _lastDirtyTime = Time.unscaledTime;
    }

    public static void FlushPendingSave(float now, bool force = false)
    {
        if (!_savePending)
            return;

        if (!force && (now - _lastDirtyTime) < SaveDebounceSeconds)
            return;

        _savePending = false;
        MelonPreferences.Save();
    }

    private static void NotifyChanged()
    {
        OnSettingsChanged?.Invoke();
    }
}
