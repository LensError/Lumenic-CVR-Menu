using System;
using System.Reflection;
using ABI.CCK.Components;
using ABI_RC.Systems.GameEventSystem;
using HarmonyLib;

namespace VideoPlayerRemote
{
    internal static class GameEvents
    {
        private static HarmonyLib.Harmony _harmony;
        // [CVR-COMPAT: world-events-intent]
        private static object _worldUnloadEvent;
        private static Delegate _worldUnloadDelegate;
        private static object _worldReadyEvent;
        private static Delegate _worldReadyDelegate;

        public static event Action<CVRVideoPlayer> OnVideoPlayerRegistered;
        public static event Action<CVRVideoPlayer> OnVideoPlayerUnregistered;
        public static event Action OnVideoPlayersCleared;
        public static event Action<CVRVideoPlayer> OnVideoFinishedPlaying;
        public static event Action<CVRVideoPlayer, string, bool> OnVideoUrlChanged;
        public static event Action<CVRVideoPlayer> OnVideoUrlCleared;
        public static event Action OnWorldLeave;
        public static event Action OnWorldReady;

        public static void Init(HarmonyLib.Harmony harmony)
        {
            _harmony = harmony;
            try
            {
                // [CVR-COMPAT: world-events-intent]
                SubscribeWorldUnloadCompat();
                SubscribeWorldReadyCompat();

                PatchPostfix(harmony, typeof(CVRWorld), nameof(CVRWorld.RegisterVideoPlayer),
                    typeof(GameEvents), nameof(Postfix_RegisterVideoPlayer));

                PatchPostfix(harmony, typeof(CVRWorld), nameof(CVRWorld.UnregisterVideoPlayer),
                    typeof(GameEvents), nameof(Postfix_UnregisterVideoPlayer));

                PatchPostfix(harmony, typeof(CVRWorld), nameof(CVRWorld.ClearRegisteredVideoPlayers),
                    typeof(GameEvents), nameof(Postfix_ClearRegisteredVideoPlayers));

                PatchPostfix(harmony, typeof(CVRVideoPlayer), "FinishedPlaying",
                    typeof(GameEvents), nameof(Postfix_FinishedPlaying));

                PatchPostfix(harmony, typeof(CVRVideoPlayer), nameof(CVRVideoPlayer.SetVideoUrl),
                    typeof(GameEvents), nameof(Postfix_SetVideoUrl));

                PatchPostfix(harmony, typeof(CVRVideoPlayer), nameof(CVRVideoPlayer.ClearVideoUrl),
                    typeof(GameEvents), nameof(Postfix_ClearVideoUrl));
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Error($"Failed to initialize Harmony patches: {ex}");
            }
        }

        public static void Shutdown()
        {
            try
            {
                // [CVR-COMPAT: world-events-intent]
                UnsubscribeWorldEventCompat(ref _worldUnloadEvent, ref _worldUnloadDelegate);
                UnsubscribeWorldEventCompat(ref _worldReadyEvent, ref _worldReadyDelegate);
            }
            catch { }

            try
            {
                _harmony?.UnpatchSelf();
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Warning($"Failed to unpatch Harmony: {ex.Message}");
            }
            _harmony = null;
            OnVideoPlayerRegistered = null;
            OnVideoPlayerUnregistered = null;
            OnVideoPlayersCleared = null;
            OnVideoFinishedPlaying = null;
            OnVideoUrlChanged = null;
            OnVideoUrlCleared = null;
            OnWorldLeave = null;
            OnWorldReady = null;
        }

        // [CVR-COMPAT: world-events-intent]
        // Stable: OnWorldUnload<string, CVRObjectLoader.WorldLoadIntent> + OnReady<string>
        // Nightly: OnWorldUnload<string, WorldLoader.WorldLoadIntent> + OnWorldReady<string, WorldLoader.WorldLoadIntent>
        private static void SubscribeWorldUnloadCompat()
        {
            TrySubscribeWorldEvent(
                "OnWorldUnload",
                nameof(HandleWorldUnloadSingle),
                nameof(HandleWorldUnloadWithIntent),
                out _worldUnloadEvent,
                out _worldUnloadDelegate);
        }

        private static void SubscribeWorldReadyCompat()
        {
            if (!TrySubscribeWorldEvent(
                    "OnWorldReady",
                    nameof(HandleWorldReadySingle),
                    nameof(HandleWorldReadyWithIntent),
                    out _worldReadyEvent,
                    out _worldReadyDelegate))
            {
                TrySubscribeWorldEvent(
                    "OnReady",
                    nameof(HandleWorldReadySingle),
                    nameof(HandleWorldReadyWithIntent),
                    out _worldReadyEvent,
                    out _worldReadyDelegate);
            }
        }

        private static bool TrySubscribeWorldEvent(
            string fieldName,
            string singleArgHandlerName,
            string twoArgGenericHandlerName,
            out object eventInstance,
            out Delegate boundDelegate)
        {
            eventInstance = typeof(CVRGameEventSystem.World)
                .GetField(fieldName, BindingFlags.Public | BindingFlags.Static)?.GetValue(null);
            boundDelegate = null;
            if (eventInstance == null)
                return false;

            MethodInfo addListener = eventInstance.GetType().GetMethod("AddListener", BindingFlags.Public | BindingFlags.Instance);
            ParameterInfo[] parameters = addListener?.GetParameters();
            if (parameters == null || parameters.Length != 1)
                return false;

            Type delegateType = parameters[0].ParameterType;
            Type[] genericArgs = delegateType.GetGenericArguments();
            MethodInfo handler = null;
            if (genericArgs.Length == 1 && genericArgs[0] == typeof(string))
            {
                handler = typeof(GameEvents).GetMethod(singleArgHandlerName, BindingFlags.NonPublic | BindingFlags.Static);
            }
            else if (genericArgs.Length == 2 && genericArgs[0] == typeof(string))
            {
                handler = typeof(GameEvents)
                    .GetMethod(twoArgGenericHandlerName, BindingFlags.NonPublic | BindingFlags.Static)
                    ?.MakeGenericMethod(genericArgs[1]);
            }

            if (handler == null)
                return false;

            boundDelegate = Delegate.CreateDelegate(delegateType, handler);
            addListener.Invoke(eventInstance, new object[] { boundDelegate });
            return true;
        }

        private static void UnsubscribeWorldEventCompat(ref object eventInstance, ref Delegate boundDelegate)
        {
            if (eventInstance != null && boundDelegate != null)
            {
                MethodInfo removeListener = eventInstance.GetType().GetMethod("RemoveListener", BindingFlags.Public | BindingFlags.Instance);
                removeListener?.Invoke(eventInstance, new object[] { boundDelegate });
            }
            eventInstance = null;
            boundDelegate = null;
        }

        private static void HandleWorldUnloadSingle(string _) => InvokeWorldLeaveSafe();

        private static void HandleWorldUnloadWithIntent<TIntent>(string _, TIntent __) => InvokeWorldLeaveSafe();

        private static void InvokeWorldLeaveSafe()
        {
            try
            {
                OnWorldLeave?.Invoke();
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Error($"Error in HandleWorldUnload: {ex.Message}");
            }
        }

        private static void HandleWorldReadySingle(string _) => InvokeWorldReadySafe();

        private static void HandleWorldReadyWithIntent<TIntent>(string _, TIntent __) => InvokeWorldReadySafe();

        private static void InvokeWorldReadySafe()
        {
            try
            {
                OnWorldReady?.Invoke();
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Error($"Error in HandleWorldReady: {ex.Message}");
            }
        }

        private static void PatchPostfix(
            HarmonyLib.Harmony harmony,
            Type targetType,
            string targetMethodName,
            Type patchType,
            string patchMethodName)
        {
            MethodInfo target = AccessTools.Method(targetType, targetMethodName);
            MethodInfo patch = AccessTools.Method(patchType, patchMethodName);
            if (target == null || patch == null)
            {
                VideoPlayerRemoteMod.Log?.Warning($"Could not find target/patch method for {targetType.Name}.{targetMethodName}");
                return;
            }
            harmony.Patch(target, postfix: new HarmonyMethod(patch));
        }

        private static void Postfix_RegisterVideoPlayer(CVRVideoPlayer videoPlayer)
        {
            try
            {
                if (videoPlayer != null)
                    OnVideoPlayerRegistered?.Invoke(videoPlayer);
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Error($"Error in Postfix_RegisterVideoPlayer: {ex.Message}");
            }
        }

        private static void Postfix_UnregisterVideoPlayer(CVRVideoPlayer videoPlayer)
        {
            try
            {
                if (videoPlayer != null)
                    OnVideoPlayerUnregistered?.Invoke(videoPlayer);
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Error($"Error in Postfix_UnregisterVideoPlayer: {ex.Message}");
            }
        }

        private static void Postfix_ClearRegisteredVideoPlayers()
        {
            try
            {
                OnVideoPlayersCleared?.Invoke();
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Error($"Error in Postfix_ClearRegisteredVideoPlayers: {ex.Message}");
            }
        }

        private static void Postfix_FinishedPlaying(CVRVideoPlayer __instance)
        {
            try
            {
                if (__instance != null)
                    OnVideoFinishedPlaying?.Invoke(__instance);
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Error($"Error in Postfix_FinishedPlaying: {ex.Message}");
            }
        }

        private static void Postfix_SetVideoUrl(CVRVideoPlayer __instance, string url, bool fromNetwork)
        {
            try
            {
                if (__instance != null && !string.IsNullOrEmpty(url))
                    OnVideoUrlChanged?.Invoke(__instance, url, fromNetwork);
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Error($"Error in Postfix_SetVideoUrl: {ex.Message}");
            }
        }

        private static void Postfix_ClearVideoUrl(CVRVideoPlayer __instance)
        {
            try
            {
                if (__instance != null)
                    OnVideoUrlCleared?.Invoke(__instance);
            }
            catch (Exception ex)
            {
                VideoPlayerRemoteMod.Log?.Error($"Error in Postfix_ClearVideoUrl: {ex.Message}");
            }
        }
    }
}
