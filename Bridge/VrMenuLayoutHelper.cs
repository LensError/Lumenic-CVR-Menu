using System;
using System.Reflection;
using ABI_RC.Core.InteractionSystem;
using ABI_RC.Core.Savior;
using ABI_RC.Core.UI.UIRework.Managers;
using HarmonyLib;
using MelonLoader;

namespace LumenicMenu.Bridge;

/// <summary>
/// Applies LumenicMenu's VR menu scale and distance modifiers onto ChilloutVR's native
/// MenuPositionHelperBase instances (Main Menu, Quick Menu, and Virtual Keyboard).
/// </summary>
internal static class VrMenuLayoutHelper
{
    private static readonly PropertyInfo CustomScaleProp =
        AccessTools.Property(typeof(MenuPositionHelperBase), "CustomMenuScaleModifier");
    private static readonly FieldInfo CustomScaleField =
        AccessTools.Field(typeof(MenuPositionHelperBase), "<CustomMenuScaleModifier>k__BackingField");
    private static readonly PropertyInfo DistanceModProp =
        AccessTools.Property(typeof(MenuPositionHelperBase), "MenuDistanceModifier");
    private static readonly FieldInfo DistanceModField =
        AccessTools.Field(typeof(MenuPositionHelperBase), "<MenuDistanceModifier>k__BackingField");
    private static readonly MethodInfo UpdateScaleMethod =
        AccessTools.Method(typeof(MenuPositionHelperBase), "UpdateMenuScale", Type.EmptyTypes);
    private static readonly MethodInfo UpdatePosMethod =
        AccessTools.Method(typeof(MenuPositionHelperBase), "UpdateMenuPosition", new[] { typeof(bool) });

    private static bool _loggedError;

    private static bool IsInVr => MetaPort.Instance != null && MetaPort.Instance.isUsingVr;

    public static void ApplyAll(bool forceReposition)
    {
        if (!IsInVr)
            return;

        try
        {
            CVRMainMenuPositionHelper mm = CVRMainMenuPositionHelper.Instance;
            if (mm != null)
            {
                SetScaleAndDistance(mm, Settings.VrMainMenuScale, Settings.VrMainMenuDistance);
                UpdateScaleMethod?.Invoke(mm, null);
                if (forceReposition && ViewManager.Instance != null && ViewManager.Instance.IsViewShown)
                    UpdatePosMethod?.Invoke(mm, new object[] { true });
            }

            CVRQuickMenuPositionHelper qm = CVRQuickMenuPositionHelper.Instance;
            if (qm != null)
            {
                SetScaleOnly(qm, Settings.VrQuickMenuScale);
                UpdateScaleMethod?.Invoke(qm, null);
            }

            if (KeyboardManager.Instance != null && KeyboardManager.Instance.IsViewShown)
            {
                ApplyKeyboard(forceReposition);
            }
        }
        catch (Exception ex)
        {
            LogOnce($"ApplyAll failed: {ex.InnerException?.Message ?? ex.Message}");
        }
    }

    public static void ApplyKeyboard(bool forceReposition = true)
    {
        if (!IsInVr)
            return;

        try
        {
            CVRKeyboardPositionHelper kb = CVRKeyboardPositionHelper.Instance;
            if (kb == null)
                return;

            bool fromQuickMenu = IsKeyboardFromQuickMenu();
            float scale = fromQuickMenu ? Settings.VrQuickMenuScale : Settings.VrMainMenuScale;
            float distance = fromQuickMenu ? 1.0f : Settings.VrMainMenuDistance;

            SetScaleAndDistance(kb, scale, distance);
            UpdateScaleMethod?.Invoke(kb, null);
            if (forceReposition)
                UpdatePosMethod?.Invoke(kb, new object[] { true });
        }
        catch (Exception ex)
        {
            LogOnce($"ApplyKeyboard failed: {ex.InnerException?.Message ?? ex.Message}");
        }
    }

    private static bool IsKeyboardFromQuickMenu()
    {
        try
        {
            KeyboardManager km = KeyboardManager.Instance;
            if (km != null && km.KeyboardOpenSource.HasValue)
            {
                string src = km.KeyboardOpenSource.Value.ToString();
                if (src.IndexOf("Quick", StringComparison.OrdinalIgnoreCase) >= 0)
                    return true;
                if (src.IndexOf("Main", StringComparison.OrdinalIgnoreCase) >= 0)
                    return false;
            }
        }
        catch
        {
            // Fall back to visible menu heuristic below.
        }

        bool qmOpen = CVR_MenuManager.Instance != null && CVR_MenuManager.Instance.IsViewShown;
        bool mmOpen = ViewManager.Instance != null && ViewManager.Instance.IsViewShown;
        return qmOpen && !mmOpen;
    }

    private static void SetScaleAndDistance(MenuPositionHelperBase helper, float scale, float distance)
    {
        SetScaleOnly(helper, scale);

        if (DistanceModProp != null && DistanceModProp.CanWrite)
            DistanceModProp.SetValue(helper, distance);
        else
            DistanceModField?.SetValue(helper, distance);
    }

    private static void SetScaleOnly(MenuPositionHelperBase helper, float scale)
    {
        if (CustomScaleProp != null && CustomScaleProp.CanWrite)
            CustomScaleProp.SetValue(helper, scale);
        else
            CustomScaleField?.SetValue(helper, scale);
    }

    private static void LogOnce(string msg)
    {
        if (_loggedError)
            return;
        _loggedError = true;
        MelonLogger.Warning($"[LumenicMenu] VrMenuLayoutHelper: {msg}");
    }
}
