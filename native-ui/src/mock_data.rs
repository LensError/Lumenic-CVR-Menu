//! Realistic mock host data shared by the internal preview example and the layout audit tests.

use crate::state::{
    ActiveWorldItem, ActivityFeedItem, AvatarSettingEntry, AvatarSettingsSnapshot,
    ContentBrowserSnapshot, ContentCardItem, ContentCategoryItem, ContentDetailSnapshot,
    ContentListSnapshot, CvrSettingItem, CvrSettingsSnapshot, FriendEntryItem, GroupDetailSnapshot,
    GroupMemberItem, HostStateSnapshot, InstanceMemberItem, InstancePlayerItem, LegalBlockDto,
    LegalDocDto, MediaSnapshot, NotificationButton, NotificationItem, OnlineFriendItem,
    PinnedContentItem, RecentUserEntryItem, SocialSnapshot, UiLibCategory, UiLibDetailBlock,
    UiLibElement, UiLibPageSnapshot, UiLibSnapshot, UiLibTab, UixCategorySnapshot,
    UixCustomControlSnapshot, UixEntrySnapshot, UserBadgeItem, UserContentBucket, UserContentItem,
    UserDetailSnapshot, UserGroupItem, WorldInstanceItem,
};

pub fn build_mock_host() -> HostStateSnapshot {
    let worlds = vec![
        ContentCardItem {
            id: String::from("w-1"),
            name: String::from("Obsidian Loft"),
            image_key: String::new(),
            player_count: 14,
        },
        ContentCardItem {
            id: String::from("w-2"),
            name: String::from("Rainy Rooftop"),
            image_key: String::new(),
            player_count: 9,
        },
        ContentCardItem {
            id: String::from("w-3"),
            name: String::from("Neon Arcade"),
            image_key: String::new(),
            player_count: 22,
        },
        ContentCardItem {
            id: String::from("w-4"),
            name: String::from("Quiet Library"),
            image_key: String::new(),
            player_count: 4,
        },
        ContentCardItem {
            id: String::from("w-5"),
            name: String::from("Orbital Station 04"),
            image_key: String::new(),
            player_count: 11,
        },
        ContentCardItem {
            id: String::from("w-6"),
            name: String::from("Alpine Cabin"),
            image_key: String::new(),
            player_count: 7,
        },
    ];

    let avatars = vec![
        ContentCardItem {
            id: String::from("a-1"),
            name: String::from("Slate Runner v2"),
            image_key: String::new(),
            player_count: 0,
        },
        ContentCardItem {
            id: String::from("a-2"),
            name: String::from("Kestrel Synth"),
            image_key: String::new(),
            player_count: 0,
        },
        ContentCardItem {
            id: String::from("a-3"),
            name: String::from("Mono Hooded"),
            image_key: String::new(),
            player_count: 0,
        },
        ContentCardItem {
            id: String::from("a-4"),
            name: String::from("Vespera"),
            image_key: String::new(),
            player_count: 0,
        },
    ];

    let props = vec![
        ContentCardItem {
            id: String::from("p-1"),
            name: String::from("Portable Mirror"),
            image_key: String::new(),
            player_count: 0,
        },
        ContentCardItem {
            id: String::from("p-2"),
            name: String::from("Laser Pointer"),
            image_key: String::new(),
            player_count: 0,
        },
        ContentCardItem {
            id: String::from("p-3"),
            name: String::from("Acoustic Guitar"),
            image_key: String::new(),
            player_count: 0,
        },
        ContentCardItem {
            id: String::from("p-4"),
            name: String::from("Desk Lamp"),
            image_key: String::new(),
            player_count: 0,
        },
    ];

    let mut host = HostStateSnapshot {
        is_vr: false,
        user_id: String::from("usr-local"),
        username: String::from("LensError"),
        user_rank: String::from("Legend"),
        cvr_version: String::from("2026r183"),
        cvr_branch: String::from("Live"),
        world_name: String::from("Obsidian Loft"),
        clock_text: String::from("18:24"),
        date_text: String::from("2026-12-21"),
        fps: 120,
        game_ping: 24,
        voice_ping: 18,
        flight_allowed: true,
        fbt_available: true,
        audio: crate::state::AudioMix {
            levels: [85, 90, 40, 55, 60, 65],
            focus_mode: true,
            ..Default::default()
        },
        colorize_menu: false,
        player_color_presets: vec![
            ("Amethyst", (168, 85, 247), (56, 189, 248)),
            ("Ember", (239, 68, 68), (251, 191, 36)),
            ("Mint", (52, 211, 153), (96, 165, 250)),
            ("Rose", (244, 114, 182), (167, 139, 250)),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (name, c1, c2))| crate::state::PlayerColorPresetItem {
            id: i as i32,
            name: String::from(name),
            r1: c1.0,
            g1: c1.1,
            b1: c1.2,
            r2: c2.0,
            g2: c2.1,
            b2: c2.2,
        })
        .collect(),
        player_color_swatches: (0..22)
            .map(|i| crate::state::PlayerColorSwatchItem {
                id: i,
                name: format!("Swatch {i}"),
                r: (i * 11) as u8,
                g: (255 - i * 9) as u8,
                b: (40 + i * 8) as u8,
            })
            .collect(),
        accent_r: 168,
        accent_g: 85,
        accent_b: 247,
        accent2_r: 56,
        accent2_g: 189,
        accent2_b: 248,
        featured_badge: String::from("Early Supporter"),
        featured_group: String::from("Lumenic Testers"),
        instance_name: String::from("Obsidian Loft #4821"),
        instance_privacy: String::from("Friends+"),
        instance_owner: String::from("LensError"),
        instance_max_props: 20,
        gs_version: String::from("GS-4.12"),
        instance_uptime_mins: 42,
        instance_players: 14,
        notifications: vec![NotificationItem {
            id: String::from("notif-1"),
            title: String::from("Invite from Kestrel"),
            body: String::from("Join Rainy Rooftop #1042 (Friends+)"),
            category: String::from("Invite"),
            buttons: vec![
                NotificationButton {
                    id: String::from("accept-1"),
                    text: String::from("Accept"),
                    is_accept: true,
                    is_decline: false,
                },
                NotificationButton {
                    id: String::from("decline-1"),
                    text: String::from("Decline"),
                    is_accept: false,
                    is_decline: true,
                },
            ],
        }],
        online_friends: vec![
            OnlineFriendItem {
                id: String::from("u-1"),
                name: String::from("Kestrel"),
                world_name: String::from("Rainy Rooftop"),
                status: String::from("In Instance"),
                image_key: String::from("mock:pfp:0"),
            },
            OnlineFriendItem {
                id: String::from("u-2"),
                name: String::from("Maren"),
                world_name: String::from("Obsidian Loft"),
                status: String::from("Here"),
                image_key: String::from("mock:pfp:1"),
            },
            OnlineFriendItem {
                id: String::from("u-3"),
                name: String::from("Taro"),
                world_name: String::from("Neon Arcade"),
                status: String::from("In Instance"),
                image_key: String::new(),
            },
        ],
        active_worlds: vec![
            ActiveWorldItem {
                id: String::from("w-3"),
                name: String::from("Neon Arcade"),
                player_count: 22,
                region: String::from("EU"),
                image_key: String::from("mock:world:0"),
            },
            ActiveWorldItem {
                id: String::from("w-1"),
                name: String::from("Obsidian Loft"),
                player_count: 14,
                region: String::from("EU"),
                image_key: String::from("mock:world:1"),
            },
            ActiveWorldItem {
                id: String::from("w-5"),
                name: String::from("Orbital Station 04"),
                player_count: 11,
                region: String::from("US"),
                image_key: String::new(),
            },
        ],
        activity_feed: vec![
            ActivityFeedItem {
                id: String::from("act-1"),
                title: String::from("Joined Obsidian Loft #4821"),
                detail: String::from("Friends+ (EU)"),
                time_text: String::from("42m ago"),
                kind: String::from("instance"),
            },
            ActivityFeedItem {
                id: String::from("act-2"),
                title: String::from("Kestrel came online"),
                detail: String::from("Rainy Rooftop"),
                time_text: String::from("12m ago"),
                kind: String::from("friend"),
            },
        ],
        media: MediaSnapshot {
            supported: true,
            has_session: true,
            title: String::from("Midnight City"),
            artist: String::from("M83"),
            album: String::from("Hurry Up, We're Dreaming"),
            source: String::from("Spotify"),
            playback_state: String::from("Playing"),
            ..Default::default()
        },
        uilib: UiLibSnapshot {
            tabs: vec![
                UiLibTab {
                    id: String::from("home"),
                    label: String::from("Home"),
                    mod_name: String::from("Core"),
                    active: true,
                    kind: String::from("home"),
                    ..Default::default()
                },
                UiLibTab {
                    id: String::from("players"),
                    label: String::from("Players"),
                    mod_name: String::from("Core"),
                    kind: String::from("players"),
                    ..Default::default()
                },
                UiLibTab {
                    id: String::from("props"),
                    label: String::from("Props"),
                    mod_name: String::from("Core"),
                    kind: String::from("props"),
                    ..Default::default()
                },
                UiLibTab {
                    id: String::from("toolbox"),
                    label: String::from("ToolBox"),
                    mod_name: String::from("CVR"),
                    kind: String::from("toolbox"),
                    ..Default::default()
                },
                UiLibTab {
                    id: String::from(crate::quick_audio::AUDIO_TAB_ID),
                    label: String::from("Audio"),
                    mod_name: String::from("Audio"),
                    kind: String::from("audio"),
                    ..Default::default()
                },
                UiLibTab {
                    id: String::from("mod:lumenic"),
                    label: String::from("LensErrorsMods"),
                    mod_name: String::from("LumenicMenu"),
                    kind: String::from("mod"),
                    ..Default::default()
                },
                UiLibTab {
                    id: String::from("mod:bettersit"),
                    label: String::from("BetterSit"),
                    mod_name: String::from("BetterSit"),
                    kind: String::from("mod"),
                    ..Default::default()
                },
                UiLibTab {
                    id: String::from("mod:worldtools"),
                    label: String::from("World Tools"),
                    mod_name: String::from("WorldTools"),
                    kind: String::from("mod"),
                    ..Default::default()
                },
                UiLibTab {
                    id: String::from("mod:avatarmotion"),
                    label: String::from("Avatar Motion Extras"),
                    mod_name: String::from("AvatarMotion"),
                    kind: String::from("mod"),
                    ..Default::default()
                },
            ],
            ..Default::default()
        },
        uix_available: true,
        uix_categories: vec![UixCategorySnapshot {
            id: String::from("LumenicMenu"),
            display_name: String::from("LumenicMenu"),
            entries: vec![
                UixEntrySnapshot {
                    id: String::from("EnableMainMenu"),
                    display_name: String::from("Enable Main Menu"),
                    description: String::from("Use Lumenic for the Main Menu"),
                    kind: String::from("bool"),
                    bool_val: true,
                    ..Default::default()
                },
                UixEntrySnapshot {
                    id: String::from("EnableQuickMenu"),
                    display_name: String::from("Enable Quick Menu"),
                    description: String::from("Use Lumenic for the Quick Menu"),
                    kind: String::from("bool"),
                    bool_val: true,
                    ..Default::default()
                },
                UixEntrySnapshot {
                    id: String::from("MaxRefreshHz"),
                    display_name: String::from("Max Refresh Hz"),
                    description: String::from("Offscreen UI frame rate cap"),
                    kind: String::from("slider"),
                    num_val: 60.0,
                    min_val: 15.0,
                    max_val: 144.0,
                    snap_val: 1.0,
                    is_int: true,
                    ..Default::default()
                },
                UixEntrySnapshot {
                    id: String::from("UiSoundPack"),
                    display_name: String::from("UI Sound Pack"),
                    description: String::from("Click audio feedback style"),
                    kind: String::from("enum"),
                    enum_options: vec![
                        String::from("Glass"),
                        String::from("Click"),
                        String::from("None"),
                    ],
                    enum_index: 0,
                    ..Default::default()
                },
            ],
            custom_controls: vec![UixCustomControlSnapshot {
                global_id: 1,
                kind: String::from("label"),
                text: String::from("Mock UIExpansionKit reflection bridge"),
                bool_val: false,
            }],
            ..Default::default()
        }],
        content: ContentBrowserSnapshot {
            categories_loaded: true,
            pinned_items: vec![
                PinnedContentItem {
                    kind: String::from("avatar"),
                    id: String::from("a-1"),
                    name: String::from("Slate Runner v2"),
                    image_key: String::new(),
                },
                PinnedContentItem {
                    kind: String::from("world"),
                    id: String::from("w-1"),
                    name: String::from("Obsidian Loft"),
                    image_key: String::new(),
                },
                PinnedContentItem {
                    kind: String::from("prop"),
                    id: String::from("p-1"),
                    name: String::from("Portable Mirror"),
                    image_key: String::new(),
                },
                PinnedContentItem {
                    kind: String::from("world"),
                    id: String::from("w-3"),
                    name: String::from("Neon Arcade"),
                    image_key: String::new(),
                },
            ],
            world_categories: vec![
                ContentCategoryItem {
                    key: String::from("active"),
                    name: String::from("Active"),
                    is_system: true,
                    is_recent: false,
                },
                ContentCategoryItem {
                    key: String::from("recent"),
                    name: String::from("Recently Visited"),
                    is_system: true,
                    is_recent: true,
                },
            ],
            avatar_categories: vec![ContentCategoryItem {
                key: String::from("mine"),
                name: String::from("My Avatars"),
                is_system: true,
                is_recent: false,
            }],
            prop_categories: vec![ContentCategoryItem {
                key: String::from("mine"),
                name: String::from("My Props"),
                is_system: true,
                is_recent: false,
            }],
            worlds: ContentListSnapshot {
                category_key: String::from("active"),
                is_system: true,
                page: 1,
                total_pages: 1,
                loaded_once: true,
                items: worlds.clone(),
                ..Default::default()
            },
            avatars: ContentListSnapshot {
                category_key: String::from("mine"),
                is_system: true,
                page: 1,
                total_pages: 1,
                loaded_once: true,
                items: avatars.clone(),
                ..Default::default()
            },
            props: ContentListSnapshot {
                category_key: String::from("mine"),
                is_system: true,
                page: 1,
                total_pages: 1,
                loaded_once: true,
                items: props.clone(),
                ..Default::default()
            },
            discover_worlds: worlds.into_iter().take(3).collect(),
            discover_avatars: avatars.into_iter().take(3).collect(),
            discover_props: props.into_iter().take(3).collect(),
            discover_loaded: true,
            ..Default::default()
        },
        social: SocialSnapshot {
            friends: vec![
                FriendEntryItem {
                    id: String::from("u-1"),
                    name: String::from("Kestrel"),
                    image_key: String::from("mock:pfp:0"),
                    is_online: true,
                    is_connected: true,
                    instance_id: String::from("inst-9"),
                    instance_name: String::from("Rainy Rooftop #1042"),
                    instance_privacy: String::from("Friends"),
                },
                FriendEntryItem {
                    id: String::from("u-2"),
                    name: String::from("Maren"),
                    image_key: String::from("mock:pfp:1"),
                    is_online: true,
                    is_connected: true,
                    instance_id: String::from("inst-1"),
                    instance_name: String::from("Obsidian Loft #4821"),
                    instance_privacy: String::from("Public"),
                },
                FriendEntryItem {
                    id: String::from("u-3"),
                    name: String::from("Taro"),
                    is_online: true,
                    is_connected: true,
                    instance_id: String::from("inst-4"),
                    instance_name: String::from("Neon Arcade #331"),
                    ..Default::default()
                },
                FriendEntryItem {
                    id: String::from("u-5"),
                    name: String::from("ExtremelyLongUsernameHere"),
                    image_key: String::from("mock:pfp:2"),
                    is_online: true,
                    is_connected: true,
                    ..Default::default()
                },
                FriendEntryItem {
                    id: String::from("u-4"),
                    name: String::from("Nori"),
                    image_key: String::from("mock:pfp:3"),
                    is_online: false,
                    is_connected: false,
                    ..Default::default()
                },
                FriendEntryItem {
                    id: String::from("u-6"),
                    name: String::from("Sora"),
                    is_online: true,
                    ..Default::default()
                },
            ],
            recent_users: vec![
                RecentUserEntryItem {
                    id: String::from("r-1"),
                    name: String::from("Pixel"),
                    image_key: String::from("mock:pfp:2"),
                    rank: String::from("Community Guide"),
                    world_name: String::from("Obsidian Loft"),
                    instance_name: String::from("Obsidian Loft #4821"),
                    instance_privacy: String::from("Public"),
                    last_seen_text: String::from("12 min ago"),
                    ..Default::default()
                },
                RecentUserEntryItem {
                    id: String::from("r-2"),
                    name: String::from("Quill"),
                    instance_name: String::new(),
                    last_seen_text: String::from("Yesterday"),
                    ..Default::default()
                },
            ],
            instance_players: vec![
                InstancePlayerItem {
                    id: String::from("usr-local"),
                    name: String::from("LensError"),
                    rank: String::from("Legend"),
                    is_local: true,
                    ..Default::default()
                },
                InstancePlayerItem {
                    id: String::from("u-2"),
                    name: String::from("Maren"),
                    rank: String::from("Community Guide"),
                    is_friend: true,
                    ..Default::default()
                },
                InstancePlayerItem {
                    id: String::from("u-5"),
                    name: String::from("Sora"),
                    rank: String::from("User"),
                    ..Default::default()
                },
            ],
            my_groups: vec![UserGroupItem {
                id: String::from("grp-1"),
                name: String::from("Lumenic Testers"),
                tag: String::from("LMN"),
                member_count: 48,
                is_owner: true,
                is_featured: true,
                ..Default::default()
            }],
            ..Default::default()
        },
        cvr_settings: CvrSettingsSnapshot {
            items: vec![
                CvrSettingItem {
                    key: String::from("GraphicsFramerateCap"),
                    label: String::from("Framerate Cap"),
                    tooltip: String::from("Maximum desktop frame rate"),
                    category: String::from("graphics"),
                    group: String::from("Rendering"),
                    kind: String::from("int_slider"),
                    int_val: 144,
                    min_val: 30,
                    max_val: 240,
                    unit: String::from("FPS"),
                    ..Default::default()
                },
                CvrSettingItem {
                    key: String::from("GraphicsShadows"),
                    label: String::from("Dynamic Shadows"),
                    tooltip: String::from("Enable real-time world and avatar shadows"),
                    category: String::from("graphics"),
                    group: String::from("Rendering"),
                    kind: String::from("bool"),
                    bool_val: true,
                    ..Default::default()
                },
                CvrSettingItem {
                    key: String::from("AudioVoiceVolume"),
                    label: String::from("Player Voice Volume"),
                    tooltip: String::from("Incoming voice chat volume"),
                    category: String::from("audio"),
                    group: String::from("Voice"),
                    kind: String::from("int_slider"),
                    int_val: 90,
                    min_val: 0,
                    max_val: 100,
                    unit: String::from("%"),
                    ..Default::default()
                },
                CvrSettingItem {
                    key: String::from("AudioNoiseGate"),
                    label: String::from("Microphone Noise Suppression"),
                    tooltip: String::from("Filter background fan and keyboard noise"),
                    category: String::from("audio"),
                    group: String::from("Microphone"),
                    kind: String::from("bool"),
                    bool_val: true,
                    ..Default::default()
                },
                CvrSettingItem {
                    key: String::from("VrComfortTurning"),
                    label: String::from("Snap Turning"),
                    tooltip: String::from("Use discrete snap angles instead of smooth turn"),
                    category: String::from("controls"),
                    group: String::from("Locomotion"),
                    kind: String::from("bool"),
                    bool_val: false,
                    ..Default::default()
                },
                CvrSettingItem {
                    key: String::from("SafetyNameplates"),
                    label: String::from("Show Nameplates"),
                    tooltip: String::from("Display floating player nameplates"),
                    category: String::from("safety"),
                    group: String::from("HUD"),
                    kind: String::from("bool"),
                    bool_val: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        },
        avatar_settings: AvatarSettingsSnapshot {
            auto_apply: true,
            current_profile: String::from("Default"),
            avatar_height: 1.65,
            initial_height: 1.65,
            scale_min: 0.2,
            scale_max: 5.0,
            scaling_allowed: true,
            profiles: vec![String::from("Casual"), String::from("Club")],
            entries: vec![
                AvatarSettingEntry {
                    name: String::from("Jacket"),
                    param: String::from("Jacket"),
                    kind: String::from("toggle"),
                    val_x: 1.0,
                    ..Default::default()
                },
                AvatarSettingEntry {
                    name: String::from("Visor Glow"),
                    param: String::from("VisorGlow"),
                    kind: String::from("slider"),
                    val_x: 0.75,
                    min_x: 0.0,
                    max_x: 1.0,
                    ..Default::default()
                },
                AvatarSettingEntry {
                    name: String::from("Accent Hue"),
                    param: String::from("AccentHue"),
                    kind: String::from("slider"),
                    val_x: 0.52,
                    min_x: 0.0,
                    max_x: 1.0,
                    ..Default::default()
                },
                AvatarSettingEntry {
                    name: String::from("Outfits"),
                    param: String::from("Outfit"),
                    kind: String::from("dropdown"),
                    val_x: 1.0,
                    options: vec![
                        String::from("Rave Top"),
                        String::from("Rave Top Black"),
                        String::from("Knit Top"),
                        String::from("Ice Crop"),
                        String::from("Ripped Top"),
                        String::from("Neon Top"),
                        String::from("Bisque Top"),
                        String::from("Bisque Top Alt"),
                    ],
                    ..Default::default()
                },
            ],
            ..Default::default()
        },
        ..Default::default()
    };

    host.content.instance_detail = None;
    host.social.user_detail = None;
    host.social.group_detail = None;
    let _ = InstanceMemberItem::default();
    host
}

pub fn mock_content_detail(
    content: &ContentBrowserSnapshot,
    kind: &str,
    id: &str,
) -> ContentDetailSnapshot {
    let name = find_content_name(content, kind, id);
    ContentDetailSnapshot {
        kind: String::from(kind),
        id: String::from(id),
        name,
        description: String::from("Mock item preview inside the LumenicMenu internal preview."),
        author_name: String::from("LensError"),
        uploaded_at: String::from("2026-09-14"),
        updated_at: String::from("2026-11-20"),
        file_size_text: String::from("24.8 MB"),
        platforms: vec![String::from("PC"), String::from("Quest")],
        tags: vec![
            String::from("Loud Audio"),
            String::from("Long Range Audio"),
            String::from("Flashing Effects"),
        ],
        has_3d_preview: kind == "avatar",
        is_public: true,
        can_use: true,
        categories: vec![String::from("Public"), String::from("Featured")],
        instances: if kind == "world" {
            let sample_members: Vec<InstanceMemberItem> = [
                "LensError",
                "Kuro",
                "Sora_VR",
                "PixelFox",
                "ExtremelyLongUsernameExample",
                "Neko",
                "Valkyrie",
                "Driftwood_99",
                "Mochi",
                "StarlightChaser",
                "Zero",
                "LumenicTester",
            ]
            .iter()
            .enumerate()
            .map(|(i, n)| InstanceMemberItem {
                id: format!("usr-{i}"),
                name: String::from(*n),
                image_key: String::new(),
            })
            .collect();
            vec![
                WorldInstanceItem {
                    id: String::from("inst-1"),
                    name: String::from("Obsidian Loft #4821"),
                    player_count: 14,
                    max_players: 32,
                    region: String::from("EU"),
                    members: sample_members,
                },
                WorldInstanceItem {
                    id: String::from("inst-2"),
                    name: String::from("Obsidian Loft #9012"),
                    player_count: 2,
                    max_players: 24,
                    region: String::from("US"),
                    members: vec![
                        InstanceMemberItem {
                            id: String::from("usr-a"),
                            name: String::from("ModeratelyLongUsername"),
                            image_key: String::new(),
                        },
                        InstanceMemberItem {
                            id: String::from("usr-b"),
                            name: String::from("Aria"),
                            image_key: String::new(),
                        },
                    ],
                },
            ]
        } else {
            Vec::new()
        },
        ..Default::default()
    }
}

pub fn find_content_name(content: &ContentBrowserSnapshot, kind: &str, id: &str) -> String {
    let list = match kind {
        "world" => &content.worlds.items,
        "avatar" => &content.avatars.items,
        _ => &content.props.items,
    };
    list.iter()
        .find(|i| i.id == id)
        .map(|i| i.name.clone())
        .unwrap_or_else(|| id.to_string())
}

pub fn mock_uilib_mod_page(host: &HostStateSnapshot) -> UiLibPageSnapshot {
    UiLibPageSnapshot {
        id: String::from("lumenic_mod_page"),
        title: String::from("LensErrorsMods"),
        subtitle: String::from("UILib Compatibility Demo"),
        mod_name: String::from("LumenicMenu"),
        can_go_back: false,
        top_sliders: vec![UiLibElement {
            id: String::from("uilib_scale"),
            kind: String::from("slider"),
            label: String::from("Demo Overlay Opacity"),
            float_val: 0.85,
            min_val: 0.2,
            max_val: 1.0,
            default_val: 0.85,
            allow_reset: true,
            decimals: 2,
            ..Default::default()
        }],
        categories: vec![UiLibCategory {
            id: String::from("cat_demo"),
            name: String::from("UILib Elements"),
            show_header: true,
            can_collapse: true,
            collapsed: false,
            elements: vec![
                UiLibElement {
                    id: String::from("uilib_toast_btn"),
                    kind: String::from("button"),
                    label: String::from("Show Toast"),
                    tooltip: String::from("Triggers a UILib toast banner"),
                    ..Default::default()
                },
                UiLibElement {
                    id: String::from("uilib_modal_btn"),
                    kind: String::from("button"),
                    label: String::from("Open Confirm Modal"),
                    tooltip: String::from("Opens a UILib confirmation dialog"),
                    ..Default::default()
                },
                UiLibElement {
                    id: String::from("uilib_toggle_1"),
                    kind: String::from("toggle"),
                    label: String::from("Enable Sample Toggle"),
                    bool_val: !host.is_muted,
                    ..Default::default()
                },
                UiLibElement {
                    id: String::from("uilib_text_1"),
                    kind: String::from("text_block"),
                    label: String::from("Status"),
                    lines: vec![
                        String::from("UILib tabs, sliders, toggles, toasts, and modals"),
                        String::from("are rendered natively in Rust via lumenic."),
                    ],
                    detail_blocks: vec![UiLibDetailBlock {
                        header: String::from("Bridge"),
                        text: String::from("Active"),
                        badge: true,
                    }],
                    ..Default::default()
                },
            ],
            ..Default::default()
        }],
        ..Default::default()
    }
}

pub fn mock_user_detail(host: &HostStateSnapshot, user_id: &str) -> UserDetailSnapshot {
    let friend = host.social.friends.iter().find(|f| f.id == user_id);
    let player = host
        .social
        .instance_players
        .iter()
        .find(|p| p.id == user_id);
    let name = friend
        .map(|f| f.name.clone())
        .or_else(|| player.map(|p| p.name.clone()))
        .unwrap_or_else(|| String::from("Player"));
    UserDetailSnapshot {
        id: String::from(user_id),
        name,
        rank: player
            .map(|p| p.rank.clone())
            .unwrap_or_else(|| String::from("Community Guide")),
        pronouns: String::from("they/them"),
        bio: String::from("Mock user profile in the LumenicMenu internal preview."),
        featured_badge: String::from("Early Supporter"),
        featured_group: String::from("Lumenic Testers"),
        avatar_name: String::from("Slate Runner v2"),
        online_state: friend.map(|f| f.is_online).unwrap_or(true),
        is_connected: friend.map(|f| f.is_connected).unwrap_or(true),
        is_friend: friend.is_some(),
        is_local: player.map(|p| p.is_local).unwrap_or(false),
        voice_volume: 100,
        instance_id: String::from("inst-1"),
        instance_name: String::from("Obsidian Loft #4821"),
        instance_region: String::from("EU"),
        instance_player_count: 14,
        instance_max_players: 32,
        world_id: String::from("world-1"),
        world_name: String::from("Obsidian Loft"),
        instance_members: [
            "LensError",
            "Kuro",
            "Sora_VR",
            "PixelFox",
            "ExtremelyLongUsernameExample",
            "Neko",
            "Valkyrie",
            "Driftwood_99",
            "Mochi",
            "StarlightChaser",
        ]
        .iter()
        .enumerate()
        .map(|(i, n)| InstanceMemberItem {
            id: format!("u-inst-{i}"),
            name: String::from(*n),
            image_key: String::new(),
        })
        .collect(),
        badges: vec![UserBadgeItem {
            id: String::from("badge-1"),
            name: String::from("Early Supporter"),
            description: String::from("Supported ChilloutVR."),
            featured: true,
            ..Default::default()
        }],
        groups: vec![UserGroupItem {
            id: String::from("grp-1"),
            name: String::from("Lumenic Testers"),
            tag: String::from("LMN"),
            member_count: 48,
            is_featured: true,
            ..Default::default()
        }],
        ..Default::default()
    }
}

pub fn mock_user_content(kind: &str) -> UserContentBucket {
    let (prefix, names, icon) = match kind {
        "avatars" => (
            "avatar",
            ["Slate Runner v2", "Night Shift", "Arcade Pilot", "Cozy"],
            "Avatar",
        ),
        "worlds" => (
            "world",
            [
                "Obsidian Loft",
                "Neon Garden",
                "Quiet Station",
                "Cloud Deck",
            ],
            "World",
        ),
        _ => (
            "prop",
            ["Portal Camera", "Desk Toy", "Neon Sign", "Coffee Mug"],
            "Prop",
        ),
    };
    UserContentBucket {
        loading: false,
        loaded: true,
        error: String::new(),
        items: names
            .iter()
            .enumerate()
            .map(|(idx, name)| UserContentItem {
                id: format!("{prefix}-{idx}"),
                name: format!("{name} {icon}"),
                image_key: String::new(),
            })
            .collect(),
    }
}

pub fn mock_group_detail() -> GroupDetailSnapshot {
    let member = |id: &str, name: &str, role: &str| GroupMemberItem {
        id: String::from(id),
        name: String::from(name),
        role: String::from(role),
        image_key: String::new(),
    };
    crate::state::GroupDetailSnapshot {
        id: String::from("g-1"),
        name: String::from("Lumenic Testers"),
        tag: String::from("LMN"),
        description: String::from("A friendly group for people testing LumenicMenu."),
        member_count: 48,
        owner_id: String::from("u-1"),
        owner_name: String::from("Kestrel"),
        local_user_id: String::from("usr-local"),
        local_role: String::from("Admin"),
        is_member: true,
        can_manage_roles: true,
        can_kick: true,
        can_edit: true,
        setting_listed: true,
        members_page: 1,
        members_total_pages: 2,
        staff: vec![member("u-1", "Kestrel", "Owner")],
        members: vec![
            member("u-1", "Kestrel", "Owner"),
            member("u-2", "Maren", "Member"),
            member("u-3", "Taro", "Moderator"),
        ],
        ..Default::default()
    }
}

/// Dense UILib page covering every element kind, header buttons, badges and long labels; used to
/// stress-test the QM page layout for the native Players / Props / ToolBox and third-party mod tabs.
pub fn mock_uilib_stress_page(id: &str) -> UiLibPageSnapshot {
    let el = |id: &str, kind: &str, label: &str| UiLibElement {
        id: String::from(id),
        kind: String::from(kind),
        label: String::from(label),
        ..Default::default()
    };
    let mut elements = vec![
        el("s_btn_a", "button", "Teleport To Selected Player"),
        el("s_btn_b", "button", "Short"),
        UiLibElement {
            col_span: 6,
            tooltip: String::from("Wide tile"),
            ..el(
                "s_btn_c",
                "button",
                "A Wide Tile With A Long Label That Wraps",
            )
        },
        UiLibElement {
            bool_val: true,
            ..el("s_tog_a", "toggle", "Enable The Extremely Detailed Overlay")
        },
        el("s_tog_b", "toggle", "Mute"),
        UiLibElement {
            decimals: 1,
            ..el("s_cycle", "cycle", "Quality Preset")
        },
        UiLibElement {
            float_val: 0.4,
            min_val: 0.0,
            max_val: 1.0,
            default_val: 0.5,
            allow_reset: true,
            decimals: 2,
            ..el("s_slider", "slider", "Spatial Blend And Falloff Distance")
        },
        UiLibElement {
            lines: vec![
                String::from("A longer informational paragraph that must wrap inside the page"),
                String::from("without clipping or overlapping the controls that follow it."),
            ],
            detail_blocks: vec![UiLibDetailBlock {
                header: String::from("Status"),
                text: String::from("Connected to a very long named instance host"),
                badge: true,
            }],
            ..el("s_text", "text_block", "Information")
        },
        UiLibElement {
            text_val: String::new(),
            placeholder: String::from("Type to search players"),
            ..el("s_input", "text_input", "Search")
        },
        UiLibElement {
            extra_buttons: vec![crate::state::UiLibExtraButton {
                id: String::from("s_cb_extra"),
                label: String::from("Extra"),
                ..Default::default()
            }],
            ..el(
                "s_content",
                "content_button",
                "Slate Runner v2 Public Variant",
            )
        },
        el("s_spacer", "spacer", ""),
    ];
    for i in 0..6 {
        elements.push(el(
            &format!("s_more_{i}"),
            "button",
            &format!("Action Number {i}"),
        ));
    }
    UiLibPageSnapshot {
        id: String::from(id),
        title: String::from("A Mod Page With A Rather Long Title"),
        subtitle: String::from("Subtitle text under the title"),
        mod_name: String::from("StressMod"),
        can_go_back: true,
        breadcrumbs: vec![String::from("Root"), String::from("Child Page")],
        status_badges: vec![
            crate::state::UiLibStatusBadge {
                text: String::from("Connected"),
                bg_hex: String::from("#1f7a3a"),
                fg_hex: String::from("#ffffff"),
                icon: String::from("check_circle"),
            },
            crate::state::UiLibStatusBadge {
                text: String::from("Beta"),
                bg_hex: String::from("#7a5a1f"),
                fg_hex: String::from("#ffffff"),
                icon: String::new(),
            },
        ],
        header_buttons: vec![
            el("s_hdr_a", "button", "Refresh"),
            el("s_hdr_b", "button", "Settings"),
        ],
        top_sliders: vec![UiLibElement {
            float_val: 0.85,
            min_val: 0.2,
            max_val: 1.0,
            default_val: 0.85,
            allow_reset: true,
            decimals: 2,
            ..el("s_top_slider", "slider", "Overlay Opacity")
        }],
        categories: vec![
            UiLibCategory {
                id: String::from("s_cat_a"),
                name: String::from("Primary Controls"),
                show_header: true,
                can_collapse: true,
                collapsed: false,
                header_buttons: vec![el("s_cat_hdr_btn", "button", "All")],
                elements,
            },
            UiLibCategory {
                id: String::from("s_cat_b"),
                name: String::from("Collapsed Section"),
                show_header: true,
                can_collapse: true,
                collapsed: true,
                header_buttons: Vec::new(),
                elements: Vec::new(),
            },
        ],
        ..Default::default()
    }
}

/// Every CVR settings category with several items of each widget kind, long labels and tooltips.
pub fn mock_cvr_settings_stress() -> CvrSettingsSnapshot {
    let cats = [
        "graphics",
        "audio",
        "hud",
        "general",
        "controls",
        "ik",
        "interactions",
        "safety",
        "cache",
        "implementation",
        "experimental",
    ];
    let mut items = Vec::new();
    for cat in cats {
        for (gi, group) in ["Rendering Quality And Performance", "Short"]
            .iter()
            .enumerate()
        {
            let mk = |key: &str, kind: &str, label: &str| CvrSettingItem {
                key: format!("{cat}_{gi}_{key}"),
                label: String::from(label),
                tooltip: String::from(
                    "A longer explanation of what this setting does and when to change it",
                ),
                category: String::from(cat),
                sub_tab: String::from(if gi == 1 && cat == "safety" {
                    "props"
                } else {
                    ""
                }),
                group: String::from(*group),
                kind: String::from(kind),
                ..Default::default()
            };
            items.push(CvrSettingItem {
                bool_val: true,
                ..mk("b", "bool", "Enable The Extremely Detailed Feature Name")
            });
            items.push(CvrSettingItem {
                bool_val: false,
                ..mk("b2", "bool", "Mute")
            });
            items.push(CvrSettingItem {
                int_val: 60,
                min_val: 0,
                max_val: 100,
                unit: String::from("%"),
                ..mk(
                    "s",
                    "int_slider",
                    "Maximum Distance For Spatial Voice Falloff",
                )
            });
            items.push(CvrSettingItem {
                float_val: 0.4,
                float_min: 0.0,
                float_max: 1.0,
                ..mk("f", "float_slider", "Blend Amount")
            });
            items.push(CvrSettingItem {
                int_val: 1,
                choice_vals: vec![String::from("0"), String::from("1"), String::from("2")],
                choice_labels: vec![
                    String::from("Low"),
                    String::from("Medium Quality Preset"),
                    String::from("Ultra"),
                ],
                ..mk("c", "int_choice", "Quality Preset")
            });
            items.push(CvrSettingItem {
                int_val: 4,
                min_val: 0,
                max_val: 16,
                ..mk("i", "int_step", "Anisotropic Filtering Level")
            });
            items.push(CvrSettingItem {
                float_val: 1.5,
                float_min: 0.0,
                float_max: 4.0,
                ..mk("fs", "float_step", "Render Scale Multiplier")
            });
            items.push(CvrSettingItem {
                str_val: String::from("en"),
                choice_vals: vec![String::from("en"), String::from("fi")],
                choice_labels: vec![String::from("English"), String::from("Suomi")],
                ..mk("sc", "str_choice", "Preferred Language")
            });
            items.push(CvrSettingItem {
                str_val: String::from(
                    "C:/Users/Someone/AppData/LocalLow/Alpha Blend Interactive/ChilloutVR",
                ),
                ..mk("ro", "string_ro", "Install Path")
            });
        }
    }
    let doc = |id: &str, title: &str| {
        LegalDocDto {
        id: String::from(id),
        title: String::from(title),
        url: String::from("https://docs.chilloutvr.net/"),
        status: String::from("ready"),
        error: String::new(),
        blocks: vec![
            LegalBlockDto {
                kind: String::from("h1"),
                text: String::from(title),
            },
            LegalBlockDto {
                kind: String::from("p"),
                text: String::from("A long paragraph of legal text that must wrap across the full width of the panel without clipping, even for words like Verantwortlichkeitsbeschraenkung."),
            },
            LegalBlockDto {
                kind: String::from("li"),
                text: String::from("A list item with a reasonably long description of the obligation"),
            },
        ],
    }
    };
    CvrSettingsSnapshot {
        items,
        legal_docs: vec![
            doc("tos", "Terms of Service"),
            doc("behaviour", "Behaviour Guidelines"),
            doc("content", "Content Guidelines"),
            doc("privacy", "Privacy Policy"),
        ],
    }
}
