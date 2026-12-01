using System;
using System.Collections.Generic;
using System.Linq;
using LumenicMenu.Api;
using UnityEngine;

namespace RelayChat
{
    internal sealed class LumenicChatUi : IDisposable
    {
        private const string ModId = "com.lenserror.relaychat";

        private static readonly string[] PolicyLabels = { "Friends Only", "Everyone", "Nobody" };

        private readonly ChatService _service;
        private readonly NotificationAudio _audio;
        private ExtTabHandle _qmTab;
        private ExtTabHandle _mmTab;
        private ExtRegistrationHandle _qmNotifSlot;

        // First-time onboarding draft state
        private ChatRequestPolicy _draftPolicy;
        private bool _draftPublicRoom;
        private bool _draftPublicNotifs;
        private bool _draftPrivateNotifs;
        private bool _draftPrivateHudIcon;
        private bool _draftPublicHudIcon;
        private bool _draftPrivateSound;
        private bool _draftPublicSound;
        private float _draftSoundVolume;
        private string _draftRelayUrl;
        private bool _draftAgreed;

        // Runtime UI state
        private int _qmSubTab;
        private bool _mmShowSettings;
        private readonly Dictionary<string, string> _composerByRoom = new Dictionary<string, string>(StringComparer.Ordinal);
        private string _joinCodeInput = string.Empty;
        private string _settingsUrlInput = string.Empty;
        private string _settingsNameInput = string.Empty;
        private bool _disposed;

        public LumenicChatUi(ChatService service, NotificationAudio audio)
        {
            _service = service;
            _audio = audio;
            SyncDraftFromSettings();
            _service.OnStateChanged += RefreshAll;
            _service.OnToastRequested += HandleToast;
            _service.OnHudNotificationRequested += HandleHudNotification;
            _service.OnSoundRequested += HandleSound;
        }

        public void Register()
        {
            _qmTab = LumenicApi.RegisterQuickMenuTab(ModId, new ExtTabOptions
            {
                Id = "relaychat",
                Title = "RelayChat",
                Subtitle = "Chat across worlds",
                Icon = "forum",
                BadgeText = GetBadgeText,
                HideHeader = true,
                Priority = 20
            }, BuildQuickMenuPage);

            _mmTab = LumenicApi.RegisterMainMenuTab(ModId, new ExtTabOptions
            {
                Id = "relaychat_mm",
                Title = "RelayChat",
                Subtitle = "Chat with people across worlds",
                Icon = "forum",
                BadgeText = GetBadgeText,
                HideHeader = true,
                Priority = 20
            }, BuildMainMenuPage);

            _qmNotifSlot = LumenicApi.Sections.Inject(
                ModId,
                LumenicSections.QmHomeNotifications,
                ExtSlotPosition.InsideStart,
                BuildQmHomeNotificationSlot,
                priority: 20);
        }

        public void RefreshAll()
        {
            if (_disposed)
                return;
            SyncHudBadges();
            _qmTab?.MarkDirty();
            _mmTab?.MarkDirty();
            _qmNotifSlot?.MarkDirty();
        }

        private void SyncHudBadges()
        {
            if (_disposed)
                return;

            ChatServiceSnapshot snap = _service.GetSnapshot();
            bool ready = Settings.HasCompletedSetup;
            LumenicApi.SetHudBadge(ModId, "private_unread", ready && Settings.PrivateHudIcon && snap.PrivateUnreadCount > 0, icon: "lock", color: "accent");
            LumenicApi.SetHudBadge(ModId, "public_unread", ready && Settings.PublicHudIcon && snap.PublicUnreadCount > 0, icon: "globe", color: "amber");
        }

        private void HandleSound(NotificationSoundKind kind)
        {
            if (_disposed || _audio == null)
                return;
            _audio.Request(kind, Settings.SoundVolume);
        }

        private string GetBadgeText()
        {
            if (!Settings.HasCompletedSetup)
                return "NEW";
            int count = _service.GetSnapshot().TotalBadgeCount;
            return count > 0 ? count.ToString() : null;
        }

        private void HandleToast(string message, float duration)
        {
            if (_disposed || string.IsNullOrWhiteSpace(message))
                return;
            LumenicApi.ShowToast(message, duration);
        }

        private void HandleHudNotification(string category, string headline, string body, float duration)
        {
            if (_disposed)
                return;
            LumenicApi.ShowHudNotification(category, headline, body, duration);
        }

        private void BuildQmHomeNotificationSlot(UiBuilder ui)
        {
            if (!Settings.HasCompletedSetup)
                return;

            ChatServiceSnapshot snap = _service.GetSnapshot();
            if (snap.IncomingRequests.Count == 0)
                return;

            foreach (IncomingChatRequest req in snap.IncomingRequests)
            {
                string reqId = req.ReqId;
                ui.Row(r =>
                {
                    r.Icon(req.IsGroup ? "groups" : "forum", size: 15f, fg: "amber");
                    r.Col(col =>
                    {
                        col.Text(req.FromName, size: 11f, weight: "bold", ellipsis: true);
                        col.Text(req.IsGroup ? $"Group invite: {req.RoomTitle}" : "Wants to chat with you",
                            size: 9.5f, fg: "muted", ellipsis: true);
                    }, new ExtStyle { Grow = 1f, Gap = 1f });

                    r.Button($"qm_notif_acc_{reqId}", "Accept", () =>
                    {
                        if (_service.AcceptRequest(reqId))
                        {
                            _qmSubTab = 0;
                            _qmTab?.Open();
                        }
                    }, variant: "emerald", size: 10f);

                    r.IconButton($"qm_notif_dec_{reqId}", "close", () => _service.DeclineRequest(reqId),
                        variant: "danger", tooltip: "Decline");
                }, new ExtStyle { Align = "center", Gap = 6f, Px = 8f, Py = 5f, Bg = "card_inner", Radius = 6f });
            }
        }

        private void SyncDraftFromSettings()
        {
            _draftPolicy = Settings.RequestPolicy;
            _draftPublicRoom = Settings.JoinPublicRoom;
            _draftPublicNotifs = Settings.PublicNotifications;
            _draftPrivateNotifs = Settings.PrivateNotifications;
            _draftPrivateHudIcon = Settings.PrivateHudIcon;
            _draftPublicHudIcon = Settings.PublicHudIcon;
            _draftPrivateSound = Settings.PrivateSound;
            _draftPublicSound = Settings.PublicSound;
            _draftSoundVolume = Settings.SoundVolume;
            _draftRelayUrl = Settings.RelayUrl;
            _settingsUrlInput = Settings.RelayUrl;
            _settingsNameInput = Settings.DisplayNameOverride;
        }

        // ====================================================================
        // Quick Menu (800x800)
        // ====================================================================

        private void BuildQuickMenuPage(UiBuilder ui)
        {
            if (!Settings.HasCompletedSetup)
            {
                _service.SetChatViewVisible(isMainMenu: false, visible: false);
                BuildOnboarding(ui, ExtSurface.QuickMenu);
                return;
            }

            ChatServiceSnapshot snap = _service.GetSnapshot();

            // Header bar
            ui.Card(card =>
            {
                card.Row(row =>
                {
                    row.Icon("forum", size: 17f, fg: "accent");
                    row.Col(col =>
                    {
                        col.Row(top =>
                        {
                            top.Text("RelayChat", size: 13f, weight: "bold");
                            top.Badge(
                                snap.PresenceConnected ? "Online" : "Connecting",
                                fg: snap.PresenceConnected ? "emerald" : "amber");
                        }, new ExtStyle { Align = "center", Gap = 6f });
                        col.Text($"{snap.OnlinePeers.Count} people available - messages disappear when everyone leaves",
                            size: 10f, fg: "muted", ellipsis: true);
                    }, new ExtStyle { Grow = 1f, Gap = 2f });

                    row.IconButton("qm_new_room", "add_comment", () =>
                    {
                        _service.CreatePrivateRoom("Private Room", isGroup: false);
                        _qmSubTab = 0;
                        RefreshAll();
                    }, variant: "accent", tooltip: "Start a private chat");

                    row.IconButton("qm_paste_code", "content_paste_go", () => PasteAndJoinCode(),
                        tooltip: "Join with a room code");
                }, new ExtStyle { Align = "center", Gap = 8f });
            }, new ExtStyle { Px = 10f, Py = 7f });

            // Sub-tab bar
            int reqCount = snap.IncomingRequests.Count;
            string peopleLabel = reqCount > 0 ? $"People ({reqCount} req)" : $"People ({snap.OnlinePeers.Count})";
            ui.Tabs("qm_subtabs", new[] { $"Chats ({snap.Rooms.Count})", peopleLabel, "Settings" }, _qmSubTab, idx =>
            {
                _qmSubTab = idx;
                RefreshAll();
            });

            if (_qmSubTab == 0)
            {
                BuildQmChatsView(ui, snap);
            }
            else if (_qmSubTab == 1)
            {
                _service.SetChatViewVisible(isMainMenu: false, visible: false);
                BuildPeopleAndRequestsView(ui, snap, ExtSurface.QuickMenu);
            }
            else
            {
                _service.SetChatViewVisible(isMainMenu: false, visible: false);
                BuildSettingsView(ui, ExtSurface.QuickMenu);
            }
        }

        private void BuildQmChatsView(UiBuilder ui, ChatServiceSnapshot snap)
        {
            if (snap.Rooms.Count == 0)
            {
                _service.SetChatViewVisible(isMainMenu: false, visible: false);
                ui.Card(card =>
                {
                    card.Col(col =>
                    {
                        col.Icon("lock", size: 28f, fg: "accent");
                        col.Text("No Active Temporary Chats", size: 13f, weight: "bold", align: "center");
                        col.Text("Start a private chat, invite someone online, or join with a room code.",
                            size: 11f, fg: "muted", align: "center", wrap: true);
                        col.Row(r =>
                        {
                            r.Button("empty_people", "Online People", () => { _qmSubTab = 1; RefreshAll(); }, icon: "group", variant: "accent");
                            r.Button("empty_new", "New Room", () => { _service.CreatePrivateRoom("Private Room", false); RefreshAll(); }, icon: "add");
                        }, new ExtStyle { Gap = 8f, Justify = "center" });
                    }, new ExtStyle { Center = true, Gap = 8f, Py = 18f });
                }, new ExtStyle { Grow = 1f });
                return;
            }

            // Room selector pills
            ui.HScroll("qm_room_pills", row =>
            {
                foreach (RoomSnapshot room in snap.Rooms)
                {
                    bool selected = room.RoomId == snap.ActiveRoomId;
                    string label = room.UnreadCount > 0 ? $"{room.Title} ({room.UnreadCount})" : room.Title;
                    string icon = room.IsPublic ? "public" : (room.IsGroup ? "groups" : "lock");
                    string rid = room.RoomId;
                    row.Button($"rm_pill_{rid}", label, () => _service.SelectRoom(rid),
                        icon: icon,
                        variant: selected ? "accent" : "default",
                        active: selected,
                        size: 10.5f);
                }
            }, new ExtStyle { Gap = 5f, H = 28f });

            RoomSnapshot active = snap.Rooms.FirstOrDefault(r => r.RoomId == snap.ActiveRoomId) ?? snap.Rooms[0];
            BuildActiveRoomPanel(ui, snap, active, ExtSurface.QuickMenu);
        }

        // ====================================================================
        // Main Menu (1280x720)
        // ====================================================================

        private void BuildMainMenuPage(UiBuilder ui)
        {
            if (!Settings.HasCompletedSetup)
            {
                _service.SetChatViewVisible(isMainMenu: true, visible: false);
                BuildOnboarding(ui, ExtSurface.MainMenu);
                return;
            }

            ChatServiceSnapshot snap = _service.GetSnapshot();

            ui.Row(root =>
            {
                // Left Sidebar
                root.Col(left =>
                {
                    // Status Card
                    left.Card(card =>
                    {
                        card.Row(r =>
                        {
                            r.Icon("forum", size: 18f, fg: "accent");
                            r.Col(c =>
                            {
                                c.Text("RelayChat", size: 14f, weight: "bold");
                                c.Text(snap.PresenceConnected
                                        ? $"Online - {snap.OnlinePeers.Count} people available"
                                        : "Connecting...",
                                    size: 10.5f, fg: snap.PresenceConnected ? "emerald" : "amber", ellipsis: true);
                            }, new ExtStyle { Grow = 1f, Gap = 1f });

                            r.IconButton("mm_settings_btn", "settings", () =>
                            {
                                _mmShowSettings = !_mmShowSettings;
                                RefreshAll();
                            }, variant: _mmShowSettings ? "accent" : "default", active: _mmShowSettings, tooltip: "Settings");
                        }, new ExtStyle { Align = "center", Gap = 8f });

                        card.Row(r =>
                        {
                            r.Button("mm_new_dm", "New Room", () =>
                            {
                                _service.CreatePrivateRoom("Private Room", isGroup: false);
                                _mmShowSettings = false;
                                RefreshAll();
                            }, icon: "add", variant: "accent", style: new ExtStyle { Grow = 1f });

                            r.Button("mm_paste", "Paste Code", () =>
                            {
                                PasteAndJoinCode();
                                _mmShowSettings = false;
                            }, icon: "content_paste_go", style: new ExtStyle { Grow = 1f });
                        }, new ExtStyle { Gap = 6f });
                    }, new ExtStyle { P = 10f, Gap = 8f });

                    // Sidebar scroll: Requests + Active Rooms + Online Users
                    left.Card(sideCard =>
                    {
                        sideCard.Scroll("mm_sidebar_scroll", list =>
                        {
                        if (snap.IncomingRequests.Count > 0)
                        {
                            list.Text($"CHAT REQUESTS ({snap.IncomingRequests.Count})", size: 10f, weight: "bold", fg: "amber");
                            foreach (IncomingChatRequest req in snap.IncomingRequests)
                            {
                                string reqId = req.ReqId;
                                list.Card(rc =>
                                {
                                    rc.Row(r =>
                                    {
                                        r.Icon(req.IsGroup ? "groups" : "mail", size: 15f, fg: "amber");
                                        r.Col(c =>
                                        {
                                            c.Text(req.FromName, size: 11.5f, weight: "semibold", ellipsis: true);
                                            c.Text(req.IsGroup ? $"Group invite: {req.RoomTitle}" : "Wants to chat", size: 10f, fg: "muted", ellipsis: true);
                                        }, new ExtStyle { Grow = 1f, Gap = 1f });
                                    }, new ExtStyle { Align = "center", Gap = 6f });

                                    rc.Row(btns =>
                                    {
                                        btns.Button($"mm_acc_{reqId}", "Accept", () =>
                                        {
                                            _service.AcceptRequest(reqId);
                                            _mmShowSettings = false;
                                        }, variant: "emerald", style: new ExtStyle { Grow = 1f });
                                        btns.Button($"mm_dec_{reqId}", "Decline", () => _service.DeclineRequest(reqId),
                                            variant: "danger", style: new ExtStyle { Grow = 1f });
                                    }, new ExtStyle { Gap = 6f });
                                }, new ExtStyle { P = 8f, Gap = 6f });
                            }
                        }

                        list.Text($"ACTIVE CHATS ({snap.Rooms.Count})", size: 10f, weight: "bold", fg: "muted");
                        if (snap.Rooms.Count == 0)
                        {
                            list.Text("No active chats yet.", size: 10.5f, fg: "dim", style: new ExtStyle { Px = 6f, Py = 4f });
                        }
                        else
                        {
                            foreach (RoomSnapshot room in snap.Rooms)
                            {
                                string rid = room.RoomId;
                                bool selected = !_mmShowSettings && room.RoomId == snap.ActiveRoomId;
                                list.CustomButton($"mm_room_{rid}", c =>
                                {
                                    c.Row(r =>
                                    {
                                        r.Icon(room.IsPublic ? "public" : (room.IsGroup ? "groups" : "lock"),
                                            size: 15f, fg: room.IsPublic ? "amber" : "accent");
                                        r.Col(col =>
                                        {
                                            col.Text(room.Title, size: 11.5f, weight: "semibold", ellipsis: true);
                                            int others = Math.Max(0, room.PeerCount - 1);
                                            col.Text(others > 0
                                                    ? $"{others} {(others == 1 ? "person" : "people")} online | {(room.IsPublic ? "Public" : "Private")}"
                                                    : $"Only you | {(room.IsPublic ? "Public" : "Private")}",
                                                size: 9.5f, fg: "muted");
                                        }, new ExtStyle { Grow = 1f, Gap = 1f });

                                        if (room.UnreadCount > 0)
                                            r.Badge(room.UnreadCount.ToString(), fg: "accent");
                                    }, new ExtStyle { Align = "center", Gap = 8f });
                                }, onClick: () =>
                                {
                                    _mmShowSettings = false;
                                    _service.SelectRoom(rid);
                                }, active: selected, style: new ExtStyle { Px = 8f, Py = 6f, Radius = 6f });
                            }
                        }

                        list.Divider();
                        list.Text($"ONLINE USERS ({snap.OnlinePeers.Count})", size: 10f, weight: "bold", fg: "muted");
                        if (snap.OnlinePeers.Count == 0)
                        {
                            list.Text("No other RelayChat users online.", size: 10.5f, fg: "dim", style: new ExtStyle { Px = 6f, Py = 4f });
                        }
                        else
                        {
                            foreach (OnlinePeer peer in snap.OnlinePeers)
                            {
                                string peerHash = peer.UserHash;
                                list.Row(r =>
                                {
                                    r.Col(c =>
                                    {
                                        c.Row(top =>
                                        {
                                            top.Text(peer.Name, size: 11f, weight: "semibold", ellipsis: true, style: new ExtStyle { Grow = 1f });
                                            if (peer.IsFriend)
                                                top.Badge("Friend", fg: "emerald");
                                        }, new ExtStyle { Align = "center", Gap = 4f });
                                    }, new ExtStyle { Grow = 1f });

                                    bool canRequest = CanRequestPeer(peer, out string disabledReason);
                                    r.IconButton($"mm_msg_{peerHash}", "send", () =>
                                    {
                                        if (_service.SendChatRequestToPeer(peerHash, null, out string err))
                                        {
                                            _mmShowSettings = false;
                                            LumenicApi.ShowToast($"Chat request sent to {peer.Name}", 2.5f);
                                        }
                                        else if (!string.IsNullOrEmpty(err))
                                        {
                                            LumenicApi.ShowToast(err, 2.5f);
                                        }
                                    }, variant: "accent", disabled: !canRequest, tooltip: canRequest ? "Send chat request" : disabledReason);

                                    r.IconButton($"mm_blk_{peerHash}", peer.IsBlocked ? "check_circle" : "block", () =>
                                    {
                                        bool nowBlocked = _service.ToggleBlockUser(peerHash);
                                        LumenicApi.ShowToast(nowBlocked ? $"Blocked {peer.Name}" : $"Unblocked {peer.Name}", 2f);
                                    }, variant: peer.IsBlocked ? "default" : "danger", tooltip: peer.IsBlocked ? "Unblock User" : "Block & Mute User");
                                }, new ExtStyle { Align = "center", Gap = 6f, Px = 8f, Py = 5f, Bg = "card_inner", Radius = 6f });
                            }
                        }
                        }, new ExtStyle { Grow = 1f, Gap = 6f });
                    }, new ExtStyle { Grow = 1f, P = 8f });
                }, new ExtStyle { W = 320f, Gap = 8f });

                // Right Main Pane
                root.Col(right =>
                {
                    if (_mmShowSettings)
                    {
                        _service.SetChatViewVisible(isMainMenu: true, visible: false);
                        BuildSettingsView(right, ExtSurface.MainMenu);
                    }
                    else if (snap.Rooms.Count > 0)
                    {
                        RoomSnapshot active = snap.Rooms.FirstOrDefault(r => r.RoomId == snap.ActiveRoomId) ?? snap.Rooms[0];
                        BuildActiveRoomPanel(right, snap, active, ExtSurface.MainMenu);
                    }
                    else
                    {
                        _service.SetChatViewVisible(isMainMenu: true, visible: false);
                        right.Card(card =>
                        {
                            card.Col(col =>
                            {
                                col.Icon("enhanced_encryption", size: 34f, fg: "accent");
                                col.Text("Chat Across Worlds", size: 15f, weight: "bold", align: "center");
                                col.Text("Choose someone online, start a private room, or join with a room code. Messages disappear when everyone leaves.",
                                    size: 11.5f, fg: "muted", align: "center", wrap: true);
                            }, new ExtStyle { Center = true, Gap = 10f, Px = 32f, Py = 36f });
                        }, new ExtStyle { Grow = 1f, Center = true });
                    }
                }, new ExtStyle { Grow = 1f, Gap = 8f });
            }, new ExtStyle { Grow = 1f, Gap = 10f });
        }

        // ====================================================================
        // Shared Components
        // ====================================================================

        private void BuildOnboarding(UiBuilder ui, ExtSurface surface)
        {
            ui.Scroll($"onboard_scroll_{surface}", list =>
            {
                list.Card(card =>
                {
                    card.Row(r =>
                    {
                        r.Icon("enhanced_encryption", size: 24f, fg: "accent");
                        r.Col(c =>
                        {
                            c.Text("Welcome to RelayChat", size: 15f, weight: "bold");
                            c.Text("Chat across worlds without saving message history.", size: 11f, fg: "muted");
                        }, new ExtStyle { Grow = 1f, Gap = 2f });
                    }, new ExtStyle { Align = "center", Gap = 10f });

                    card.Divider();
                    card.Text("Private chats and group chats stay private and are not saved.",
                        size: 11f, fg: "muted", wrap: true);
                }, new ExtStyle { P = 12f, Gap = 8f });

                // Request policy choice
                list.Card(card =>
                {
                    card.Text("1. Who can send you chat requests?", size: 12.5f, weight: "bold");
                    card.Text("Choose who is allowed to start a conversation with you.", size: 10.5f, fg: "muted", wrap: true);
                    card.Tabs("ob_policy", PolicyLabels, (int)_draftPolicy, idx =>
                    {
                        _draftPolicy = (ChatRequestPolicy)idx;
                        RefreshAll();
                    });
                }, new ExtStyle { P = 12f, Gap = 8f });

                // Opt-in public room + notifications + HUD icons & sounds
                list.Card(card =>
                {
                    card.Text("2. Public Room, HUD Icons & Sounds", size: 12.5f, weight: "bold");
                    card.Toggle("ob_pub_join", "Join the Public Lounge",
                        _draftPublicRoom, v =>
                        {
                            _draftPublicRoom = v;
                            if (!v)
                            {
                                _draftPublicNotifs = false;
                                _draftPublicHudIcon = false;
                                _draftPublicSound = false;
                            }
                            RefreshAll();
                        }, icon: "public");

                    card.Divider();
                    card.Text("Private DMs & Invites", size: 11f, weight: "semibold", fg: "accent");
                    card.Toggle("ob_priv_notif", "Show private chat notifications",
                        _draftPrivateNotifs, v => { _draftPrivateNotifs = v; RefreshAll(); }, icon: "notifications_active");
                    card.Toggle("ob_priv_hud", "Show unread private chats in the HUD",
                        _draftPrivateHudIcon, v => { _draftPrivateHudIcon = v; RefreshAll(); }, icon: "lock");
                    card.Toggle("ob_priv_snd", "Play a sound for private chats",
                        _draftPrivateSound, v => { _draftPrivateSound = v; RefreshAll(); }, icon: "volume_up");

                    card.Divider();
                    card.Text("Public Lounge", size: 11f, weight: "semibold", fg: "amber");
                    card.Toggle("ob_pub_notif", "Show Public Lounge notifications",
                        _draftPublicNotifs, v => { _draftPublicNotifs = v; RefreshAll(); },
                        icon: _draftPublicNotifs ? "notifications_active" : "notifications_off",
                        disabled: !_draftPublicRoom);
                    card.Toggle("ob_pub_hud", "Show unread Public Lounge chats in the HUD",
                        _draftPublicHudIcon, v => { _draftPublicHudIcon = v; RefreshAll(); },
                        icon: "public",
                        disabled: !_draftPublicRoom);
                    card.Toggle("ob_pub_snd", "Play a sound for Public Lounge messages",
                        _draftPublicSound, v => { _draftPublicSound = v; RefreshAll(); },
                        icon: "volume_down",
                        disabled: !_draftPublicRoom);

                    card.Divider();
                    card.Slider("ob_snd_vol", $"Chime Volume ({Mathf.RoundToInt(_draftSoundVolume * 100f)}%)",
                        _draftSoundVolume, 0.05f, 1.0f,
                        v => { _draftSoundVolume = v; RefreshAll(); }, step: 0.05f);
                    card.Row(r =>
                    {
                        r.Button("ob_test_priv", "Test Private", () => _audio?.Request(NotificationSoundKind.PrivateMessage, _draftSoundVolume, bypassCooldown: true), icon: "play_arrow", size: 10.5f);
                        r.Button("ob_test_glob", "Test Public", () => _audio?.Request(NotificationSoundKind.GlobalMessage, _draftSoundVolume, bypassCooldown: true), icon: "play_arrow", size: 10.5f);
                        r.Button("ob_test_inv", "Test Invite", () => _audio?.Request(NotificationSoundKind.Invite, _draftSoundVolume, bypassCooldown: true), icon: "play_arrow", size: 10.5f);
                    }, new ExtStyle { Gap = 6f });
                }, new ExtStyle { P = 12f, Gap = 7f });

                // Relay URL
                list.Card(card =>
                {
                    card.Text("3. Connection", size: 12.5f, weight: "bold");
                    card.Text("RelayChat is ready to use. Only change this if someone gave you a custom server.", size: 10.5f, fg: "muted", wrap: true);
                    card.Row(r =>
                    {
                        r.TextInput("ob_url", _draftRelayUrl, placeholder: Settings.DefaultRelayUrl,
                            onChange: s => _draftRelayUrl = s,
                            onSubmit: s => { _draftRelayUrl = s; RefreshAll(); },
                            style: new ExtStyle { Grow = 1f });
                        r.IconButton("ob_url_kb", "keyboard", () =>
                        {
                            LumenicApi.OpenKeyboard(_draftRelayUrl, s => { _draftRelayUrl = s; RefreshAll(); },
                                title: "Custom Server Address", placeholder: Settings.DefaultRelayUrl, surface: surface);
                        });
                    }, new ExtStyle { Align = "center", Gap = 6f });
                }, new ExtStyle { P = 12f, Gap = 8f });

                // Privacy, Network & AS-IS Disclosure + Required Consent
                list.Card(card =>
                {
                    card.Text("4. Privacy & Terms Disclosure", size: 12.5f, weight: "bold");
                    card.Text("- RelayChat uses a small server to connect users. Your IP address is visible to that server while connected.",
                        size: 10.2f, fg: "muted", wrap: true);
                    card.Text("- Private chats are encrypted. The Public Lounge is visible to anyone who joins it.",
                        size: 10.2f, fg: "muted", wrap: true);
                    card.Text("- Chat is not moderated. You are responsible for what you send. RelayChat keeps no message history.",
                        size: 10.2f, fg: "muted", wrap: true);
                    card.Toggle("ob_agree", "I understand and want to connect",
                        _draftAgreed, v => { _draftAgreed = v; RefreshAll(); }, icon: "verified_user");
                }, new ExtStyle { P = 12f, Gap = 6f });

                // Complete button
                list.Row(r =>
                {
                    r.Button("ob_save", "Save Preferences & Start RelayChat", () =>
                    {
                        Settings.CompleteSetup(
                            _draftPolicy,
                            _draftPublicRoom,
                            _draftPublicNotifs,
                            _draftPrivateNotifs,
                            _draftPrivateHudIcon,
                            _draftPublicHudIcon,
                            _draftPrivateSound,
                            _draftPublicSound,
                            _draftSoundVolume,
                            _draftRelayUrl);
                        SyncDraftFromSettings();
                        if (!Settings.IsValidRelayUrl(Settings.RelayUrl))
                            LumenicApi.ShowToast("Saved. Check the custom server address in Settings.", 3.5f);
                        else
                            LumenicApi.ShowToast("RelayChat setup saved", 2.5f);
                        RefreshAll();
                    }, icon: "check_circle", variant: "accent", disabled: !_draftAgreed, style: new ExtStyle { Grow = 1f, H = 38f });
                }, new ExtStyle { Pt = 4f });
            }, new ExtStyle { Grow = 1f, Gap = 8f });
        }

        private void BuildActiveRoomPanel(UiBuilder ui, ChatServiceSnapshot snap, RoomSnapshot room, ExtSurface surface)
        {
            string rid = room.RoomId;
            int otherPeople = Math.Max(0, room.PeerCount - 1);
            bool privateRoomAlone = !room.IsPublic && otherPeople == 0;
            _service.SetChatViewVisible(isMainMenu: surface == ExtSurface.MainMenu, visible: true);
            if (room.UnreadCount > 0)
            {
                _service.ClearRoomUnreadSilent(rid);
                SyncHudBadges();
            }

            // Room header
            ui.Card(card =>
            {
                card.Row(r =>
                {
                    r.Icon(room.IsPublic ? "public" : (room.IsGroup ? "groups" : "lock"),
                        size: 16f, fg: room.IsPublic ? "amber" : "emerald");
                    r.Col(c =>
                    {
                        c.Row(top =>
                        {
                            top.Text(room.Title, size: 12.5f, weight: "bold", ellipsis: true);
                            top.Badge(room.IsPublic ? "Public" : "Private",
                                fg: room.IsPublic ? "amber" : "emerald");
                            top.Badge(
                                privateRoomAlone
                                    ? "Only you"
                                    : $"{otherPeople} {(otherPeople == 1 ? "person" : "people")} online",
                                fg: privateRoomAlone ? "amber" : (room.IsConnected ? "accent" : "red"));
                        }, new ExtStyle { Align = "center", Gap = 6f });
                    }, new ExtStyle { Grow = 1f });

                    if (!room.IsPublic)
                    {
                        r.IconButton($"copy_{rid}", "content_copy", () =>
                        {
                            GUIUtility.systemCopyBuffer = "RC1:" + room.RoomCode;
                            LumenicApi.ShowToast("Room code copied", 2.5f);
                        }, tooltip: "Copy room code");

                        r.IconButton($"invite_{rid}", "person_add", () => OpenInviteModal(room, surface),
                            tooltip: "Invite someone");
                    }

                    r.IconButton($"clear_{rid}", "cleaning_services", () => _service.ClearRoomMessages(rid),
                        tooltip: "Clear this screen");

                    if (!room.IsPublic)
                    {
                        r.IconButton($"leave_{rid}", "logout", () =>
                        {
                            _composerByRoom.Remove(rid);
                            _service.LeaveRoom(rid);
                        }, variant: "danger", tooltip: "Leave chat");
                    }
                }, new ExtStyle { Align = "center", Gap = 6f });
            }, new ExtStyle { Px = 10f, Py = 6f });

            if (privateRoomAlone)
            {
                ui.Row(waiting =>
                {
                    waiting.Icon("hourglass_top", size: 15f, fg: "amber");
                    waiting.Text("Waiting for someone else to join before you can send messages.",
                        size: 10.5f,
                        fg: "amber",
                        style: new ExtStyle { Grow = 1f });
                }, new ExtStyle
                {
                    Align = "center",
                    Gap = 7f,
                    Px = 9f,
                    Py = 6f,
                    Bg = "#352814EE",
                    BorderColor = "amber",
                    BorderW = 1f,
                    Radius = 6f
                });
            }

            // Message feed (compact inline rows so 10+ messages fit in QM)
            ui.Card(feedCard =>
            {
                feedCard.Scroll($"feed_{rid}", list =>
                {
                    if (room.Messages.Count == 0)
                    {
                        list.Text("No messages yet.",
                            size: 10.5f, fg: "dim", align: "center", wrap: true, style: new ExtStyle { Py = 14f });
                    }
                    else
                    {
                        foreach (ChatMessageItem msg in room.Messages)
                        {
                            if (msg.IsSystem)
                            {
                                list.Text($"[{msg.TimeLabel}] {msg.Text}", size: 9.5f, fg: "muted", wrap: true,
                                    style: new ExtStyle { Px = 5f, Py = 1f });
                                continue;
                            }

                            list.Row(row =>
                            {
                                row.Text(msg.TimeLabel, size: 9f, fg: "dim");
                                row.Text($"{msg.Sender}:", size: 10.5f, weight: "bold", fg: msg.IsSelf ? "accent" : "primary");
                                row.Text(msg.Text, size: 11f, fg: "primary", wrap: true, style: new ExtStyle { Grow = 1f });
                            }, new ExtStyle
                            {
                                Align = "start",
                                Px = 6f,
                                Py = 3f,
                                Gap = 5f,
                                Bg = msg.IsSelf ? "accent_soft" : "card_inner",
                                Radius = 5f
                            });
                        }
                    }
                }, new ExtStyle { Grow = 1f, Gap = 2f }, hideScrollbar: true, stickToBottom: true);
            }, new ExtStyle { Grow = 1f, P = 5f });

            // Composer bar (isolated per room so private drafts never leak into Public Lounge)
            string currentDraft = _composerByRoom.TryGetValue(rid, out string d) ? d : string.Empty;
            ui.Card(bar =>
            {
                bar.Row(r =>
                {
                    r.TextInput($"composer_{rid}", currentDraft,
                        placeholder: privateRoomAlone
                            ? "Waiting for someone to join..."
                            : (room.IsPublic ? "Message Public Lounge..." : "Message..."),
                        onChange: s => _composerByRoom[rid] = s ?? string.Empty,
                        onSubmit: s => SubmitComposer(rid, s),
                        maxLen: 500,
                        disabled: privateRoomAlone,
                        style: new ExtStyle { Grow = 1f });

                    r.Button($"send_{rid}", "Send", () => SubmitComposer(rid, _composerByRoom.TryGetValue(rid, out string cur) ? cur : string.Empty),
                        icon: "send", variant: "accent", disabled: privateRoomAlone);
                }, new ExtStyle { Align = "center", Gap = 6f });
            }, new ExtStyle { Px = 6f, Py = 5f });
        }

        private void BuildPeopleAndRequestsView(UiBuilder ui, ChatServiceSnapshot snap, ExtSurface surface)
        {
            ui.Card(panel =>
            {
                panel.Scroll("qm_people_scroll", list =>
                {
                // Incoming Requests
                if (snap.IncomingRequests.Count > 0)
                {
                    list.Text($"INCOMING CHAT REQUESTS ({snap.IncomingRequests.Count})", size: 10.5f, weight: "bold", fg: "amber");
                    foreach (IncomingChatRequest req in snap.IncomingRequests)
                    {
                        string reqId = req.ReqId;
                        list.Card(c =>
                        {
                            c.Row(r =>
                            {
                                r.Icon(req.IsGroup ? "groups" : "mail", size: 16f, fg: "amber");
                                r.Col(col =>
                                {
                                    col.Text(req.FromName, size: 12f, weight: "bold");
                                    col.Text(req.IsGroup ? $"Group invite: {req.RoomTitle}" : "Wants to chat with you",
                                        size: 10.5f, fg: "muted");
                                }, new ExtStyle { Grow = 1f, Gap = 1f });

                                r.Button($"acc_{reqId}", "Accept", () =>
                                {
                                    _service.AcceptRequest(reqId);
                                    _qmSubTab = 0;
                                }, variant: "emerald");

                                r.Button($"dec_{reqId}", "Decline", () => _service.DeclineRequest(reqId),
                                    variant: "danger");
                            }, new ExtStyle { Align = "center", Gap = 6f });
                        }, new ExtStyle { Px = 10f, Py = 8f });
                    }
                }

                // Online Users
                list.Text($"PEOPLE ONLINE ({snap.OnlinePeers.Count})", size: 10.5f, weight: "bold", fg: "muted");
                if (snap.OnlinePeers.Count == 0)
                {
                    list.Card(c => c.Text("No other RelayChat users are online right now.",
                        size: 11f, fg: "muted", wrap: true), new ExtStyle { P = 10f });
                }
                else
                {
                    foreach (OnlinePeer peer in snap.OnlinePeers)
                    {
                        string hash = peer.UserHash;
                        bool canRequest = CanRequestPeer(peer, out string disabledReason);
                        list.Row(r =>
                        {
                            r.Icon("person", size: 16f, fg: peer.IsBlocked ? "red" : (peer.IsFriend ? "emerald" : "muted"));
                            r.Text(peer.Name, size: 12f, weight: "semibold", ellipsis: true, style: new ExtStyle { Grow = 1f });
                            if (peer.IsBlocked)
                                r.Badge("Blocked", fg: "red");
                            else if (peer.IsFriend)
                                r.Badge("Friend", fg: "emerald");
                            r.Button($"req_{hash}", canRequest ? "Request Chat" : disabledReason, () =>
                            {
                                if (_service.SendChatRequestToPeer(hash, null, out string err))
                                {
                                    _qmSubTab = 0;
                                    LumenicApi.ShowToast($"Chat request sent to {peer.Name}", 2.5f);
                                }
                                else if (!string.IsNullOrEmpty(err))
                                {
                                    LumenicApi.ShowToast(err, 2.5f);
                                }
                            }, icon: "send", variant: "accent", disabled: !canRequest);

                            r.IconButton($"blk_{hash}", peer.IsBlocked ? "check_circle" : "block", () =>
                            {
                                bool nowBlocked = _service.ToggleBlockUser(hash);
                                LumenicApi.ShowToast(nowBlocked ? $"Blocked {peer.Name}" : $"Unblocked {peer.Name}", 2f);
                            }, variant: peer.IsBlocked ? "default" : "danger", tooltip: peer.IsBlocked ? "Unblock User" : "Block & Mute User");
                        }, new ExtStyle { Align = "center", Gap = 6f, Px = 10f, Py = 6f, Bg = "card_inner", Radius = 6f });
                    }
                }

                // Manual Room Code / Group Creation
                list.Divider();
                list.Text("START OR JOIN A CHAT", size: 10.5f, weight: "bold", fg: "muted");
                list.Card(c =>
                {
                    c.Row(r =>
                    {
                        r.Button("mk_priv", "New Private Room", () =>
                        {
                            _service.CreatePrivateRoom("Private Room", isGroup: false);
                            _qmSubTab = 0;
                        }, icon: "lock", variant: "accent", style: new ExtStyle { Grow = 1f });

                        r.Button("mk_grp", "New Group Chat", () =>
                        {
                            _service.CreatePrivateRoom("Group Chat", isGroup: true);
                            _qmSubTab = 0;
                        }, icon: "groups", style: new ExtStyle { Grow = 1f });
                    }, new ExtStyle { Gap = 6f });

                    c.Row(r =>
                    {
                        r.TextInput("join_code_in", _joinCodeInput, placeholder: "Paste room code...",
                            onChange: s => _joinCodeInput = s,
                            onSubmit: s => JoinCodeAndSwitch(s),
                            style: new ExtStyle { Grow = 1f });
                        r.Button("join_code_btn", "Join", () => JoinCodeAndSwitch(_joinCodeInput), icon: "login");
                        r.IconButton("join_paste_btn", "content_paste", () => PasteAndJoinCode(), tooltip: "Paste from Clipboard");
                    }, new ExtStyle { Align = "center", Gap = 6f });
                }, new ExtStyle { P = 10f, Gap = 8f });
                }, new ExtStyle { Grow = 1f, Gap = 6f });
            }, new ExtStyle { Grow = 1f, P = 10f });
        }

        private void BuildSettingsView(UiBuilder ui, ExtSurface surface)
        {
            ui.Scroll($"settings_scroll_{surface}", list =>
            {
                list.Card(c =>
                {
                    c.Text("Incoming Chat Requests", size: 12f, weight: "bold");
                    c.Text("Choose who can start a conversation with you.", size: 10.5f, fg: "muted", wrap: true);
                    c.Tabs("set_policy", PolicyLabels, (int)Settings.RequestPolicy, idx =>
                    {
                        Settings.SetRequestPolicy((ChatRequestPolicy)idx);
                        RefreshAll();
                    });
                }, new ExtStyle { P = 10f, Gap = 6f });

                list.Card(c =>
                {
                    c.Text("Public Room, HUD Icons & Sounds", size: 12f, weight: "bold");
                    c.Toggle("set_pub_join", "Join the Public Lounge",
                        Settings.JoinPublicRoom, v =>
                        {
                            Settings.SetJoinPublicRoom(v);
                            if (!v)
                            {
                                if (Settings.PublicNotifications) Settings.SetPublicNotifications(false);
                                if (Settings.PublicHudIcon) Settings.SetPublicHudIcon(false);
                                if (Settings.PublicSound) Settings.SetPublicSound(false);
                            }
                        }, icon: "public");

                    c.Divider();
                    c.Text("Private chats", size: 10.5f, weight: "semibold", fg: "accent");
                    c.Toggle("set_priv_notif", "Show private chat notifications",
                        Settings.PrivateNotifications, v => Settings.SetPrivateNotifications(v), icon: "notifications_active");
                    c.Toggle("set_priv_hud", "Show unread private chats in the HUD",
                        Settings.PrivateHudIcon, v => Settings.SetPrivateHudIcon(v), icon: "lock");
                    c.Toggle("set_priv_snd", "Play a sound for private chats",
                        Settings.PrivateSound, v => Settings.SetPrivateSound(v), icon: "volume_up");

                    c.Divider();
                    c.Text("Public Lounge", size: 10.5f, weight: "semibold", fg: "amber");
                    c.Toggle("set_pub_notif", "Show Public Lounge notifications",
                        Settings.PublicNotifications, v => Settings.SetPublicNotifications(v),
                        icon: Settings.PublicNotifications ? "notifications_active" : "notifications_off",
                        disabled: !Settings.JoinPublicRoom);
                    c.Toggle("set_pub_hud", "Show unread Public Lounge chats in the HUD",
                        Settings.PublicHudIcon, v => Settings.SetPublicHudIcon(v),
                        icon: "public",
                        disabled: !Settings.JoinPublicRoom);
                    c.Toggle("set_pub_snd", "Play a sound for Public Lounge messages",
                        Settings.PublicSound, v => Settings.SetPublicSound(v),
                        icon: "volume_down",
                        disabled: !Settings.JoinPublicRoom);

                    c.Divider();
                    c.Slider("set_snd_vol", $"Chime Volume ({Mathf.RoundToInt(Settings.SoundVolume * 100f)}%)",
                        Settings.SoundVolume, 0.05f, 1.0f,
                        v => Settings.SetSoundVolume(v), step: 0.05f);
                    c.Row(r =>
                    {
                        r.Button("set_test_priv", "Test Private", () => _audio?.Request(NotificationSoundKind.PrivateMessage, Settings.SoundVolume, bypassCooldown: true), icon: "play_arrow", size: 10f);
                        r.Button("set_test_glob", "Test Public", () => _audio?.Request(NotificationSoundKind.GlobalMessage, Settings.SoundVolume, bypassCooldown: true), icon: "play_arrow", size: 10f);
                        r.Button("set_test_inv", "Test Invite", () => _audio?.Request(NotificationSoundKind.Invite, Settings.SoundVolume, bypassCooldown: true), icon: "play_arrow", size: 10f);
                    }, new ExtStyle { Gap = 6f });

                    c.Divider();
                    c.Toggle("set_pad", "Extra message privacy",
                        Settings.PadMessages, v => Settings.SetPadMessages(v), icon: "security");
                }, new ExtStyle { P = 10f, Gap = 6f });

                list.Card(c =>
                {
                    c.Text("Connection & Display Name", size: 12f, weight: "bold");
                    c.Row(r =>
                    {
                        r.TextInput("set_url", _settingsUrlInput, placeholder: Settings.DefaultRelayUrl,
                            onChange: s => _settingsUrlInput = s,
                            onSubmit: s => { Settings.SetRelayUrl(s); _settingsUrlInput = Settings.RelayUrl; LumenicApi.ShowToast("Server updated", 2f); },
                            style: new ExtStyle { Grow = 1f });
                        r.Button("set_url_save", "Save URL", () =>
                        {
                            Settings.SetRelayUrl(_settingsUrlInput);
                            _settingsUrlInput = Settings.RelayUrl;
                            LumenicApi.ShowToast("Server updated", 2f);
                        }, variant: "accent");
                    }, new ExtStyle { Align = "center", Gap = 6f });

                    c.Row(r =>
                    {
                        r.TextInput("set_name", _settingsNameInput, placeholder: "Display name override (blank = CVR name)",
                            onChange: s => _settingsNameInput = s,
                            onSubmit: s => { Settings.SetDisplayNameOverride(s); _settingsNameInput = Settings.DisplayNameOverride; LumenicApi.ShowToast("Display name saved", 2f); },
                            maxLen: 28,
                            style: new ExtStyle { Grow = 1f });
                        r.Button("set_name_save", "Save Name", () =>
                        {
                            Settings.SetDisplayNameOverride(_settingsNameInput);
                            _settingsNameInput = Settings.DisplayNameOverride;
                            LumenicApi.ShowToast("Display name saved", 2f);
                        });
                    }, new ExtStyle { Align = "center", Gap = 6f });

                    int blockedCount = _service.GetSnapshot().BlockedCount;
                    if (blockedCount > 0)
                    {
                        c.Button("set_unblock_all", $"Clear Blocked Users ({blockedCount})", () =>
                        {
                            _service.ClearBlockedUsers();
                            LumenicApi.ShowToast("Cleared all blocked users", 2f);
                        }, icon: "person_check", variant: "danger");
                    }
                }, new ExtStyle { P = 10f, Gap = 8f });
            }, new ExtStyle { Grow = 1f, Gap = 8f });
        }

        private void OpenInviteModal(RoomSnapshot room, ExtSurface surface)
        {
            string rid = room.RoomId;
            LumenicApi.OpenModal(surface, ModId, new ExtModalOptions
            {
                Id = "invite_modal",
                Title = $"Invite to {room.Title}",
                Width = 420f
            }, ui =>
            {
                ChatServiceSnapshot liveSnap = _service.GetSnapshot();
                ui.Text("Choose someone online to invite to this chat:", size: 11f, fg: "muted", wrap: true);
                if (liveSnap.OnlinePeers.Count == 0)
                {
                    ui.Text("No other RelayChat users are online right now.", size: 11f, fg: "dim");
                }
                else
                {
                    ui.Scroll("inv_list", list =>
                    {
                        foreach (OnlinePeer peer in liveSnap.OnlinePeers)
                        {
                            string hash = peer.UserHash;
                            bool canRequest = CanRequestPeer(peer, out string disabledReason);
                            list.Row(r =>
                            {
                                r.Text(peer.Name, size: 11.5f, weight: "semibold", ellipsis: true, style: new ExtStyle { Grow = 1f });
                                if (peer.IsFriend)
                                    r.Badge("Friend", fg: "emerald");
                                r.Button($"inv_btn_{hash}", canRequest ? "Invite" : disabledReason, () =>
                                {
                                    if (_service.SendChatRequestToPeer(hash, rid, out string err))
                                    {
                                        LumenicApi.ShowToast($"Group invite sent to {peer.Name}", 2.5f);
                                        LumenicApi.CloseModal(surface);
                                    }
                                    else if (!string.IsNullOrEmpty(err))
                                    {
                                        LumenicApi.ShowToast(err, 2.5f);
                                    }
                                }, variant: "accent", disabled: !canRequest);
                            }, new ExtStyle { Align = "center", Gap = 6f, Px = 8f, Py = 5f, Bg = "card_inner", Radius = 6f });
                        }
                    }, new ExtStyle { MaxH = 260f, Gap = 5f });
                }

                ui.Row(r =>
                {
                    r.Button("inv_close", "Close", () => LumenicApi.CloseModal(surface));
                }, new ExtStyle { Justify = "end", Pt = 6f });
            });
        }

        private static bool CanRequestPeer(OnlinePeer peer, out string disabledReason)
        {
            if (peer.IsBlocked)
            {
                disabledReason = "Blocked";
                return false;
            }

            if (peer.AcceptFrom == "none")
            {
                disabledReason = "DMs Off";
                return false;
            }

            if (peer.AcceptFrom == "friends" && !peer.IsFriend)
            {
                disabledReason = "Friends Only";
                return false;
            }

            disabledReason = null;
            return true;
        }

        private void SubmitComposer(string roomId, string text)
        {
            if (string.IsNullOrWhiteSpace(text))
                return;
            RoomSnapshot room = _service.GetSnapshot().Rooms
                .FirstOrDefault(r => string.Equals(r.RoomId, roomId, StringComparison.Ordinal));
            if (room != null && !room.IsPublic && room.PeerCount <= 1)
            {
                LumenicApi.ShowToast("No one else is in this chat yet.", 2.5f);
                return;
            }
            _service.SendMessage(roomId, text);
            _composerByRoom[roomId] = string.Empty;
            RefreshAll();
        }

        private void PasteAndJoinCode()
        {
            string clip = GUIUtility.systemCopyBuffer;
            JoinCodeAndSwitch(clip);
        }

        private void JoinCodeAndSwitch(string code)
        {
            if (_service.TryJoinByRoomCode(code, null, out string err))
            {
                _joinCodeInput = string.Empty;
                _qmSubTab = 0;
                LumenicApi.ShowToast("Joined room", 2.5f);
                RefreshAll();
            }
            else if (!string.IsNullOrEmpty(err))
            {
                LumenicApi.ShowToast(err, 2.5f);
            }
        }

        public void Dispose()
        {
            if (_disposed)
                return;
            _disposed = true;

            _service.OnStateChanged -= RefreshAll;
            _service.OnToastRequested -= HandleToast;
            _service.OnHudNotificationRequested -= HandleHudNotification;
            _service.OnSoundRequested -= HandleSound;

            try { LumenicApi.UnregisterMod(ModId); } catch { }
            _qmTab = null;
            _mmTab = null;
            _qmNotifSlot = null;
        }
    }
}
