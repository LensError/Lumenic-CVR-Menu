using System;
using System.Collections;
using System.Collections.Generic;
using System.Reflection;
using ABI_RC.Core.Player;
using ABI_RC.Core.Savior;
using ABI_RC.Core.Util.AnimatorManager;
using ABI_RC.Systems.GameEventSystem;
using HarmonyLib;

namespace LumenicMenu.Bridge;

/// <summary>
/// Centralized Stable/Nightly ChilloutVR runtime capability probes.
/// Every shim block carries a greppable CVR-COMPAT tag and is logged in .notes/CVR_REFS_AND_COMPAT.md.
/// </summary>
internal static class GameCompat
{
    // [CVR-COMPAT: animator-manager-decouple]
    // Stable: AvatarAnimatorManager : CVRAnimatorManager (Parameters<string, ParamDef>, GetParameter, SetParameter, ResetManager on base).
    // Nightly: AvatarAnimatorManager is standalone (Parameters<string, AvatarParam> and methods declared directly on AvatarAnimatorManager).
    private delegate void ResetManagerFn(AvatarAnimatorManager instance);
    private delegate bool TryGetFloatFn(AvatarAnimatorManager instance, string name, out float value);
    private delegate bool TryGetIntFn(AvatarAnimatorManager instance, string name, out int value);
    private delegate bool TryGetBoolFn(AvatarAnimatorManager instance, string name, out bool value);
    private delegate void SetFloatFn(AvatarAnimatorManager instance, string name, float value);
    private delegate void SetIntFn(AvatarAnimatorManager instance, string name, int value);
    private delegate void SetBoolFn(AvatarAnimatorManager instance, string name, bool value);

    private const BindingFlags HierarchyPublicInstance =
        BindingFlags.Instance | BindingFlags.Public | BindingFlags.FlattenHierarchy;

    private static readonly FieldInfo AnimatorParametersField =
        typeof(AvatarAnimatorManager).GetField("Parameters", HierarchyPublicInstance);

    private static readonly MethodInfo ResetManagerMethod =
        typeof(AvatarAnimatorManager).GetMethod("ResetManager", HierarchyPublicInstance, null, Type.EmptyTypes, null);
    private static readonly ResetManagerFn ResetManagerDel =
        BindDelegate<ResetManagerFn>(ResetManagerMethod);

    private static readonly MethodInfo GetFloatParamMethod =
        typeof(AvatarAnimatorManager).GetMethod("GetParameter", HierarchyPublicInstance, null, new[] { typeof(string), typeof(float).MakeByRefType() }, null);
    private static readonly TryGetFloatFn TryGetFloatDel =
        BindDelegate<TryGetFloatFn>(GetFloatParamMethod);

    private static readonly MethodInfo GetIntParamMethod =
        typeof(AvatarAnimatorManager).GetMethod("GetParameter", HierarchyPublicInstance, null, new[] { typeof(string), typeof(int).MakeByRefType() }, null);
    private static readonly TryGetIntFn TryGetIntDel =
        BindDelegate<TryGetIntFn>(GetIntParamMethod);

    private static readonly MethodInfo GetBoolParamMethod =
        typeof(AvatarAnimatorManager).GetMethod("GetParameter", HierarchyPublicInstance, null, new[] { typeof(string), typeof(bool).MakeByRefType() }, null);
    private static readonly TryGetBoolFn TryGetBoolDel =
        BindDelegate<TryGetBoolFn>(GetBoolParamMethod);

    private static readonly MethodInfo SetFloatParamMethod =
        typeof(AvatarAnimatorManager).GetMethod("SetParameter", HierarchyPublicInstance, null, new[] { typeof(string), typeof(float) }, null);
    private static readonly SetFloatFn SetFloatDel =
        BindDelegate<SetFloatFn>(SetFloatParamMethod);

    private static readonly MethodInfo SetIntParamMethod =
        typeof(AvatarAnimatorManager).GetMethod("SetParameter", HierarchyPublicInstance, null, new[] { typeof(string), typeof(int) }, null);
    private static readonly SetIntFn SetIntDel =
        BindDelegate<SetIntFn>(SetIntParamMethod);

    private static readonly MethodInfo SetBoolParamMethod =
        typeof(AvatarAnimatorManager).GetMethod("SetParameter", HierarchyPublicInstance, null, new[] { typeof(string), typeof(bool) }, null);
    private static readonly SetBoolFn SetBoolDel =
        BindDelegate<SetBoolFn>(SetBoolParamMethod);

    // [CVR-COMPAT: playerbase-placeholder-avatar]
    // Stable: public bool IsAvatarBlocked { get; set; } | Nightly: public bool IsPlaceholderAvatar;
    private static readonly PropertyInfo PlayerBaseIsAvatarBlockedProp =
        typeof(PlayerBase).GetProperty("IsAvatarBlocked", BindingFlags.Public | BindingFlags.Instance);
    private static readonly FieldInfo PlayerBaseIsPlaceholderField =
        typeof(PlayerBase).GetField("IsPlaceholderAvatar", BindingFlags.Public | BindingFlags.Instance);

    // [CVR-COMPAT: audio-management-ns]
    // Stable: ABI_RC.Core.Base.AudioManagement | Nightly: ABI_RC.Systems.Audio.AudioManagement
    private static readonly MethodInfo ToggleMicrophoneMethod = ResolveToggleMicrophoneMethod();

    // [CVR-COMPAT: audio-level-settings]
    // Stable: AudioMaster / AudioPlayerVoice / AudioVideoPlayer / AudioUi (0..100%)
    // Nightly: AudioMasterLevel / AudioPlayerVoiceLevel / AudioVideoPlayerLevel / AudioUiLevel (0..150%) + legacy migration keys kept in _settings
    private static readonly FieldInfo CvrSettingsDictField = AccessTools.Field(typeof(CVRSettings), "_settings");
    private static bool? _cachedUsesAudioLevels;

    private static readonly HashSet<string> LegacyAudioVolumeKeys = new HashSet<string>(StringComparer.Ordinal)
    {
        "AudioMaster",
        "AudioPlayerVoice",
        "AudioWorldSFX",
        "AudioAvatar",
        "AudioUi",
        "AudioProp",
        "AudioVideoPlayer",
        "AudioChatBox",
        "AudioTTSVolume",
        "AudioLocalTTSVolume"
    };

    private static T BindDelegate<T>(MethodInfo method) where T : Delegate
    {
        if (method == null)
            return null;
        return Delegate.CreateDelegate(typeof(T), method, throwOnBindFailure: false) as T;
    }

    // [CVR-COMPAT: animator-manager-decouple]
    public static void ResetAnimatorManager(AvatarAnimatorManager am)
    {
        if (am == null)
            return;
        if (ResetManagerDel != null)
        {
            ResetManagerDel(am);
            return;
        }
        ResetManagerMethod?.Invoke(am, null);
    }

    // [CVR-COMPAT: animator-manager-decouple]
    public static bool TryGetParameter(AvatarAnimatorManager am, string name, out float value)
    {
        if (am != null && !string.IsNullOrEmpty(name))
        {
            if (TryGetFloatDel != null)
                return TryGetFloatDel(am, name, out value);
            if (GetFloatParamMethod != null)
            {
                object[] args = { name, 0f };
                if (GetFloatParamMethod.Invoke(am, args) is bool ok && ok)
                {
                    value = (float)args[1];
                    return true;
                }
            }
        }
        value = 0f;
        return false;
    }

    // [CVR-COMPAT: animator-manager-decouple]
    public static bool TryGetParameter(AvatarAnimatorManager am, string name, out int value)
    {
        if (am != null && !string.IsNullOrEmpty(name))
        {
            if (TryGetIntDel != null)
                return TryGetIntDel(am, name, out value);
            if (GetIntParamMethod != null)
            {
                object[] args = { name, 0 };
                if (GetIntParamMethod.Invoke(am, args) is bool ok && ok)
                {
                    value = (int)args[1];
                    return true;
                }
            }
        }
        value = 0;
        return false;
    }

    // [CVR-COMPAT: animator-manager-decouple]
    public static bool TryGetParameter(AvatarAnimatorManager am, string name, out bool value)
    {
        if (am != null && !string.IsNullOrEmpty(name))
        {
            if (TryGetBoolDel != null)
                return TryGetBoolDel(am, name, out value);
            if (GetBoolParamMethod != null)
            {
                object[] args = { name, false };
                if (GetBoolParamMethod.Invoke(am, args) is bool ok && ok)
                {
                    value = (bool)args[1];
                    return true;
                }
            }
        }
        value = false;
        return false;
    }

    // [CVR-COMPAT: animator-manager-decouple]
    public static void SetParameter(AvatarAnimatorManager am, string name, float value)
    {
        if (am == null || string.IsNullOrEmpty(name))
            return;
        if (SetFloatDel != null)
            SetFloatDel(am, name, value);
        else
            SetFloatParamMethod?.Invoke(am, new object[] { name, value });
    }

    // [CVR-COMPAT: animator-manager-decouple]
    public static void SetParameter(AvatarAnimatorManager am, string name, int value)
    {
        if (am == null || string.IsNullOrEmpty(name))
            return;
        if (SetIntDel != null)
            SetIntDel(am, name, value);
        else
            SetIntParamMethod?.Invoke(am, new object[] { name, value });
    }

    // [CVR-COMPAT: animator-manager-decouple]
    public static void SetParameter(AvatarAnimatorManager am, string name, bool value)
    {
        if (am == null || string.IsNullOrEmpty(name))
            return;
        if (SetBoolDel != null)
            SetBoolDel(am, name, value);
        else
            SetBoolParamMethod?.Invoke(am, new object[] { name, value });
    }

    // [CVR-COMPAT: animator-manager-decouple]
    public static void CopyAnimatorParameters(AvatarAnimatorManager source, AvatarAnimatorManager target)
    {
        if (source == null || target == null || AnimatorParametersField == null)
            return;

        if (AnimatorParametersField.GetValue(source) is not IDictionary dict)
            return;

        foreach (object rawKey in dict.Keys)
        {
            if (rawKey is not string key || string.IsNullOrEmpty(key))
                continue;

            if (TryGetParameter(source, key, out float fVal))
                SetParameter(target, key, fVal);
            else if (TryGetParameter(source, key, out int iVal))
                SetParameter(target, key, iVal);
            else if (TryGetParameter(source, key, out bool bVal))
                SetParameter(target, key, bVal);
        }
    }

    // [CVR-COMPAT: playerbase-placeholder-avatar]
    public static bool IsAvatarBlocked(PlayerBase player)
    {
        if (player == null)
            return false;
        if (player.IsAvatarBlockedAlt)
            return true;
        if (PlayerBaseIsPlaceholderField != null && PlayerBaseIsPlaceholderField.GetValue(player) is bool placeholder && placeholder)
            return true;
        if (PlayerBaseIsAvatarBlockedProp != null && PlayerBaseIsAvatarBlockedProp.GetValue(player) is bool blocked && blocked)
            return true;
        return false;
    }

    // [CVR-COMPAT: audio-management-ns]
    private static MethodInfo ResolveToggleMicrophoneMethod()
    {
        Assembly asm = typeof(PlayerSetup).Assembly;
        Type t = asm.GetType("ABI_RC.Systems.Audio.AudioManagement")
            ?? asm.GetType("ABI_RC.Core.Base.AudioManagement")
            ?? asm.GetType("ABI_RC.Core.AudioManagement")
            ?? asm.GetType("ABI_RC.Core.AudioEffects.AudioManagement");
        if (t == null)
        {
            Type[] types;
            try { types = asm.GetTypes(); }
            catch (ReflectionTypeLoadException ex) { types = ex.Types; }
            catch { types = Array.Empty<Type>(); }

            if (types != null)
            {
                foreach (Type candidate in types)
                {
                    if (candidate != null && candidate.Name == "AudioManagement")
                    {
                        t = candidate;
                        break;
                    }
                }
            }
        }
        return t?.GetMethod("ToggleMicrophone", BindingFlags.Public | BindingFlags.Static, null, Type.EmptyTypes, null);
    }

    public static void ToggleMicrophone() => ToggleMicrophoneMethod?.Invoke(null, null);

    // [CVR-COMPAT: audio-level-settings]
    public static bool UsesAudioLevelSettings(CVRSettings settings)
    {
        if (_cachedUsesAudioLevels.HasValue)
            return _cachedUsesAudioLevels.Value;

        if (settings == null || CvrSettingsDictField == null)
            return false;

        if (CvrSettingsDictField.GetValue(settings) is IDictionary dict && dict.Count > 0)
        {
            bool hasLevels = dict.Contains("AudioMasterLevel");
            _cachedUsesAudioLevels = hasLevels;
            return hasLevels;
        }
        return false;
    }

    // [CVR-COMPAT: audio-level-settings]
    public static int GetMaxAudioVolumePercent(CVRSettings settings)
        => UsesAudioLevelSettings(settings) ? 150 : 100;

    // [CVR-COMPAT: audio-level-settings]
    public static string ResolveAudioSettingKey(CVRSettings settings, string baseKey)
    {
        if (!UsesAudioLevelSettings(settings))
            return baseKey;

        return baseKey switch
        {
            "AudioMaster" => "AudioMasterLevel",
            "AudioPlayerVoice" => "AudioPlayerVoiceLevel",
            "AudioVideoPlayer" => "AudioVideoPlayerLevel",
            "AudioUi" => "AudioUiLevel",
            _ => baseKey
        };
    }

    // [CVR-COMPAT: audio-level-settings]
    public static bool IsSupersededLegacyAudioKey(string key, bool hasAudioLevels)
        => hasAudioLevels && LegacyAudioVolumeKeys.Contains(key);

    // [CVR-COMPAT: world-events-intent]
    // Stable: OnLoad<string> / OnReady<string>
    // Nightly: OnWorldLoad<string, WorldLoader.WorldLoadIntent> / OnWorldReady<string, WorldLoader.WorldLoadIntent>
    private sealed class WorldEventRelay
    {
        private readonly Action<string> _callback;

        public WorldEventRelay(Action<string> callback) => _callback = callback;

        public void HandleSingle(string worldId) => _callback?.Invoke(worldId);

        public void HandleWithIntent<TIntent>(string worldId, TIntent intent)
        {
            string intentName = intent?.ToString();
            if (string.Equals(intentName, "LoginRoom", StringComparison.Ordinal)
                || string.Equals(intentName, "ErrorWorld", StringComparison.Ordinal))
            {
                return;
            }
            _callback?.Invoke(worldId);
        }
    }

    // [CVR-COMPAT: world-events-intent]
    public static bool SubscribeWorldEvent(
        string preferredFieldName,
        string fallbackFieldName,
        Action<string> callback,
        out object eventInstance,
        out Delegate boundDelegate)
    {
        if (TryBindWorldEvent(preferredFieldName, callback, out eventInstance, out boundDelegate))
            return true;
        return TryBindWorldEvent(fallbackFieldName, callback, out eventInstance, out boundDelegate);
    }

    private static bool TryBindWorldEvent(
        string fieldName,
        Action<string> callback,
        out object eventInstance,
        out Delegate boundDelegate)
    {
        eventInstance = typeof(CVRGameEventSystem.World)
            .GetField(fieldName, BindingFlags.Public | BindingFlags.Static)?.GetValue(null);
        boundDelegate = null;
        if (eventInstance == null || callback == null)
            return false;

        MethodInfo addListener = eventInstance.GetType().GetMethod("AddListener", BindingFlags.Public | BindingFlags.Instance);
        ParameterInfo[] parameters = addListener?.GetParameters();
        if (parameters == null || parameters.Length != 1)
            return false;

        Type delegateType = parameters[0].ParameterType;
        Type[] genericArgs = delegateType.GetGenericArguments();
        var relay = new WorldEventRelay(callback);
        MethodInfo handler = null;
        if (genericArgs.Length == 1 && genericArgs[0] == typeof(string))
        {
            handler = typeof(WorldEventRelay).GetMethod(nameof(WorldEventRelay.HandleSingle), BindingFlags.Public | BindingFlags.Instance);
        }
        else if (genericArgs.Length == 2 && genericArgs[0] == typeof(string))
        {
            handler = typeof(WorldEventRelay)
                .GetMethod(nameof(WorldEventRelay.HandleWithIntent), BindingFlags.Public | BindingFlags.Instance)
                ?.MakeGenericMethod(genericArgs[1]);
        }

        if (handler == null)
            return false;

        boundDelegate = Delegate.CreateDelegate(delegateType, relay, handler);
        addListener.Invoke(eventInstance, new object[] { boundDelegate });
        return true;
    }

    // [CVR-COMPAT: world-events-intent]
    public static void UnsubscribeWorldEvent(ref object eventInstance, ref Delegate boundDelegate)
    {
        if (eventInstance != null && boundDelegate != null)
        {
            MethodInfo removeListener = eventInstance.GetType().GetMethod("RemoveListener", BindingFlags.Public | BindingFlags.Instance);
            removeListener?.Invoke(eventInstance, new object[] { boundDelegate });
        }
        eventInstance = null;
        boundDelegate = null;
    }
}
