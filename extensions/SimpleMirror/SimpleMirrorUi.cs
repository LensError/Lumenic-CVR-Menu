using System;
using LumenicMenu.Api;

namespace SimpleMirror
{
    internal sealed class SimpleMirrorUi : IDisposable
    {
        public const string ModId = "com.lenserror.simplemirror";
        private static readonly string[] LayerLabels = { "Self", "Players", "Everything" };

        private readonly SimpleMirrorController _mirror;
        private IDisposable _mirrorHandler;
        private ExtTabHandle _settingsTab;
        private ExtRegistrationHandle _settingsSlot;

        public SimpleMirrorUi(SimpleMirrorController mirror)
        {
            _mirror = mirror;
            _mirror.StateChanged += OnMirrorStateChanged;
        }

        public void Register()
        {
            _mirrorHandler = LumenicApi.RegisterQuickMenuMirrorHandler(
                ModId,
                _mirror.Toggle,
                () => _mirror.IsOpen);

            _settingsTab = LumenicApi.RegisterQuickMenuHubEntry(
                LumenicHubs.Mods,
                hubOptions: null,
                modId: ModId,
                entry: new ExtHubEntryOptions
                {
                    Id = "settings",
                    Title = "SimpleMirror",
                    Subtitle = "Mirror dimensions, layers, and placement",
                    Icon = "flip",
                    BadgeText = () => _mirror.IsOpen ? "ON" : null,
                    Priority = 20,
                    HideHeader = true
                },
                build: BuildSettingsCard);

            _settingsSlot = LumenicApi.Sections.Inject(
                ModId,
                LumenicSections.MmSettingsLumenic,
                ExtSlotPosition.InsideEnd,
                BuildSettingsCard,
                priority: 20,
                slotId: "simple_mirror_settings");
        }

        private void OnMirrorStateChanged()
        {
            MarkDirty();
            LumenicApi.NotifyQuickMenuMirrorStateChanged();
        }

        public void MarkDirty()
        {
            _settingsTab?.MarkDirty();
            _settingsSlot?.MarkDirty();
        }

        public void Dispose()
        {
            _mirror.StateChanged -= OnMirrorStateChanged;
            _mirrorHandler?.Dispose();
            _mirrorHandler = null;
            _settingsTab?.Dispose();
            _settingsTab = null;
            _settingsSlot?.Dispose();
            _settingsSlot = null;
        }

        private void BuildSettingsCard(UiBuilder ui)
        {
            ui.Card(card =>
            {
                card.Row(header =>
                {
                    header.Icon("flip", size: 17f, fg: "accent");
                    header.Text("SimpleMirror", size: 13f, weight: "bold", fg: "primary");
                    header.Badge(
                        _mirror.IsOpen ? "Active" : "Off",
                        icon: _mirror.IsOpen ? "visibility" : "visibility_off",
                        fg: _mirror.IsOpen ? "emerald" : "muted",
                        size: 9f);
                    header.Spacer(new ExtStyle { Grow = 1f });
                    header.Button(
                        "simple_mirror_toggle",
                        _mirror.IsOpen ? "Close" : "Open",
                        () => _mirror.Toggle(),
                        icon: "flip",
                        variant: _mirror.IsOpen ? null : "accent",
                        size: 10.5f);
                }, new ExtStyle { Align = "center", Gap = 7f });

                card.Text(
                    "Borderless personal mirror. Only this client can see the mirror object.",
                    size: 10f,
                    fg: "muted",
                    wrap: true);

                card.Row(sizeRow =>
                {
                    sizeRow.Slider(
                        "simple_mirror_width",
                        $"Width {Settings.Width:0.0}m",
                        Settings.Width,
                        0.5f,
                        10f,
                        value => UpdateSize(value, Settings.Height),
                        step: 0.1f,
                        style: new ExtStyle { Grow = 1f });
                    sizeRow.Slider(
                        "simple_mirror_height",
                        $"Height {Settings.Height:0.0}m",
                        Settings.Height,
                        0.5f,
                        10f,
                        value => UpdateSize(Settings.Width, value),
                        step: 0.1f,
                        style: new ExtStyle { Grow = 1f });
                }, new ExtStyle { Gap = 8f });

                card.Row(distanceRow =>
                {
                    distanceRow.Slider(
                        "simple_mirror_distance",
                        $"Distance {Settings.Distance:0.0}m",
                        Settings.Distance,
                        0.1f,
                        3f,
                        value =>
                        {
                            Settings.SetDistance(value);
                            Settings.ScheduleSave();
                            _mirror.ApplySettings(repositionFollow: true);
                            MarkDirty();
                        },
                        step: 0.1f,
                        style: new ExtStyle { Grow = 1f });
                    distanceRow.Slider(
                        "simple_mirror_auto_close",
                        $"Auto Close {Settings.AutoCloseDistance:0}m",
                        Settings.AutoCloseDistance,
                        2f,
                        100f,
                        value =>
                        {
                            Settings.SetAutoCloseDistance(value);
                            Settings.ScheduleSave();
                            MarkDirty();
                        },
                        step: 1f,
                        tooltip: "Closes this mirror when you move beyond this distance while it is world anchored.",
                        style: new ExtStyle { Grow = 1f });
                }, new ExtStyle { Gap = 8f });

                card.Tabs(
                    "simple_mirror_layers",
                    LayerLabels,
                    (int)Settings.LayerMode,
                    idx =>
                    {
                        Settings.SetLayerMode((MirrorLayerMode)idx);
                        Settings.Save();
                        _mirror.ApplySettings(repositionFollow: false);
                        MarkDirty();
                    },
                    size: 10f);

                card.Row(options =>
                {
                    options.Toggle(
                        "simple_mirror_follow",
                        "Follow Player",
                        Settings.FollowPlayer,
                        value =>
                        {
                            Settings.SetFollowPlayer(value);
                            Settings.Save();
                            _mirror.ApplySettings(repositionFollow: true);
                            MarkDirty();
                        },
                        icon: "my_location",
                        size: 10.5f,
                        style: new ExtStyle { Grow = 1f });
                    options.Toggle(
                        "simple_mirror_cutout",
                        "Cutout",
                        Settings.Cutout,
                        value =>
                        {
                            Settings.SetCutout(value);
                            Settings.Save();
                            _mirror.ApplySettings(repositionFollow: false);
                            MarkDirty();
                        },
                        icon: "crop",
                        size: 10.5f,
                        style: new ExtStyle { Grow = 1f });
                    options.Button(
                        "simple_mirror_reset",
                        "Reset",
                        () =>
                        {
                            Settings.Reset();
                            Settings.Save();
                            _mirror.ApplySettings(repositionFollow: true);
                            MarkDirty();
                        },
                        icon: "restart_alt",
                        size: 10.5f);
                }, new ExtStyle { Align = "center", Gap = 8f });
            }, new ExtStyle { Gap = 7f });
        }

        private void UpdateSize(float width, float height)
        {
            Settings.SetDimensions(width, height);
            Settings.ScheduleSave();
            _mirror.ApplySettings(repositionFollow: false);
            MarkDirty();
        }
    }
}
