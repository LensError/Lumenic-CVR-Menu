using System.Linq;
using MelonLoader;
using UnityEngine;

[assembly: MelonInfo(typeof(VideoPlayerRemote.VideoPlayerRemoteMod), "VideoPlayerRemote", "1.0.0", "LensError")]
[assembly: MelonGame(null, "ChilloutVR")]
[assembly: MelonAdditionalDependencies("LumenicMenu")]

namespace VideoPlayerRemote
{
    public class VideoPlayerRemoteMod : MelonMod
    {
        internal static MelonLogger.Instance Log;

        private float _nextUiRefreshTime;
        private bool _usingLumenic;
        private bool _cleanedUp;

        public override void OnInitializeMelon()
        {
            Log = LoggerInstance;
            GameEvents.Init(HarmonyInstance);
        }

        public override void OnLateInitializeMelon()
        {
            Settings.Init();
            LibraryStore.Load();
            VideoPlayerTracker.Init();
            LocalScreenManager.Init();
            HudScreenManager.Init();

            if (MelonBase.RegisteredMelons.Any(m => m.Info.Name == "LumenicMenu"))
            {
                _usingLumenic = LumenicRemoteUI.TryInit(() =>
                {
                    if (!_cleanedUp)
                        _usingLumenic = LumenicRemoteUI.TryInit();
                });
            }
            else
            {
                Log?.Error("LumenicMenu is required but not loaded; VideoPlayerRemote UI will remain inactive.");
            }
        }

        public override void OnUpdate()
        {
            if (Time.unscaledTime < _nextUiRefreshTime)
                return;

            _nextUiRefreshTime = Time.unscaledTime + 0.5f;
            VideoPlayerTracker.Tick();
            LocalScreenManager.Tick();
            HudScreenManager.Tick();
            if (_usingLumenic)
                LumenicRemoteUI.Tick();
        }

        public override void OnLateUpdate()
        {
            LocalScreenManager.LateUpdateTick();
            HudScreenManager.LateUpdateTick();
        }

        public override void OnDeinitializeMelon() => Cleanup();
        public override void OnApplicationQuit() => Cleanup();

        private void Cleanup()
        {
            if (_cleanedUp)
                return;
            _cleanedUp = true;

            if (_usingLumenic)
            {
                LumenicRemoteUI.Shutdown();
                _usingLumenic = false;
            }

            HudScreenManager.Shutdown();
            LocalScreenManager.Shutdown();
            VideoPlayerTracker.Shutdown();
            LibraryStore.Shutdown();
            GameEvents.Shutdown();
        }
    }
}
