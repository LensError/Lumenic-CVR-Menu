using System;
using System.Reflection;
using ABI_RC.Core.Player;
using ABI_RC.Core.Savior;
using MelonLoader;
using UnityEngine;

namespace SimpleMirror
{
    internal sealed class SimpleMirrorController : IDisposable
    {
        private static readonly MethodInfo SetCutoutModeMethod =
            typeof(PersonalMirrorController).GetMethod(
                "SetCutoutMode",
                BindingFlags.Instance | BindingFlags.NonPublic);

        private GameObject _root;
        private PersonalMirrorController _controller;
        private float _nextAutoCloseCheck;

        public event Action StateChanged;

        public bool IsOpen => _root != null && _root.activeSelf;

        public bool Toggle()
        {
            if (IsOpen)
            {
                Close();
                return true;
            }
            return Open();
        }

        public bool Open()
        {
            if (!EnsureMirror() || PlayerSetup.Instance == null || PlayerSetup.Instance.activeCam == null)
                return false;

            PlaceForCurrentView();
            ApplySettings(repositionFollow: true);
            _root.SetActive(true);
            _nextAutoCloseCheck = Time.unscaledTime + 0.5f;
            StateChanged?.Invoke();
            return true;
        }

        public void Close()
        {
            if (_root == null || !_root.activeSelf)
                return;
            _root.SetActive(false);
            StateChanged?.Invoke();
        }

        public void ApplySettings(bool repositionFollow)
        {
            if (_controller == null)
                return;

            if (repositionFollow && IsOpen && Settings.FollowPlayer)
                PlaceForCurrentView();

            Transform offset = _controller.offsetTransform;
            if (offset != null)
            {
                Vector3 scale = offset.localScale;
                offset.localScale = new Vector3(Settings.Width, Settings.Height, scale.z);
            }

            _controller.SetMirrorDistance(Settings.Distance);
            _controller.SetMirrorTransparency(1f);
            _controller.SetFrameVisibility(false);
            _controller.SetPickupable(false);
            _controller.SetMirrorLayers(ToMirrorLayers(Settings.LayerMode));
            try
            {
                SetCutoutModeMethod?.Invoke(_controller, new object[] { Settings.Cutout });
            }
            catch (Exception ex)
            {
                MelonLogger.Warning($"[SimpleMirror] Could not apply cutout mode: {ex.Message}");
            }
            // CVR's PersonalMirrorController.SetWorldAnchored(true) parents to PlayerSetup (follows player).
            _controller.SetWorldAnchored(Settings.FollowPlayer);
        }

        public void Tick()
        {
            if (!IsOpen || Settings.FollowPlayer || Time.unscaledTime < _nextAutoCloseCheck)
                return;

            _nextAutoCloseCheck = Time.unscaledTime + 0.5f;
            PlayerSetup player = PlayerSetup.Instance;
            if (player == null || player.activeCam == null || _controller?.offsetTransform == null)
                return;

            float distance = Vector3.Distance(
                player.activeCam.transform.position,
                _controller.offsetTransform.position);
            if (distance > Settings.AutoCloseDistance)
                Close();
        }

        public void Dispose()
        {
            if (_root != null)
                UnityEngine.Object.Destroy(_root);
            _root = null;
            _controller = null;
        }

        private bool EnsureMirror()
        {
            if (_root != null && _controller != null)
                return true;

            GameObject prefab = MetaPort.Instance?.personalMirrorPrefab;
            if (prefab == null)
            {
                MelonLogger.Warning("[SimpleMirror] ChilloutVR personal mirror prefab is unavailable.");
                return false;
            }

            _root = UnityEngine.Object.Instantiate(prefab);
            _root.name = "LumenicSimpleMirror";
            _root.SetActive(false);
            UnityEngine.Object.DontDestroyOnLoad(_root);
            _controller = _root.GetComponent<PersonalMirrorController>();
            if (_controller == null)
            {
                MelonLogger.Warning("[SimpleMirror] Personal mirror prefab has no PersonalMirrorController.");
                UnityEngine.Object.Destroy(_root);
                _root = null;
                return false;
            }
            return true;
        }

        private void PlaceForCurrentView()
        {
            PlayerSetup player = PlayerSetup.Instance;
            if (player?.activeCam == null || _root == null || _controller == null)
                return;

            Transform camera = player.activeCam.transform;
            Vector3 up = player.transform.up;
            Vector3 forward = Vector3.ProjectOnPlane(player.GetPlayerForward(), up);
            if (forward.sqrMagnitude < 1e-6f)
                forward = Vector3.ProjectOnPlane(player.transform.forward, up);
            if (forward.sqrMagnitude < 1e-6f)
                forward = player.transform.forward;
            forward.Normalize();

            _root.transform.SetParent(null, worldPositionStays: false);
            _root.transform.position = camera.position;
            _root.transform.rotation = Quaternion.LookRotation(forward, up);
            _controller.ResetLocalTransform();
        }

        private static MirrorLayers ToMirrorLayers(MirrorLayerMode mode)
        {
            return mode switch
            {
                MirrorLayerMode.Players => MirrorLayers.ShowOnlyPlayers,
                MirrorLayerMode.Everything => MirrorLayers.ShowEverything,
                _ => MirrorLayers.ShowOnlySelf
            };
        }
    }
}
