using System.Reflection;
using ABI_RC.Core.InteractionSystem;
using ABI_RC.Systems.ContentClones;
using HarmonyLib;
using UnityEngine;

namespace LumenicMenu.Bridge;

/// <summary>
/// Hides CVR's world-space MiniMe clone while Lumenic Quick Menu owns the surface
/// (replaced by the GPU-composited turntable preview) and restores MiniMe scale on disable.
/// </summary>
internal static class AvatarStageManager
{
    private static readonly FieldInfo MiniMeCloneHolderField =
        AccessTools.Field(typeof(MiniMe), "_cloneHolderObject");

    private static Vector3 _originalScale = Vector3.one;

    /// <summary>
    /// Called from the Harmony postfix on MiniMe.UpdateQuickMenuPosition.
    /// Zero-scales MiniMe while Lumenic Quick Menu is active without mutating activeSelf.
    /// </summary>
    public static void ApplyMiniMePostfix()
    {
        if (CVR_MenuManager.Instance == null || !CVR_MenuManager.Instance.IsViewShown || MiniMeCloneHolderField == null)
            return;

        GameObject cloneHolder = MiniMeCloneHolderField.GetValue(null) as GameObject;
        if (cloneHolder == null || !cloneHolder.activeSelf)
            return;

        Vector3 current = cloneHolder.transform.localScale;
        if (current != Vector3.zero)
            _originalScale = current;
        cloneHolder.transform.localScale = Vector3.zero;
    }

    public static void RestoreMiniMeScale()
    {
        try
        {
            if (MiniMeCloneHolderField?.GetValue(null) is GameObject cloneHolder && cloneHolder != null)
            {
                if (cloneHolder.transform.localScale == Vector3.zero)
                    cloneHolder.transform.localScale = _originalScale;
            }
        }
        catch
        {
            // Ignore if MiniMe is not initialized.
        }
    }
}
