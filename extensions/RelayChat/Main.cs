using System;
using System.Collections;
using System.Linq;
using ABI_RC.Core.Networking;
using ABI_RC.Core.Networking.IO.Social;
using ABI_RC.Core.Savior;
using LumenicMenu.Api;
using MelonLoader;

[assembly: MelonInfo(typeof(RelayChat.Main), "RelayChat", "0.1.0", "LensError")]
[assembly: MelonGame(null, "ChilloutVR")]
[assembly: MelonAdditionalDependencies("LumenicMenu")]

namespace RelayChat
{
    public sealed class Main : MelonMod
    {
        private ChatService _service;
        private LumenicChatUi _ui;
        private NotificationAudio _audio;
        private bool _initialized;
        private bool _waitingForReady;
        private bool _cleanedUp;

        public override void OnLateInitializeMelon()
        {
            if (!MelonBase.RegisteredMelons.Any(m => m.Info.Name == "LumenicMenu"))
            {
                MelonLogger.Error("[RelayChat] LumenicMenu is required but not loaded. RelayChat will not initialize.");
                return;
            }

            if (LumenicApi.IsAvailable)
            {
                InitializeLumenic();
            }
            else if (!_waitingForReady)
            {
                _waitingForReady = true;
                LumenicApi.OnReady += OnLumenicReady;
            }
        }

        private void OnLumenicReady()
        {
            if (_waitingForReady)
            {
                _waitingForReady = false;
                LumenicApi.OnReady -= OnLumenicReady;
            }
            InitializeLumenic();
        }

        private void InitializeLumenic()
        {
            if (_initialized || _cleanedUp)
                return;
            _initialized = true;

            Settings.Init();

            _audio = new NotificationAudio();
            _service = new ChatService();
            _ui = new LumenicChatUi(_service, _audio);
            _ui.Register();

            LumenicApi.OnQuickMenuToggled += OnQuickMenuToggled;
            LumenicApi.OnMainMenuToggled += OnMainMenuToggled;
            Friends.OnFriendListUpdated += OnFriendListUpdated;
            AuthManager.Authenticated += OnAuthenticated;

            MelonCoroutines.Start(WaitForIdentityAndStart());
            MelonLogger.Msg("[RelayChat] Initialized with LumenicMenu QM & Main Menu UI.");
        }

        public override void OnUpdate()
        {
            _audio?.Tick();
        }

        public override void OnDeinitializeMelon()
        {
            Cleanup();
        }

        public override void OnApplicationQuit()
        {
            Cleanup();
        }

        private IEnumerator WaitForIdentityAndStart()
        {
            while (MetaPort.Instance == null || string.IsNullOrEmpty(MetaPort.Instance.ownerId))
                yield return null;

            if (_cleanedUp || _service == null)
                yield break;

            _service.RefreshCvrIdentity();
            _service.StartIfConfigured();
        }

        private void OnFriendListUpdated()
        {
            _service?.RefreshCvrIdentity();
        }

        private void OnAuthenticated(AuthManager.AuthenticationResult result)
        {
            if (result != null && result.ResultType == AuthManager.AuthResultType.LoggedInOk)
            {
                _service?.RefreshCvrIdentity();
            }
        }

        private void OnQuickMenuToggled(bool open)
        {
            if (!open)
                _service?.SetChatViewVisible(isMainMenu: false, visible: false);
        }

        private void OnMainMenuToggled(bool open)
        {
            if (!open)
                _service?.SetChatViewVisible(isMainMenu: true, visible: false);
        }

        private void Cleanup()
        {
            if (_cleanedUp)
                return;
            _cleanedUp = true;

            if (_waitingForReady)
            {
                _waitingForReady = false;
                LumenicApi.OnReady -= OnLumenicReady;
            }

            LumenicApi.OnQuickMenuToggled -= OnQuickMenuToggled;
            LumenicApi.OnMainMenuToggled -= OnMainMenuToggled;
            Friends.OnFriendListUpdated -= OnFriendListUpdated;
            AuthManager.Authenticated -= OnAuthenticated;

            try { _ui?.Dispose(); } catch (Exception ex) { MelonLogger.Error(ex); }
            _ui = null;

            try { _service?.Dispose(); } catch (Exception ex) { MelonLogger.Error(ex); }
            _service = null;

            try { _audio?.Dispose(); } catch (Exception ex) { MelonLogger.Error(ex); }
            _audio = null;
        }
    }
}
