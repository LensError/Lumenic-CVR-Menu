using System;
using System.Linq;
using System.Runtime.CompilerServices;
using LumenicMenu.Api;
using MelonLoader;

[assembly: MelonInfo(typeof(SimpleMirror.SimpleMirrorMod), "SimpleMirror", "0.1.0", "LensError")]
[assembly: MelonGame(null, "ChilloutVR")]
[assembly: MelonAdditionalDependencies("LumenicMenu")]

namespace SimpleMirror
{
    public sealed class SimpleMirrorMod : MelonMod
    {
        private SimpleMirrorController _mirror;
        private SimpleMirrorUi _ui;
        private bool _initialized;

        public override void OnInitializeMelon()
        {
            Settings.Init();
        }

        public override void OnLateInitializeMelon()
        {
            if (!MelonBase.RegisteredMelons.Any(m => m.Info.Name == "LumenicMenu") || !LumenicApi.IsAvailable)
            {
                MelonLogger.Error("[SimpleMirror] LumenicMenu is required but not loaded.");
                return;
            }
            InitializeLumenic();
        }

        public override void OnUpdate()
        {
            if (_initialized)
                _mirror?.Tick();
        }

        public override void OnDeinitializeMelon() => Cleanup();

        public override void OnApplicationQuit() => Cleanup();

        [MethodImpl(MethodImplOptions.NoInlining)]
        private void InitializeLumenic()
        {
            _mirror = new SimpleMirrorController();
            _ui = new SimpleMirrorUi(_mirror);
            _ui.Register();
            _initialized = true;
            MelonLogger.Msg("[SimpleMirror] Registered Quick Menu mirror replacement and settings card.");
        }

        [MethodImpl(MethodImplOptions.NoInlining)]
        private void Cleanup()
        {
            if (!_initialized)
                return;
            _initialized = false;

            try { _ui?.Dispose(); }
            catch (Exception ex) { MelonLogger.Warning($"[SimpleMirror] UI cleanup failed: {ex.Message}"); }
            _ui = null;

            try { _mirror?.Dispose(); }
            catch (Exception ex) { MelonLogger.Warning($"[SimpleMirror] Mirror cleanup failed: {ex.Message}"); }
            _mirror = null;

            LumenicApi.UnregisterMod(SimpleMirrorUi.ModId);
        }
    }
}
