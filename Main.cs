using System;
using System.Threading;
using ABI_RC.Core;
using ABI_RC.Core.InteractionSystem;
using ABI_RC.Core.Player;
using ABI_RC.Core.Savior;
using ABI_RC.Core.UI;
using ABI_RC.Core.UI.UIRework;
using ABI_RC.Core.UI.UIRework.Managers;
using ABI_RC.Systems.InputManagement;
using LumenicMenu.Bridge;
using LumenicMenu.Native;
using MelonLoader;
using UnityEngine;

[assembly: MelonInfo(typeof(LumenicMenu.LumenicMenuMod), "LumenicMenu", LumenicMenu.LumenicMenuMod.ModVersion, "LensError")]
[assembly: MelonGame(null, "ChilloutVR")]

namespace LumenicMenu;

public sealed class LumenicMenuMod : MelonMod
{
    public const string ModVersion = "0.5.0";
    private const string InputLockReason = "LumenicMenu";

    public static LumenicMenuMod Instance { get; private set; }

    private NativeBridge _bridge;
    private MenuSurfaceHost _mainSurface;
    private MenuSurfaceHost _quickSurface;
    private ImageLoaderService _images;
    private HostStateBuilder _stateBuilder;
    private PreviewRigCoordinator _previewRig;
    private LiveEventWiring _liveEvents;

    internal UiLibBridge UiLib { get; private set; }
    internal UiExpansionKitBridge Uix { get; private set; }
    internal MowodsBridge Mowods { get; private set; }
    internal string PreferredModSettingsSource { get; set; } = "mowods";
    internal RecentHistoryService RecentHistory { get; private set; }
    internal PinnedContentService PinnedContent { get; private set; }
    internal ContentBrowserService Content { get; private set; }
    internal SocialService Social { get; private set; }
    internal ModUpdateService Updates { get; private set; }
    internal SystemAlertService SystemAlerts { get; private set; }
    internal LegalDocsService LegalDocs { get; private set; }
    internal MediaBridgeService MediaMetadata { get; private set; }
    internal LumenicHudManager Hud { get; private set; }

    private bool _keyboardLocked;
    private bool _prevMainEnabled;
    private bool _prevQuickEnabled;
    private bool _prevMainShown;
    private bool _prevQuickShown;
    private bool _prevKeyboardShown;
    private bool _prevHadActiveToast;
    private bool _bridgeInitAttempted;
    private bool _notifiedApiReady;
    private float _lastTelemetryPollTime = -10f;
    private float _lastDynamicUiPollTime = -10f;
    private float _lastSocialLivePollTime = -10f;
    private bool _mediaWanted;
    private int _lastTelFps = int.MinValue;
    private int _lastTelGamePing = int.MinValue;
    private int _lastTelVoicePing = int.MinValue;
    private string _lastTelClock = string.Empty;
    private string _lastTelDate = string.Empty;
    private float _smoothedFps = 90f;
    private int _dirtyDomains = (int)StateDomain.All;
    private int _retryDomains;
    private float _retryDomainsAt;
    private bool _loggedTelemetryError;
    private char _pendingHighSurrogate;
    private float _backspaceHoldSecs;
    private float _backspaceRepeatAccum;
    private float _deleteHoldSecs;
    private float _deleteRepeatAccum;

    internal uint NavSeq { get; private set; }
    internal uint MmOpenSeq { get; private set; }
    internal string NavTab { get; private set; } = string.Empty;
    internal bool SuppressVanillaNavHook { get; set; }
    internal bool IsBridgeHealthy => _bridge != null && _bridge.IsHealthy;
    internal bool IsBridgeHealthyOrPending => !_bridgeInitAttempted || (_bridge != null && _bridge.IsHealthy);

    public override void OnInitializeMelon()
    {
        Instance = this;
        Settings.Initialize();
        Settings.OnSettingsChanged += OnSettingsChanged;

        _bridge = new NativeBridge();
        _images = new ImageLoaderService(_bridge);
        _stateBuilder = new HostStateBuilder();
        MediaMetadata = new MediaBridgeService(() => MarkStateDirty(StateDomain.Media));
        _previewRig = new PreviewRigCoordinator();
        _liveEvents = new LiveEventWiring(this);
        UiLib = new UiLibBridge();
        Uix = new UiExpansionKitBridge(() => MarkStateDirty(StateDomain.Uix));
        Mowods = new MowodsBridge();
        RecentHistory = new RecentHistoryService(() => MarkStateDirty(StateDomain.Content | StateDomain.Social));
        PinnedContent = new PinnedContentService(() => MarkStateDirty(StateDomain.Content));
        Content = new ContentBrowserService(() => MarkStateDirty(StateDomain.Content), RecentHistory, PinnedContent);
        Social = new SocialService(() => MarkStateDirty(StateDomain.Social | StateDomain.Core), RecentHistory);
        Updates = new ModUpdateService(ModVersion, () => MarkStateDirty(StateDomain.Core));
        SystemAlerts = new SystemAlertService(() => MarkStateDirty(StateDomain.Core));
        LegalDocs = new LegalDocsService(() => MarkStateDirty(StateDomain.Settings));
        Hud = new LumenicHudManager();
        _mainSurface = new MenuSurfaceHost(NativeBridge.SurfaceMain, "MainMenu", referenceLogicalHeight: 720f, boostedLogicalHeight: 800f);
        _quickSurface = new MenuSurfaceHost(NativeBridge.SurfaceQuick, "QuickMenu", referenceLogicalHeight: 860f, boostedLogicalHeight: 960f);

        _prevMainEnabled = Settings.EnableMainMenu;
        _prevQuickEnabled = Settings.EnableQuickMenu;

        QuickMenuUI.PrepareSharedIcon();
        GameEvents.ApplyPatches(HarmonyInstance);
        if (!GameEvents.CriticalPatchesApplied)
            Settings.SetSessionFallback();
        GameEvents.SubscribeGameEvents();
        _liveEvents.Subscribe();

        MelonLogger.Msg("[LumenicMenu] Initialized.");
    }

    public override void OnLateInitializeMelon()
    {
        QuickMenuUI.Build();
        QuickMenuUI.SyncToggles();
        if (!_notifiedApiReady)
        {
            _notifiedApiReady = true;
            Api.LumenicApi.NotifyReady();
        }
    }

    public override void OnLateUpdate()
    {
        if (_bridge == null)
            return;

        float dt = Time.unscaledDeltaTime;
        if (dt > 0.0001f && dt < 0.5f)
        {
            float instantFps = 1f / dt;
            _smoothedFps = Mathf.Lerp(_smoothedFps, instantFps, 0.08f);
        }

        Hud?.Tick();

        Uix?.FlushPendingSaves(Time.unscaledTime);
        Settings.FlushPendingSave(Time.unscaledTime);

        bool anyEnabled = Settings.EnableMainMenu || Settings.EnableQuickMenu;
        if (!anyEnabled)
        {
            SetKeyboardInputLock(false);
            Api.LumenicApi.Host.DrainBridgeIndependentQueues();
            return;
        }

        ViewManager vm = ViewManager.Instance;
        CVR_MenuManager qm = CVR_MenuManager.Instance;

        // Lazily load native DLL only once at least one enabled CVR menu has finished booting.
        if (!_bridge.IsHealthy)
        {
            bool mmReady = Settings.EnableMainMenu && vm != null && vm.IsReady && vm.cohtmlView != null && vm.cohtmlView.FinishedLoading;
            bool qmReady = Settings.EnableQuickMenu && qm != null && qm.IsReady && qm.cohtmlView != null && qm.cohtmlView.FinishedLoading;
            if (!mmReady && !qmReady)
            {
                Api.LumenicApi.Host.DrainBridgeIndependentQueues();
                return;
            }

            TryInitializeNativeHost();
            if (!_bridge.IsHealthy)
            {
                FallbackToVanilla("Native host failed to initialize.");
                return;
            }
        }

        bool mainActive = vm != null && IsLumenicActiveFor(vm.cohtmlView, vm, NativeBridge.SurfaceMain);
        bool quickActive = qm != null && IsLumenicActiveFor(qm.cohtmlView, qm, NativeBridge.SurfaceQuick);
        bool anyVisible = (mainActive && vm.IsViewShown) || (quickActive && qm.IsViewShown);

        // Drain up to 4 decoded local/remote images into Rust textures per frame.
        if (_images != null && _images.DrainUploads(_bridge, out bool uploadedMain, out bool uploadedQuick, maxPerFrame: 4))
        {
            if (uploadedMain) _mainSurface?.RequestForceRedraw();
            if (uploadedQuick) _quickSurface?.RequestForceRedraw();
        }

        bool mainShownNow = mainActive && vm.IsViewShown;
        bool quickShownNow = quickActive && qm.IsViewShown;
        if (mainShownNow != _prevMainShown)
        {
            _prevMainShown = mainShownNow;
            if (mainShownNow)
            {
                Api.LumenicApi.Host.MarkDirty();
                VrMenuLayoutHelper.ApplyAll(forceReposition: false);
            }
            Api.LumenicApi.NotifyMainMenuToggled(mainShownNow);
        }
        if (quickShownNow != _prevQuickShown)
        {
            _prevQuickShown = quickShownNow;
            if (quickShownNow)
            {
                Api.LumenicApi.Host.MarkDirty();
                VrMenuLayoutHelper.ApplyAll(forceReposition: false);
            }
            Api.LumenicApi.NotifyQuickMenuToggled(quickShownNow);
        }

        bool kbShownNow = KeyboardManager.Instance != null && KeyboardManager.Instance.IsViewShown;
        if (kbShownNow != _prevKeyboardShown)
        {
            _prevKeyboardShown = kbShownNow;
            if (kbShownNow)
                VrMenuLayoutHelper.ApplyKeyboard(forceReposition: true);
        }

        if (Api.LumenicApi.Host.Tick(_bridge, _images, mainShownNow, quickShownNow))
        {
            if (mainShownNow) _mainSurface?.RequestForceRedraw();
            if (quickShownNow) _quickSurface?.RequestForceRedraw();
        }

        // Push zero-JSON lightweight telemetry at 1 Hz (never dirties Main Menu except on minute tick or Info modal).
        if (anyVisible && (Time.unscaledTime - _lastTelemetryPollTime) >= 1.0f)
        {
            PushTelemetryIfNeeded();
        }

        // Poll dynamic BTKUILib mod pages / active toast at 4 Hz so third-party mutations stay live
        // without rebuilding or dirtying Main Menu domains. Also push one final update when a toast expires.
        bool hasActiveToast = UiLib != null && UiLib.HasActiveToast;
        if (!hasActiveToast && _prevHadActiveToast)
        {
            _prevHadActiveToast = false;
            MarkStateDirty(StateDomain.UiLib);
            if (quickShownNow) _quickSurface?.RequestForceRedraw();
        }
        else if (hasActiveToast)
        {
            _prevHadActiveToast = true;
        }

        if (quickShownNow
            && ((UiLib != null && UiLib.IsViewingUiLibPage) || hasActiveToast)
            && (Time.unscaledTime - _lastDynamicUiPollTime) >= 0.25f)
        {
            _lastDynamicUiPollTime = Time.unscaledTime;
            MarkStateDirty(StateDomain.UiLib);
        }

        if (mainShownNow && (Time.unscaledTime - _lastSocialLivePollTime) >= 2.0f)
        {
            _lastSocialLivePollTime = Time.unscaledTime;
            if (Social != null && Social.HasLiveFriendsChanged())
            {
                MarkStateDirty(StateDomain.Social);
            }
        }

        bool mediaWanted = mainShownNow && Settings.EnableMediaMetadata;
        if (mediaWanted != _mediaWanted)
        {
            _mediaWanted = mediaWanted;
            MediaMetadata?.SetVisible(mediaWanted);
            MarkStateDirty(StateDomain.Media);
        }

        bool anyActions = false;
        _previewRig.SyncRemoteAndPano(this, _mainSurface, _quickSurface);
        RenderTexture mainPreviewTex = _previewRig.GetOverlayTexture(this, _mainSurface, _quickSurface, NativeBridge.SurfaceMain);
        RenderTexture quickPreviewTex = _previewRig.GetOverlayTexture(this, _mainSurface, _quickSurface, NativeBridge.SurfaceQuick);

        if (anyVisible)
        {
            EnsureUiRayActive(onOpen: false);
            TickHeldEditKeyRepeats(mainShownNow, quickShownNow, dt);
            PushStateIfNeeded();
        }
        else
        {
            ResetHeldEditKeyRepeats();
        }

        // Main Menu surface
        if (mainActive)
        {
            if (vm.IsViewShown)
            {
                if (!vm.cohtmlView.AllowInput)
                {
                    if (!_mainSurface.WasGrabAborted)
                    {
                        _mainSurface.ResetTransientInteraction(_bridge);
                        _mainSurface.WasGrabAborted = true;
                    }
                }
                else
                {
                    _mainSurface.WasGrabAborted = false;
                }

                _mainSurface.StepAndBlit(_bridge, vm.cohtmlView, dt, out bool mmActions, out bool mmFatal, mainPreviewTex);
                if (mmFatal)
                {
                    FallbackToVanilla($"MainMenu native error: {_bridge.GetLastError()}");
                    return;
                }
                if (mmActions) anyActions = true;
            }
        }
        else if (_mainSurface.IsTextFocused || _mainSurface.WasHovered)
        {
            _mainSurface.ResetTransientInteraction(_bridge);
        }

        // Quick Menu surface
        QuickMenuPlacement.Poll(this);
        if (quickActive)
        {
            if (qm.IsViewShown)
            {
                bool grabAborted = !qm.cohtmlView.AllowInput || qm.IsQuickMenuInGrabMode;
                if (grabAborted)
                {
                    if (!_quickSurface.WasGrabAborted)
                    {
                        _quickSurface.ResetTransientInteraction(_bridge);
                        _quickSurface.WasGrabAborted = true;
                    }
                }
                else
                {
                    _quickSurface.WasGrabAborted = false;
                }

                _quickSurface.StepAndBlit(_bridge, qm.cohtmlView, dt, out bool qmActions, out bool qmFatal, quickPreviewTex);
                if (qmFatal)
                {
                    FallbackToVanilla($"QuickMenu native error: {_bridge.GetLastError()}");
                    return;
                }
                if (qmActions) anyActions = true;
            }
        }
        else if (_quickSurface.IsTextFocused || _quickSurface.WasHovered)
        {
            _quickSurface.ResetTransientInteraction(_bridge);
        }

        bool anyTextFocused =
            (mainActive && vm.IsViewShown && _mainSurface.IsTextFocused)
            || (quickActive && qm.IsViewShown && _quickSurface.IsTextFocused);
        SetKeyboardInputLock(anyTextFocused);

        if (anyActions)
        {
            string actionsJson = _bridge.PollActionsJson();
            GameActionDispatcher.DispatchActionsJson(actionsJson, this);
        }

        Content?.FlushMainThreadActions();
    }

    public override void OnApplicationQuit()
    {
        CleanupAll();
    }

    public override void OnDeinitializeMelon()
    {
        CleanupAll();
    }

    internal void MarkStateDirty()
    {
        MarkStateDirty(StateDomain.All);
    }

    internal void MarkStateDirty(StateDomain domains)
    {
        int mask = (int)domains;
        int initial, computed;
        do
        {
            initial = Volatile.Read(ref _dirtyDomains);
            computed = initial | mask;
            if (computed == initial)
                return;
        }
        while (Interlocked.CompareExchange(ref _dirtyDomains, computed, initial) != initial);
    }

    internal void CommitVirtualKeyboard(uint surfaceId, string fieldId, string text)
    {
        if (_bridge == null || !_bridge.IsHealthy)
            return;

        _bridge.CommitVirtualKeyboard(surfaceId, fieldId, text);
        GetSurface(surfaceId)?.RequestForceRedraw();
    }

    /// <summary>
    /// Mandatory ownership guard preventing Cohtml startup and F5 reload deadlocks.
    /// </summary>
    internal bool IsLumenicActiveFor(CohtmlControlledView view, out uint surfaceId)
    {
        surfaceId = 0;
        if (view == null)
            return false;

        ViewManager vm = ViewManager.Instance;
        if (vm != null && ReferenceEquals(vm.cohtmlView, view))
        {
            surfaceId = NativeBridge.SurfaceMain;
            return IsLumenicActiveFor(view, vm, NativeBridge.SurfaceMain);
        }

        CVR_MenuManager qm = CVR_MenuManager.Instance;
        if (qm != null && ReferenceEquals(qm.cohtmlView, view))
        {
            surfaceId = NativeBridge.SurfaceQuick;
            return IsLumenicActiveFor(view, qm, NativeBridge.SurfaceQuick);
        }

        return false;
    }

    internal bool IsLumenicActiveFor(CohtmlControlledView view, CVRUIManagerBase manager, uint surfaceId)
    {
        bool enabled = surfaceId == NativeBridge.SurfaceMain
            ? Settings.EnableMainMenu
            : Settings.EnableQuickMenu;

        return enabled
            && GameEvents.CriticalPatchesApplied
            && _bridge != null
            && _bridge.IsHealthy
            && view != null
            && manager != null
            && view.FinishedLoading
            && manager.IsReady
            && view.ViewTextureMips != null;
    }

    internal void HandlePointerInput(uint surfaceId, float x, float y, bool isDown, bool isUp, float scrollValue)
    {
        MenuSurfaceHost surf = GetSurface(surfaceId);
        if (surf == null || _bridge == null || !_bridge.IsHealthy)
            return;

        surf.HitThisFrame = true;
        y = surf.ToSurfaceY(y);
        _bridge.PointerMove(surfaceId, x, y);
        if (isDown)
        {
            surf.HasDiscreteInput = true;
            _bridge.PointerDown(surfaceId, 0);
        }
        if (isUp)
        {
            surf.HasDiscreteInput = true;
            _bridge.PointerUp(surfaceId, 0);
        }
        if (scrollValue != 0f)
        {
            bool isVr = MetaPort.Instance != null && MetaPort.Instance.isUsingVr;
            float mult = isVr ? Settings.VrScrollMultiplier : Settings.DesktopScrollMultiplier;
            _bridge.PointerScroll(surfaceId, 0f, scrollValue * mult);
        }
    }

    internal void HandlePointerRelease(uint surfaceId, float x, float y)
    {
        MenuSurfaceHost surf = GetSurface(surfaceId);
        if (surf == null || _bridge == null || !_bridge.IsHealthy)
            return;

        // Leave BEFORE PointerUp so pointer_pos is cleared (preventing phantom button clicks when
        // dragged off the quad) while active slider drags still release/commit cleanly.
        _bridge.PointerLeave(surfaceId);
        _bridge.PointerUp(surfaceId, 0);
        surf.HitThisFrame = false;
        surf.HasDiscreteInput = true;
    }

    internal void HandleFingerPoke(uint surfaceId, float x, float y)
    {
        MenuSurfaceHost surf = GetSurface(surfaceId);
        if (surf == null || _bridge == null || !_bridge.IsHealthy)
            return;

        surf.HitThisFrame = true;
        surf.HasDiscreteInput = true;
        _bridge.PointerMove(surfaceId, x, surf.ToSurfaceY(y));
        _bridge.PointerDown(surfaceId, 0);
        _bridge.PointerUp(surfaceId, 0);
    }

    internal void ClearSurfaceFocus(uint surfaceId)
    {
        if (_bridge != null && _bridge.IsHealthy)
        {
            _bridge.ClearFocus(surfaceId);
        }
    }

    internal void HandleKeyDown(uint surfaceId, int vkCode, uint modFlags)
    {
        if (KeyboardManager.Instance != null && KeyboardManager.Instance.IsViewShown)
            return;

        MenuSurfaceHost surf = GetSurface(surfaceId);
        if (surf == null || _bridge == null || !_bridge.IsHealthy)
            return;

        if (VkKeyMapper.TryMapKeyDown(vkCode, modFlags, surf.IsTextFocused, out uint lumenicKey))
        {
            surf.HasDiscreteInput = true;
            _bridge.KeyDown(surfaceId, lumenicKey, modFlags);
            // Reset hold-repeat timers on fresh OS keydown so single taps never double-fire.
            if (vkCode == 0x08) { _backspaceHoldSecs = 0f; _backspaceRepeatAccum = 0f; }
            else if (vkCode == 0x2E) { _deleteHoldSecs = 0f; _deleteRepeatAccum = 0f; }
        }
    }

    private void ResetHeldEditKeyRepeats()
    {
        _backspaceHoldSecs = 0f;
        _backspaceRepeatAccum = 0f;
        _deleteHoldSecs = 0f;
        _deleteRepeatAccum = 0f;
    }

    private void TickHeldEditKeyRepeats(bool mainShown, bool quickShown, float dt)
    {
        if (KeyboardManager.Instance != null && KeyboardManager.Instance.IsViewShown)
        {
            ResetHeldEditKeyRepeats();
            return;
        }

        MenuSurfaceHost focusedSurf = null;
        uint focusedId = 0;
        if (quickShown && _quickSurface != null && _quickSurface.IsTextFocused)
        {
            focusedSurf = _quickSurface;
            focusedId = NativeBridge.SurfaceQuick;
        }
        else if (mainShown && _mainSurface != null && _mainSurface.IsTextFocused)
        {
            focusedSurf = _mainSurface;
            focusedId = NativeBridge.SurfaceMain;
        }

        if (focusedSurf == null || _bridge == null || !_bridge.IsHealthy)
        {
            ResetHeldEditKeyRepeats();
            return;
        }

        uint mods = 0u;
        if (Input.GetKey(KeyCode.LeftShift) || Input.GetKey(KeyCode.RightShift)) mods |= VkKeyMapper.ModShift;
        if (Input.GetKey(KeyCode.LeftControl) || Input.GetKey(KeyCode.RightControl)) mods |= VkKeyMapper.ModCtrl;
        if (Input.GetKey(KeyCode.LeftAlt) || Input.GetKey(KeyCode.RightAlt)) mods |= VkKeyMapper.ModAlt;

        TickSingleEditKeyRepeat(KeyCode.Backspace, 5u, mods, focusedSurf, focusedId, dt, ref _backspaceHoldSecs, ref _backspaceRepeatAccum);
        TickSingleEditKeyRepeat(KeyCode.Delete, 6u, mods, focusedSurf, focusedId, dt, ref _deleteHoldSecs, ref _deleteRepeatAccum);
    }

    private void TickSingleEditKeyRepeat(
        KeyCode key,
        uint lumenicKey,
        uint mods,
        MenuSurfaceHost surf,
        uint surfaceId,
        float dt,
        ref float holdSecs,
        ref float accum)
    {
        const float initialDelay = 0.28f;
        if (!Input.GetKey(key))
        {
            holdSecs = 0f;
            accum = 0f;
            return;
        }

        holdSecs += dt;
        if (holdSecs < initialDelay)
            return;

        float interval = holdSecs >= 1.0f ? 0.018f : 0.032f;
        accum += dt;
        int fired = 0;
        while (accum >= interval && fired < 4)
        {
            accum -= interval;
            surf.HasDiscreteInput = true;
            _bridge.KeyDown(surfaceId, lumenicKey, mods);
            fired++;
        }
    }

    internal void HandleCharInput(uint surfaceId, char character)
    {
        if (KeyboardManager.Instance != null && KeyboardManager.Instance.IsViewShown)
            return;

        MenuSurfaceHost surf = GetSurface(surfaceId);
        if (surf == null || _bridge == null || !_bridge.IsHealthy)
            return;

        if (char.IsHighSurrogate(character))
        {
            _pendingHighSurrogate = character;
            return;
        }

        string text;
        if (char.IsLowSurrogate(character))
        {
            if (_pendingHighSurrogate == '\0')
                return;
            text = new string(new[] { _pendingHighSurrogate, character });
        }
        else
        {
            text = character.ToString();
        }
        _pendingHighSurrogate = '\0';

        surf.HasDiscreteInput = true;
        _bridge.TextInput(surfaceId, text);
    }

    internal void OnMenuOpened(uint surfaceId)
    {
        if (surfaceId == NativeBridge.SurfaceMain)
        {
            MmOpenSeq++;
            SettingsBridge.InvalidateCache();
            MarkStateDirty(StateDomain.All);
        }
        else
        {
            MarkStateDirty(StateDomain.Core | StateDomain.UiLib);
        }
        EnsureUiRayActive(onOpen: true);
        MenuSurfaceHost opened = GetSurface(surfaceId);
        opened?.RequestForceRedraw();
        if (Settings.MenuOpenDust && opened != null)
        {
            opened.StartOpenFx(_bridge);
            SkipGameOpenTransition(surfaceId);
        }
        AvatarSettingsBridge.RefreshPreviewRendering();
    }

    // The game plays a dissolve through the view Animator's "Open" bool, which is already set when OnOpen
    // fires. Fast-forwarding the Animator lands it on the finished state so only the dust is seen.
    private static void SkipGameOpenTransition(uint surfaceId)
    {
        try
        {
            Component manager = surfaceId == NativeBridge.SurfaceMain
                ? (Component)ViewManager.Instance
                : CVR_MenuManager.Instance;
            Animator animator = manager != null ? manager.GetComponent<Animator>() : null;
            if (animator != null && animator.isActiveAndEnabled)
                animator.Update(10f);
        }
        catch (Exception ex)
        {
            MelonLogger.Warning($"[LumenicMenu] Could not skip the game open transition: {ex.Message}");
        }
    }

    private static void EnsureUiRayActive(bool onOpen)
    {
        PlayerSetup ps = PlayerSetup.Instance;
        if (ps == null)
            return;

        bool isVr = MetaPort.Instance != null && MetaPort.Instance.isUsingVr;
        if (!isVr)
        {
            if (ps.desktopRay != null && !ps.desktopRay.uiActive)
            {
                ps.desktopRay.uiActive = true;
            }
            return;
        }

        if (!onOpen)
            return;

        bool leftActive = ps.vrRayLeft != null && ps.vrRayLeft.uiActive;
        bool rightActive = ps.vrRayRight != null && ps.vrRayRight.uiActive;
        if (leftActive || rightActive)
            return;

        CVRHand preferred = CVR_MenuManager.Instance != null
            ? CVR_MenuManager.Instance.lastInteractedHand
            : CVRHand.Right;
        ControllerRay target = preferred == CVRHand.Left
            ? (ps.vrRayLeft ?? ps.vrRayRight)
            : (ps.vrRayRight ?? ps.vrRayLeft);
        if (target != null)
        {
            target.uiActive = true;
        }
    }

    internal void OnMenuClosedOrReloaded(uint surfaceId)
    {
        GetSurface(surfaceId)?.ResetTransientInteraction(_bridge);
        AvatarSettingsBridge.RefreshPreviewRendering();
        _previewRig?.SyncRemoteAndPano(this, _mainSurface, _quickSurface);
        SetKeyboardInputLock(false);
    }

    internal bool ShouldRenderAvatarPreview()
    {
        return _previewRig != null && _previewRig.ShouldRenderLocalAvatarPreview(this, _mainSurface, _quickSurface);
    }

    internal void RotateActiveAvatarPreview(float delta, bool isDragging)
    {
        _previewRig?.RotateActive(this, _mainSurface, _quickSurface, delta, isDragging);
    }

    internal void SyncAvatarPreview(uint surfaceId, bool active, string target, float normX, float normY, float normW, float normH)
    {
        _previewRig?.SyncSurfacePreview(this, _mainSurface, _quickSurface, surfaceId, active, target, normX, normY, normW, normH);
    }

    internal void OnVrModeSwitched(bool isVr)
    {
        if (isVr)
            VrMenuLayoutHelper.ApplyAll(forceReposition: false);
        _mainSurface?.RequestForceRedraw();
        _quickSurface?.RequestForceRedraw();
        MarkStateDirty(StateDomain.Core);
    }

    internal void NavigateMainMenuTab(string tab)
    {
        if (string.IsNullOrWhiteSpace(tab))
            return;

        NavTab = tab;
        NavSeq++;
        _mainSurface?.RequestForceRedraw();
        MarkStateDirty(StateDomain.Core);
    }

    internal void ApplyUiLanguage(string code)
    {
        string normalized = string.IsNullOrWhiteSpace(code) ? "en" : code.Trim();
        Settings.SetUiLanguage(normalized);
        _bridge?.EnsureLanguageFontsLoaded(normalized);
        LocaleLoader.ApplyActiveLocaleOverride(_bridge, normalized);
        Api.LumenicApi.NotifyLanguageChanged(normalized);
        _mainSurface?.RequestForceRedraw();
        _quickSurface?.RequestForceRedraw();
        MarkStateDirty(StateDomain.Core);
    }

    internal void EnsureLocalePickerFonts()
    {
        if (_bridge != null && _bridge.EnsureLanguagePickerFontsLoaded())
        {
            _mainSurface?.RequestForceRedraw();
            _quickSurface?.RequestForceRedraw();
        }
    }

    private void OnSettingsChanged()
    {
        QuickMenuUI.SyncToggles();
        MarkStateDirty(StateDomain.Media);

        bool mainNow = Settings.EnableMainMenu;
        bool quickNow = Settings.EnableQuickMenu;

        if (_prevMainEnabled && !mainNow)
        {
            _mainSurface?.ResetTransientInteraction(_bridge);
            MenuSurfaceHost.RestoreVanillaFrame(ViewManager.Instance?.cohtmlView);
        }
        else if (!_prevMainEnabled && mainNow)
        {
            _mainSurface?.RequestForceRedraw();
        }

        if (_prevQuickEnabled && !quickNow)
        {
            _quickSurface?.ResetTransientInteraction(_bridge);
            AvatarStageManager.RestoreMiniMeScale();
            MenuSurfaceHost.RestoreVanillaFrame(CVR_MenuManager.Instance?.cohtmlView);
        }
        else if (!_prevQuickEnabled && quickNow)
        {
            _quickSurface?.RequestForceRedraw();
        }

        if (!mainNow && !quickNow)
        {
            SetKeyboardInputLock(false);
        }

        _prevMainEnabled = mainNow;
        _prevQuickEnabled = quickNow;
        AvatarSettingsBridge.RefreshPreviewRendering();
        _previewRig?.SyncRemoteAndPano(this, _mainSurface, _quickSurface);
        MarkStateDirty(StateDomain.Core | StateDomain.Settings);
    }

    private void TryInitializeNativeHost()
    {
        _bridgeInitAttempted = true;
        GetCurrentSurfaceDimensions(out uint mmW, out uint mmH, out uint qmW, out uint qmH);
        if (_bridge.Load(mmW, mmH, qmW, qmH, Settings.UiScale))
        {
            LocaleLoader.ApplyActiveLocaleOverride(_bridge, Settings.UiLanguage);
            _stateBuilder?.InvalidateCache();
            _lastTelFps = int.MinValue;
            MarkStateDirty(StateDomain.All);
            Api.LumenicApi.Host.InvalidateNativeCache();
            _images?.InvalidateUploaded();
            _mainSurface?.ClearLiveOverlay();
            _quickSurface?.ClearLiveOverlay();
            _mainSurface?.InvalidateNativeSurface();
            _quickSurface?.InvalidateNativeSurface();
            AvatarSettingsBridge.RefreshPreviewRendering();
            if (!_notifiedApiReady)
            {
                _notifiedApiReady = true;
                Api.LumenicApi.NotifyReady();
            }
        }
    }

    private void GetCurrentSurfaceDimensions(out uint mmW, out uint mmH, out uint qmW, out uint qmH)
    {
        CohtmlControlledView mmView = ViewManager.Instance?.cohtmlView;
        CohtmlControlledView qmView = CVR_MenuManager.Instance?.cohtmlView;

        mmW = (uint)Math.Max(1, mmView != null && mmView.Width > 0 ? mmView.Width : 2560);
        mmH = (uint)Math.Max(1, mmView != null && mmView.Height > 0 ? mmView.Height : 1440);
        qmW = (uint)Math.Max(1, qmView != null && qmView.Width > 0 ? qmView.Width : 2048);
        qmH = (uint)Math.Max(1, qmView != null && qmView.Height > 0 ? qmView.Height : 2048);
    }

    private void PushTelemetryIfNeeded()
    {
        if (_bridge == null || !_bridge.IsHealthy || _stateBuilder == null)
            return;

        _lastTelemetryPollTime = Time.unscaledTime;
        try
        {
            _stateBuilder.ReadTelemetry(_smoothedFps, out int fps, out int gamePing, out int voicePing, out string clockText, out string dateText);

            if (fps == _lastTelFps
                && gamePing == _lastTelGamePing
                && voicePing == _lastTelVoicePing
                && clockText == _lastTelClock
                && dateText == _lastTelDate)
            {
                return;
            }

            _lastTelFps = fps;
            _lastTelGamePing = gamePing;
            _lastTelVoicePing = voicePing;
            _lastTelClock = clockText;
            _lastTelDate = dateText;
            _bridge.PushTelemetry(fps, gamePing, voicePing, clockText, dateText);
            _loggedTelemetryError = false;
        }
        catch (Exception ex)
        {
            if (!_loggedTelemetryError)
            {
                _loggedTelemetryError = true;
                MelonLogger.Warning($"[LumenicMenu] Telemetry poll failed: {ex.Message}");
            }
        }
    }

    private void PushStateIfNeeded()
    {
        if (!_bridge.IsHealthy || _stateBuilder == null)
            return;

        if (_retryDomains != 0 && Time.unscaledTime >= _retryDomainsAt)
        {
            MarkStateDirty((StateDomain)_retryDomains);
            _retryDomains = 0;
        }

        StateDomain dirty = (StateDomain)Interlocked.Exchange(ref _dirtyDomains, (int)StateDomain.None);
        if (dirty == StateDomain.None)
            return;

        GetCurrentSurfaceDimensions(out uint mmW, out uint mmH, out uint qmW, out uint qmH);
        StateDomain failed = _stateBuilder.PushDirtyDomains(
            dirty,
            this,
            _images,
            _mainSurface,
            _quickSurface,
            _bridge,
            mmW,
            mmH,
            qmW,
            qmH);

        if (failed != StateDomain.None)
        {
            _retryDomains |= (int)failed;
            _retryDomainsAt = Time.unscaledTime + 2f;
        }
    }

    private void FallbackToVanilla(string reason)
    {
        MelonLogger.Error($"[LumenicMenu] Reverting to Vanilla UI: {reason}");
        SetKeyboardInputLock(false);
        _mediaWanted = false;
        MediaMetadata?.SetVisible(false);
        _mainSurface?.ClearLiveOverlay();
        _quickSurface?.ClearLiveOverlay();
        Settings.SetSessionFallback();
        AvatarSettingsBridge.RefreshPreviewRendering();
        MenuSurfaceHost.RestoreVanillaFrame(ViewManager.Instance?.cohtmlView);
        MenuSurfaceHost.RestoreVanillaFrame(CVR_MenuManager.Instance?.cohtmlView);
        QuickMenuUI.SyncToggles();
    }

    private void SetKeyboardInputLock(bool locked)
    {
        if (_keyboardLocked == locked)
            return;

        _keyboardLocked = locked;
        try
        {
            CVRInputManager._moduleKeyboard?.InputLock?.SetLock(InputLockReason, locked);
        }
        catch (Exception ex)
        {
            MelonLogger.Warning($"[LumenicMenu] Failed to update keyboard InputLock({locked}): {ex.Message}");
        }
    }

    private MenuSurfaceHost GetSurface(uint surfaceId)
    {
        return surfaceId == NativeBridge.SurfaceMain ? _mainSurface : _quickSurface;
    }

    private void CleanupAll()
    {
        Step(() => Settings.FlushPendingSave(0f, force: true));
        Step(() => Uix?.FlushPendingSaves(0f, force: true));
        Step(() => Uix?.Dispose());
        Uix = null;
        Step(() => RecentHistory?.FlushSave());
        Step(() => PinnedContent?.FlushSave());
        Step(() => Settings.OnSettingsChanged -= OnSettingsChanged);
        Step(() => _liveEvents?.Unsubscribe());
        Step(GameEvents.UnsubscribeGameEvents);
        Step(() => HarmonyInstance.UnpatchSelf());
        Step(() => SetKeyboardInputLock(false));

        Step(() => _mainSurface?.DetachAndDispose(_bridge));
        _mainSurface = null;
        Step(() => _quickSurface?.DetachAndDispose(_bridge));
        _quickSurface = null;

        Step(AvatarStageManager.RestoreMiniMeScale);
        Step(PlayerPreviewRig.DisposeInstance);
        Step(UiSoundPlayer.Dispose);

        Step(() => _images?.Dispose());
        _images = null;

        Step(() => MediaMetadata?.Dispose());
        MediaMetadata = null;

        Step(() => _bridge?.Dispose());
        _bridge = null;

        Step(() => Hud?.Dispose());
        Hud = null;
    }

    private static void Step(Action action)
    {
        try { action(); }
        catch (Exception ex) { MelonLogger.Warning($"[LumenicMenu] Cleanup step failed: {ex.Message}"); }
    }
}
