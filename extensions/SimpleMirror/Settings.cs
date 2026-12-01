using MelonLoader;
using UnityEngine;

namespace SimpleMirror
{
    internal enum MirrorLayerMode
    {
        Self = 0,
        Players = 1,
        Everything = 2
    }

    internal static class Settings
    {
        private static MelonPreferences_Category _category;
        private static MelonPreferences_Entry<float> _width;
        private static MelonPreferences_Entry<float> _height;
        private static MelonPreferences_Entry<float> _distance;
        private static MelonPreferences_Entry<float> _autoCloseDistance;
        private static MelonPreferences_Entry<bool> _followPlayer;
        private static MelonPreferences_Entry<bool> _cutout;
        private static MelonPreferences_Entry<int> _layerMode;
        private static bool _savePending;
        private static float _saveAtTime;

        public static float Width => Clamp(_width?.Value ?? 5f, 0.5f, 10f);
        public static float Height => Clamp(_height?.Value ?? 5f, 0.5f, 10f);
        public static float Distance => Clamp(_distance?.Value ?? 1.5f, 0.1f, 3f);
        public static float AutoCloseDistance => Clamp(_autoCloseDistance?.Value ?? 15f, 2f, 100f);
        public static bool FollowPlayer => _followPlayer?.Value ?? true;
        public static bool Cutout => _cutout?.Value ?? true;
        public static MirrorLayerMode LayerMode =>
            (MirrorLayerMode)Mathf.Clamp(_layerMode?.Value ?? (int)MirrorLayerMode.Self, 0, 2);

        public static void Init()
        {
            _category = MelonPreferences.CreateCategory("SimpleMirror", "SimpleMirror", is_hidden: true, should_save: true);
            _width = CreateHiddenEntry("Width", 5f, "Mirror Width (m)");
            _height = CreateHiddenEntry("Height", 5f, "Mirror Height (m)");
            _distance = CreateHiddenEntry("Distance", 1.5f, "Distance From Player (m)");
            _autoCloseDistance = CreateHiddenEntry("AutoCloseDistance", 15f, "Auto Close Distance (m)");
            _followPlayer = CreateHiddenEntry("FollowPlayer", true, "Follow Player");
            _cutout = CreateHiddenEntry("Cutout", true, "Cutout Mode");
            _layerMode = CreateHiddenEntry("LayerMode", (int)MirrorLayerMode.Self, "Reflected Layers");
        }

        public static void SetDimensions(float width, float height)
        {
            if (_width == null || _height == null)
                return;
            _width.Value = Clamp(width, 0.5f, 10f);
            _height.Value = Clamp(height, 0.5f, 10f);
        }

        public static void SetDistance(float distance)
        {
            if (_distance != null)
                _distance.Value = Clamp(distance, 0.1f, 3f);
        }

        public static void SetAutoCloseDistance(float distance)
        {
            if (_autoCloseDistance != null)
                _autoCloseDistance.Value = Clamp(distance, 2f, 100f);
        }

        public static void SetFollowPlayer(bool value)
        {
            if (_followPlayer != null)
                _followPlayer.Value = value;
        }

        public static void SetCutout(bool value)
        {
            if (_cutout != null)
                _cutout.Value = value;
        }

        public static void SetLayerMode(MirrorLayerMode value)
        {
            if (_layerMode != null)
                _layerMode.Value = Mathf.Clamp((int)value, 0, 2);
        }

        public static void Reset()
        {
            SetDimensions(5f, 5f);
            SetDistance(1.5f);
            SetAutoCloseDistance(15f);
            SetFollowPlayer(true);
            SetCutout(true);
            SetLayerMode(MirrorLayerMode.Self);
        }

        public static void Save()
        {
            _savePending = false;
            _category?.SaveToFile(false);
        }

        public static void ScheduleSave(float delaySeconds = 0.5f)
        {
            _savePending = true;
            _saveAtTime = Time.unscaledTime + delaySeconds;
        }

        public static void TickPendingSave()
        {
            if (_savePending && Time.unscaledTime >= _saveAtTime)
                Save();
        }

        public static void FlushPendingSave()
        {
            if (_savePending)
                Save();
        }

        private static MelonPreferences_Entry<T> CreateHiddenEntry<T>(
            string identifier,
            T defaultValue,
            string displayName)
            => _category.CreateEntry(
                identifier,
                defaultValue,
                displayName,
                description: null,
                is_hidden: true,
                dont_save_default: false);

        private static float Clamp(float value, float min, float max)
            => (float.IsNaN(value) || float.IsInfinity(value)) ? min : Mathf.Clamp(value, min, max);
    }
}
