using System.Reflection;
using ABI_RC.Core.InteractionSystem;
using ABI_RC.Core.Savior;
using ABI_RC.Systems.UI.UILib.Features;
using HarmonyLib;
using MelonLoader;

namespace LumenicMenu.Bridge;

/// <summary>
/// Drives CVR's native Quick Menu hand placement (grab-to-reposition mode and the
/// "Anchored To Hand" setting) and reports changes to the native UI.
/// </summary>
internal static class QuickMenuPlacement
{
    private static readonly PropertyInfo AnchorToHandProp =
        AccessTools.Property(typeof(QuickMenuSettings), nameof(QuickMenuSettings.AnchorToHand));

    private static bool _lastMoveMode;
    private static bool _lastAnchor = true;

    public static void EnterMoveMode(LumenicMenuMod mod)
    {
        CVR_MenuManager qm = CVR_MenuManager.Instance;
        if (qm == null || MetaPort.Instance == null || !MetaPort.Instance.isUsingVr || !QuickMenuSettings.AnchorToHand)
            return;
        if (!qm.IsViewShown)
        {
            ViewManager.Instance?.UiStateToggle(show: false);
            qm.ToggleQuickMenu(show: true);
        }
        if (!qm.IsQuickMenuInGrabMode)
            qm.EnterRepositionMode();
        mod.MarkStateDirty(StateDomain.Core);
    }

    public static void SetAnchorToHand(bool value)
    {
        CVRSettings settings = MetaPort.Instance?.settings;
        if (settings == null)
            return;
        settings.SetSettingsBool(QuickMenuSettings.AnchorToHandSettingName, value);
        settings.settingsHaveChanged = true;
        try
        {
            AnchorToHandProp?.SetValue(null, value);
            CVRQuickMenuPositionHelper.Instance?.ResetMenuOpenState();
        }
        catch (System.Exception ex)
        {
            MelonLogger.Warning($"[LumenicMenu] QuickMenuPlacement.SetAnchorToHand failed: {ex.Message}");
        }
    }

    /// <summary>Per-frame: marks Core dirty when grab mode or the anchor setting changes.</summary>
    public static void Poll(LumenicMenuMod mod)
    {
        bool moveMode = CVR_MenuManager.Instance != null && CVR_MenuManager.Instance.IsQuickMenuInGrabMode;
        bool anchor = QuickMenuSettings.AnchorToHand;
        if (moveMode == _lastMoveMode && anchor == _lastAnchor)
            return;
        _lastMoveMode = moveMode;
        _lastAnchor = anchor;
        mod.MarkStateDirty(StateDomain.Core);
    }
}
