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
    private static MelonPreferences_Entry<float> _uiScale;
    private static MelonPreferences_Entry<float> _fontScale;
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
    private static MelonPreferences_Entry<string> _uiSoundPack;
    private static MelonPreferences_Entry<bool> _enableRecentHistory;
    private static MelonPreferences_Entry<bool> _qmModTabsIconOnly;
    private static MelonPreferences_Entry<string> _qmPresetConfirmMode;
    private static MelonPreferences_Entry<float> _panelOpacity;
    private static MelonPreferences_Entry<bool> _cursorGlow;
    private static MelonPreferences_Entry<float> _vrMainMenuScale;
    private static MelonPreferences_Entry<float> _vrMainMenuDistance;
    private static MelonPreferences_Entry<float> _vrQuickMenuScale;
    private static MelonPreferences_Entry<bool> _disclaimerAccepted;
    private static MelonPreferences_Entry<string> _lastSeenVersion;
    private static MelonPreferences_Entry<string> _dismissedUpdateVersion;
    private static MelonPreferences_Entry<string> _qmQuickActionsOrder;
    private static MelonPreferences_Entry<string> _mmQuickToolsOrder;

    private const float SaveDebounceSeconds = 0.5f;
    private static bool _savePending;
    private static float _lastDirtyTime;

    public static event Action OnSettingsChanged;

    public static bool EnableMainMenu => _enableMainMenu?.Value ?? true;
    public static bool EnableQuickMenu => _enableQuickMenu?.Value ?? true;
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
    public static string UiSoundPack => _uiSoundPack?.Value ?? "SoftSub";
    public static bool EnableRecentHistory => _enableRecentHistory?.Value ?? true;
    public static bool QmModTabsIconOnly => _qmModTabsIconOnly?.Value ?? false;
    public static string QmPresetConfirmMode => NormalizePresetConfirmMode(_qmPresetConfirmMode?.Value);
    public static float PanelOpacity => Mathf.Clamp(_panelOpacity?.Value ?? 1.0f, 0.50f, 1.0f);
    public static bool CursorGlow => _cursorGlow?.Value ?? true;
    public static float VrMainMenuScale => Mathf.Clamp(_vrMainMenuScale?.Value ?? 1.0f, 0.70f, 1.50f);
    public static float VrMainMenuDistance => Mathf.Clamp(_vrMainMenuDistance?.Value ?? 1.0f, 0.70f, 1.60f);
    public static float VrQuickMenuScale => Mathf.Clamp(_vrQuickMenuScale?.Value ?? 1.0f, 0.70f, 1.50f);
    public static bool DisclaimerAccepted => _disclaimerAccepted?.Value ?? false;
    public static string LastSeenVersion => _lastSeenVersion?.Value ?? string.Empty;
    public static string DismissedUpdateVersion => _dismissedUpdateVersion?.Value ?? string.Empty;
    public static string QmQuickActionsOrder => _qmQuickActionsOrder?.Value ?? string.Empty;
    public static string MmQuickToolsOrder => _mmQuickToolsOrder?.Value ?? string.Empty;

    private static MelonPreferences_Entry<T> CreateHiddenEntry<T>(
        string identifier,
        T defaultValue,
        string displayName,
        string description)
        => _category.CreateEntry(identifier, defaultValue, displayName, description, is_hidden: true, dont_save_default: false);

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

        _uiScale = CreateHiddenEntry(
            "UiScale",
            1.0f,
            "UI Scale Factor",
            "Legacy DPI scale factor (deprecated; use Text Size instead).");
        if (Mathf.Abs(_uiScale.Value - 1.0f) > 0.001f)
            _uiScale.Value = 1.0f;

        _fontScale = CreateHiddenEntry(
            "FontScale",
            1.0f,
            "Text Size",
            "Global text size multiplier across Lumenic menus (presets: 75%, 100%, 125%, 150%; range 0.5-2.5).");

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
            1.0f,
            "Menu & HUD Panel Opacity",
            "Background opacity multiplier for menu cards and HUD elements (0.50 - 1.00).");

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

        _enableMainMenu.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _enableQuickMenu.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _enableHud.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _maxRefreshHz.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _uiScale.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _fontScale.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _desktopScrollMultiplier.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _vrScrollMultiplier.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudSpreadDesktop.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudSpreadYDesktop.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudSpreadVr.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudSpreadYVr.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudAlertsScaleDesktop.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudMicScaleDesktop.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudNotificationsScaleDesktop.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudChatboxScaleDesktop.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudAlertsScaleVr.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudMicScaleVr.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudNotificationsScaleVr.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _hudChatboxScaleVr.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _linearTextureMode.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _perfLogging.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _uiClickSounds.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _uiSoundPack.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _enableRecentHistory.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _qmModTabsIconOnly.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _qmPresetConfirmMode.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _panelOpacity.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _cursorGlow.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _vrMainMenuScale.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _vrMainMenuDistance.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _vrQuickMenuScale.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _disclaimerAccepted.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _lastSeenVersion.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _dismissedUpdateVersion.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _qmQuickActionsOrder.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
        _mmQuickToolsOrder.OnEntryValueChanged.Subscribe((_, _) => NotifyChanged());
    }

    public static void SetQmQuickActionsOrder(string csv)
    {
        string safe = csv ?? string.Empty;
        if (_qmQuickActionsOrder != null && _qmQuickActionsOrder.Value != safe)
        {
            _qmQuickActionsOrder.Value = safe;
            ScheduleSave();
        }
    }

    public static void SetMmQuickToolsOrder(string csv)
    {
        string safe = csv ?? string.Empty;
        if (_mmQuickToolsOrder != null && _mmQuickToolsOrder.Value != safe)
        {
            _mmQuickToolsOrder.Value = safe;
            ScheduleSave();
        }
    }

    public static void SetUiClickSounds(bool value)
    {
        if (_uiClickSounds != null && _uiClickSounds.Value != value)
        {
            _uiClickSounds.Value = value;
            ScheduleSave();
        }
    }

    public static void SetUiSoundPack(string pack)
    {
        if (_uiSoundPack != null && !string.IsNullOrWhiteSpace(pack) && _uiSoundPack.Value != pack)
        {
            _uiSoundPack.Value = pack;
            ScheduleSave();
        }
    }

    public static void SetMaxRefreshHz(int hz)
    {
        int clamped = Mathf.Clamp(hz, 15, 144);
        if (_maxRefreshHz != null && _maxRefreshHz.Value != clamped)
        {
            _maxRefreshHz.Value = clamped;
            ScheduleSave();
        }
    }

    public static void SetFontScale(float scale)
    {
        float clamped = Mathf.Clamp(scale, 0.5f, 2.5f);
        if (_fontScale != null && Math.Abs(_fontScale.Value - clamped) > 0.001f)
        {
            _fontScale.Value = clamped;
            ScheduleSave();
        }
    }

    public static void SetEnableMainMenu(bool value)
    {
        if (_enableMainMenu != null && _enableMainMenu.Value != value)
        {
            _enableMainMenu.Value = value;
            ScheduleSave();
        }
    }

    public static void SetEnableQuickMenu(bool value)
    {
        if (_enableQuickMenu != null && _enableQuickMenu.Value != value)
        {
            _enableQuickMenu.Value = value;
            ScheduleSave();
        }
    }

    public static void SetEnableHud(bool value)
    {
        if (_enableHud != null && _enableHud.Value != value)
        {
            _enableHud.Value = value;
            ScheduleSave();
        }
    }

    public static void SetLinearTextureMode(bool value)
    {
        if (_linearTextureMode != null && _linearTextureMode.Value != value)
        {
            _linearTextureMode.Value = value;
            ScheduleSave();
        }
    }

    public static void SetEnableRecentHistory(bool value)
    {
        if (_enableRecentHistory != null && _enableRecentHistory.Value != value)
        {
            _enableRecentHistory.Value = value;
            ScheduleSave();
        }
    }

    public static void SetQmModTabsIconOnly(bool value)
    {
        if (_qmModTabsIconOnly != null && _qmModTabsIconOnly.Value != value)
        {
            _qmModTabsIconOnly.Value = value;
            ScheduleSave();
        }
    }

    private static string NormalizePresetConfirmMode(string mode)
    {
        return mode switch
        {
            "on" => "on",
            "off" => "off",
            _ => "sync",
        };
    }

    public static void SetQmPresetConfirmMode(string mode)
    {
        string normalized = NormalizePresetConfirmMode(mode);
        if (_qmPresetConfirmMode != null && !string.Equals(_qmPresetConfirmMode.Value, normalized, StringComparison.Ordinal))
        {
            _qmPresetConfirmMode.Value = normalized;
            ScheduleSave();
        }
    }

    public static void SetPanelOpacity(float opacity)
    {
        float clamped = Mathf.Clamp(opacity, 0.50f, 1.0f);
        if (_panelOpacity != null && Mathf.Abs(_panelOpacity.Value - clamped) > 0.001f)
        {
            _panelOpacity.Value = clamped;
            ScheduleSave();
        }
    }

    public static void SetCursorGlow(bool enabled)
    {
        if (_cursorGlow != null && _cursorGlow.Value != enabled)
        {
            _cursorGlow.Value = enabled;
            ScheduleSave();
        }
    }

    public static void SetVrMainMenuScale(float value)
    {
        float clamped = Mathf.Clamp(Mathf.Round(value * 20f) / 20f, 0.7f, 1.5f);
        if (_vrMainMenuScale != null && Mathf.Abs(_vrMainMenuScale.Value - clamped) > 0.001f)
        {
            _vrMainMenuScale.Value = clamped;
            ScheduleSave();
        }
    }

    public static void SetVrMainMenuDistance(float value)
    {
        float clamped = Mathf.Clamp(Mathf.Round(value * 20f) / 20f, 0.7f, 1.6f);
        if (_vrMainMenuDistance != null && Mathf.Abs(_vrMainMenuDistance.Value - clamped) > 0.001f)
        {
            _vrMainMenuDistance.Value = clamped;
            ScheduleSave();
        }
    }

    public static void SetVrQuickMenuScale(float value)
    {
        float clamped = Mathf.Clamp(Mathf.Round(value * 20f) / 20f, 0.7f, 1.5f);
        if (_vrQuickMenuScale != null && Mathf.Abs(_vrQuickMenuScale.Value - clamped) > 0.001f)
        {
            _vrQuickMenuScale.Value = clamped;
            ScheduleSave();
        }
    }

    public static void ResetVrMenuLayout()
    {
        if (_vrMainMenuScale != null) _vrMainMenuScale.Value = 1.0f;
        if (_vrMainMenuDistance != null) _vrMainMenuDistance.Value = 1.0f;
        if (_vrQuickMenuScale != null) _vrQuickMenuScale.Value = 1.0f;
        ScheduleSave();
    }

    public static void SetDisclaimerAccepted(bool value)
    {
        if (_disclaimerAccepted != null && _disclaimerAccepted.Value != value)
        {
            _disclaimerAccepted.Value = value;
            ScheduleSave();
        }
    }

    public static void SetLastSeenVersion(string version)
    {
        string safe = version ?? string.Empty;
        if (_lastSeenVersion != null && _lastSeenVersion.Value != safe)
        {
            _lastSeenVersion.Value = safe;
            ScheduleSave();
        }
    }

    public static void SetDismissedUpdateVersion(string version)
    {
        string safe = version ?? string.Empty;
        if (_dismissedUpdateVersion != null && _dismissedUpdateVersion.Value != safe)
        {
            _dismissedUpdateVersion.Value = safe;
            ScheduleSave();
        }
    }

    public static void SetDesktopScrollMultiplier(float value)
    {
        float clamped = Mathf.Clamp(value, 4.0f, 64.0f);
        if (_desktopScrollMultiplier != null && Math.Abs(_desktopScrollMultiplier.Value - clamped) > 0.01f)
        {
            _desktopScrollMultiplier.Value = clamped;
            ScheduleSave();
        }
    }

    public static void SetVrScrollMultiplier(float value)
    {
        float clamped = Mathf.Clamp(value, 0.5f, 12.0f);
        if (_vrScrollMultiplier != null && Math.Abs(_vrScrollMultiplier.Value - clamped) > 0.01f)
        {
            _vrScrollMultiplier.Value = clamped;
            ScheduleSave();
        }
    }

    public static void SetHudSpread(bool isVr, float value)
    {
        var entry = isVr ? _hudSpreadVr : _hudSpreadDesktop;
        float clamped = Mathf.Clamp(value, 0.5f, 1.5f);
        if (entry != null && Math.Abs(entry.Value - clamped) > 0.005f)
        {
            entry.Value = clamped;
            ScheduleSave();
        }
    }

    public static void SetHudSpreadY(bool isVr, float value)
    {
        var entry = isVr ? _hudSpreadYVr : _hudSpreadYDesktop;
        float clamped = Mathf.Clamp(value, 0.5f, 1.5f);
        if (entry != null && Math.Abs(entry.Value - clamped) > 0.005f)
        {
            entry.Value = clamped;
            ScheduleSave();
        }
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
        float clamped = Mathf.Clamp(value, 0.5f, 2.0f);
        if (entry != null && Math.Abs(entry.Value - clamped) > 0.005f)
        {
            entry.Value = clamped;
            ScheduleSave();
        }
    }

    public static void SetPerfLogging(bool value)
    {
        if (_perfLogging != null && _perfLogging.Value != value)
        {
            _perfLogging.Value = value;
            ScheduleSave();
        }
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
