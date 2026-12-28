//! Realistic mock host data shared by the internal preview example and the layout audit tests.

use crate::state::{
    ActiveWorldItem, ActivityFeedItem, AvatarSettingEntry, AvatarSettingsSnapshot,
    ContentBrowserSnapshot, ContentCardItem, ContentCategoryItem, ContentDetailSnapshot,
    ContentListSnapshot, CvrSettingItem, CvrSettingsSnapshot, FriendEntryItem, GroupDetailSnapshot,
    GroupMemberItem, HostStateSnapshot, InstanceMemberItem, InstancePlayerItem, LegalBlockDto,
    LegalDocDto, MediaSnapshot, NotificationButton, NotificationItem, OnlineFriendItem,
    PinnedContentItem, RecentUserEntryItem, SocialSnapshot, UiLibCategory, UiLibDetailBlock,
    UiLibElement, UiLibExtraButton, UiLibPageSnapshot, UiLibSnapshot, UiLibStatusBadge, UiLibTab,
    UixCategorySnapshot,
    UixCustomControlSnapshot, UixEntrySnapshot, UserBadgeItem, UserContentBucket, UserContentItem,
    UserDetailSnapshot, UserGroupItem, WorldInstanceItem,
};

struct MockWorldMeta {
    id: &'static str,
    name: &'static str,
    players: i32,
    region: &'static str,
    author: &'static str,
    size_mb: &'static str,
    uploaded: &'static str,
    updated: &'static str,
    description: &'static str,
}

const MOCK_WORLDS: &[MockWorldMeta] = &[
    MockWorldMeta { id: "w-1", name: "Obsidian Loft", players: 14, region: "EU", author: "Maren", size_mb: "42.6 MB", uploaded: "2026-04-12", updated: "2026-11-18", description: "Minimalist penthouse loft with warm indirect lighting, rain on the glass, and a synced video lounge." },
    MockWorldMeta { id: "w-2", name: "Rainy Rooftop", players: 9, region: "EU", author: "Kestrel", size_mb: "31.2 MB", uploaded: "2026-05-03", updated: "2026-10-29", description: "Overcast city rooftop with distant traffic ambience, covered seating, and toggleable rain intensity." },
    MockWorldMeta { id: "w-3", name: "Neon Arcade", players: 22, region: "EU", author: "Taro", size_mb: "86.4 MB", uploaded: "2026-02-19", updated: "2026-12-02", description: "Two-floor late-night arcade with working rhythm cabinets, air hockey, and a quiet upstairs balcony." },
    MockWorldMeta { id: "w-4", name: "Quiet Library", players: 4, region: "US", author: "Clara", size_mb: "28.9 MB", uploaded: "2026-06-11", updated: "2026-09-14", description: "Timber-framed reading room with fireplace audio, desk lamps, and low-echo spatial voice zones." },
    MockWorldMeta { id: "w-5", name: "Orbital Station 04", players: 11, region: "US", author: "Tomas", size_mb: "114.0 MB", uploaded: "2026-01-27", updated: "2026-11-05", description: "Low-orbit observation deck overlooking a slow-rotating planet, complete with airlock bay and zero-G room." },
    MockWorldMeta { id: "w-6", name: "Alpine Cabin", players: 7, region: "EU", author: "Aino", size_mb: "54.3 MB", uploaded: "2025-12-08", updated: "2026-11-22", description: "Snowed-in wooden chalet with a wood-burning stove, porch deck, and clear mountain night sky." },
    MockWorldMeta { id: "w-7", name: "Harbor Pier", players: 16, region: "EU", author: "Oskar", size_mb: "63.8 MB", uploaded: "2026-03-14", updated: "2026-10-19", description: "Foggy waterfront boardwalk with moored fishing boats, warm streetlamps, and a small dockside cafe." },
    MockWorldMeta { id: "w-8", name: "Cedar Bathhouse", players: 12, region: "AS", author: "Kenji", size_mb: "49.1 MB", uploaded: "2026-04-28", updated: "2026-11-11", description: "Open-air timber bathhouse surrounded by bamboo and gentle steam, tuned for relaxed late-night chats." },
    MockWorldMeta { id: "w-9", name: "Midnight Diner", players: 19, region: "US", author: "Devon", size_mb: "38.5 MB", uploaded: "2026-03-02", updated: "2026-12-01", description: "Roadside chrome diner with vinyl booths, jukebox player, and neon reflection across wet asphalt." },
    MockWorldMeta { id: "w-10", name: "Greenhouse Courtyard", players: 8, region: "EU", author: "Freja", size_mb: "57.2 MB", uploaded: "2026-05-21", updated: "2026-10-08", description: "Glass-roofed botanical courtyard filled with ferns, stone benches, and soft afternoon sunbeams." },
    MockWorldMeta { id: "w-11", name: "Subway Platform B", players: 6, region: "AS", author: "Yuki", size_mb: "44.0 MB", uploaded: "2026-07-04", updated: "2026-11-09", description: "Tiled underground metro station with passing commuter trains, vending machines, and subtle reverb." },
    MockWorldMeta { id: "w-12", name: "Nordic Sauna", players: 15, region: "EU", author: "Joonas", size_mb: "33.7 MB", uploaded: "2026-02-11", updated: "2026-11-27", description: "Lakeside birch sauna with interactive stove steam, cold plunge pier, and northern twilight sky." },
    MockWorldMeta { id: "w-13", name: "Cliffside Lighthouse", players: 5, region: "EU", author: "Signe", size_mb: "68.4 MB", uploaded: "2026-01-19", updated: "2026-08-30", description: "Weathered coastal lighthouse with a rotating lantern room, keeper's study, and crashing ocean surf." },
    MockWorldMeta { id: "w-14", name: "Vinyl Listening Room", players: 10, region: "US", author: "Matteo", size_mb: "26.5 MB", uploaded: "2026-06-25", updated: "2026-11-15", description: "Acoustically treated hi-fi room with warm tube amps, record shelves, and a shared queue screen." },
    MockWorldMeta { id: "w-15", name: "Desert Observatory", players: 13, region: "US", author: "Samir", size_mb: "79.2 MB", uploaded: "2026-03-29", updated: "2026-10-24", description: "High-altitude dome under a crisp Milky Way sky, with telescope controls and canyon overlook." },
    MockWorldMeta { id: "w-16", name: "Concrete Skatepark", players: 9, region: "US", author: "Caleb", size_mb: "41.8 MB", uploaded: "2026-05-16", updated: "2026-09-28", description: "Golden-hour urban skatebowl with floodlights, ledges, and an open hangout bleachers area." },
    MockWorldMeta { id: "w-17", name: "Botanical Atrium", players: 7, region: "EU", author: "Linnea", size_mb: "72.1 MB", uploaded: "2026-04-04", updated: "2026-11-02", description: "Multi-level iron-and-glass conservatory with suspended walkways and quiet koi pond alcoves." },
    MockWorldMeta { id: "w-18", name: "Old Radio Tower", players: 3, region: "EU", author: "Henrik", size_mb: "36.9 MB", uploaded: "2026-08-01", updated: "2026-10-12", description: "Hilltop broadcast cabin at dusk with analog meters, shortwave static, and panoramic pine valley views." },
    MockWorldMeta { id: "w-19", name: "Lakeside Dock", players: 11, region: "EU", author: "Hanna", size_mb: "45.6 MB", uploaded: "2026-06-07", updated: "2026-11-19", description: "Calm evening pier with string lights, rowboat, campfire ring, and crickets across the water." },
    MockWorldMeta { id: "w-20", name: "Industrial Studio", players: 6, region: "US", author: "Lukas", size_mb: "52.0 MB", uploaded: "2026-07-18", updated: "2026-11-03", description: "Converted brick warehouse loft with skylights, photography backdrop rig, and configurable lighting presets." },
    MockWorldMeta { id: "w-21", name: "Kyoto Alley", players: 18, region: "AS", author: "Riku", size_mb: "91.5 MB", uploaded: "2026-02-24", updated: "2026-12-04", description: "Lantern-lit narrow side street after rain with wooden storefronts, upstairs tea room, and soft ambience." },
    MockWorldMeta { id: "w-22", name: "Snowy Train Car", players: 14, region: "EU", author: "Elena", size_mb: "39.4 MB", uploaded: "2026-01-09", updated: "2026-11-29", description: "Cozy sleeper and dining car gliding through an endless winter forest with rhythmic track audio." },
    MockWorldMeta { id: "w-23", name: "Sunlit Conservatory", players: 5, region: "EU", author: "Nadia", size_mb: "48.3 MB", uploaded: "2026-05-30", updated: "2026-10-15", description: "Bright white-framed garden room with grand piano, sheer curtains, and gentle breeze particles." },
    MockWorldMeta { id: "w-24", name: "Basement LAN Cafe", players: 12, region: "US", author: "Mina", size_mb: "47.7 MB", uploaded: "2026-04-17", updated: "2026-11-21", description: "Retro CRT desk rows, snack counter, and big projector wall built for group movie nights." },
    MockWorldMeta { id: "w-25", name: "Coastal Cliff Trail", players: 4, region: "EU", author: "Nori", size_mb: "83.6 MB", uploaded: "2026-07-22", updated: "2026-11-08", description: "Winding grass footpath above basalt sea cliffs with ocean wind, benches, and sunset lighting." },
    MockWorldMeta { id: "w-26", name: "Rooftop Cinema", players: 17, region: "US", author: "Sora", size_mb: "59.0 MB", uploaded: "2026-03-08", updated: "2026-12-03", description: "Open-air terrace theater with beanbags, synced video screen, and city skyline backdrop." },
];

struct MockUserMeta {
    id: &'static str,
    name: &'static str,
    rank: &'static str,
    pronouns: &'static str,
    online: bool,
    connected: bool,
    world_idx: Option<usize>,
    privacy: &'static str,
    avatar: &'static str,
    bio: &'static str,
}

const MOCK_USERS: &[MockUserMeta] = &[
    MockUserMeta { id: "u-1", name: "Kestrel", rank: "Community Guide", pronouns: "they/them", online: true, connected: true, world_idx: Some(1), privacy: "Friends+", avatar: "Kestrel Synth", bio: "Environment artist and lighting nerd. Usually testing shaders or hanging out in rainy worlds." },
    MockUserMeta { id: "u-2", name: "Maren", rank: "Community Guide", pronouns: "she/her", online: true, connected: true, world_idx: Some(0), privacy: "Friends+", avatar: "Slate Runner v2", bio: "Builds minimalist hangout spaces and takes way too many VR photos." },
    MockUserMeta { id: "u-3", name: "Taro", rank: "User", pronouns: "he/him", online: true, connected: true, world_idx: Some(2), privacy: "Public", avatar: "Mono Hooded", bio: "Rhythm games, late-night arcades, and synthwave playlists." },
    MockUserMeta { id: "u-4", name: "Nori", rank: "User", pronouns: "she/they", online: false, connected: false, world_idx: None, privacy: "", avatar: "Vespera", bio: "Weekend explorer. Always up for scenic walking worlds." },
    MockUserMeta { id: "u-5", name: "Henrik", rank: "Legend", pronouns: "he/him", online: true, connected: true, world_idx: Some(11), privacy: "Friends", avatar: "Nordic Parka", bio: "Audio tinkerer and sauna enthusiast. EU evenings." },
    MockUserMeta { id: "u-6", name: "Sora", rank: "User", pronouns: "they/them", online: true, connected: true, world_idx: Some(0), privacy: "Friends+", avatar: "Courier Jacket", bio: "Movie nights, prop tinkering, and casual chill instances." },
    MockUserMeta { id: "u-7", name: "Lukas", rank: "User", pronouns: "he/him", online: true, connected: true, world_idx: Some(19), privacy: "Public", avatar: "Studio Tech", bio: "3D generalist working on avatar optimization and studio lighting rigs." },
    MockUserMeta { id: "u-8", name: "Aino", rank: "Community Guide", pronouns: "she/her", online: true, connected: true, world_idx: Some(5), privacy: "Friends+", avatar: "Winter Knit", bio: "World creator from Finland. Prefers cozy cabins and quiet voice rooms." },
    MockUserMeta { id: "u-9", name: "Devon", rank: "User", pronouns: "he/they", online: true, connected: true, world_idx: Some(8), privacy: "Public", avatar: "Field Runner", bio: "Late-night diner regular. Happy to help newcomers set up FBT." },
    MockUserMeta { id: "u-10", name: "Mina", rank: "User", pronouns: "she/her", online: true, connected: true, world_idx: Some(23), privacy: "Friends", avatar: "Arcade Pilot", bio: "Retro hardware fan, LAN nights, and low-poly prop modeling." },
    MockUserMeta { id: "u-11", name: "Tomas", rank: "Legend", pronouns: "he/him", online: true, connected: true, world_idx: Some(4), privacy: "Public", avatar: "Orbital Crew", bio: "Hard sci-fi world builder. Always tweaking skyboxes and reflection probes." },
    MockUserMeta { id: "u-12", name: "Freja", rank: "User", pronouns: "she/her", online: true, connected: true, world_idx: Some(9), privacy: "Friends+", avatar: "Botanist Coat", bio: "Plant hoarder in real life and in VR." },
    MockUserMeta { id: "u-13", name: "Kenji", rank: "User", pronouns: "he/him", online: true, connected: true, world_idx: Some(7), privacy: "Public", avatar: "Cedar Robe", bio: "Chill acoustic sessions and calm architectural worlds." },
    MockUserMeta { id: "u-14", name: "Clara", rank: "Community Guide", pronouns: "she/her", online: true, connected: false, world_idx: None, privacy: "", avatar: "Quiet Reader", bio: "Mostly in desktop mode while working on Blender meshes." },
    MockUserMeta { id: "u-15", name: "Oskar", rank: "User", pronouns: "he/him", online: true, connected: true, world_idx: Some(6), privacy: "Public", avatar: "Harbor Raincoat", bio: "Maritime history, foggy harbors, and relaxed evening chats." },
    MockUserMeta { id: "u-16", name: "Yuki", rank: "User", pronouns: "she/they", online: true, connected: true, world_idx: Some(20), privacy: "Public", avatar: "Metro Commuter", bio: "Street photography references and rainy night scenes." },
    MockUserMeta { id: "u-17", name: "Matteo", rank: "User", pronouns: "he/him", online: true, connected: true, world_idx: Some(13), privacy: "Friends+", avatar: "Slate Runner v2", bio: "Sharing vinyl rips, ambient sets, and jazz in listening rooms." },
    MockUserMeta { id: "u-18", name: "Linnea", rank: "User", pronouns: "she/her", online: false, connected: false, world_idx: None, privacy: "", avatar: "Botanist Coat", bio: "Texture artist. Usually around on Friday and Saturday nights." },
    MockUserMeta { id: "u-19", name: "Samir", rank: "User", pronouns: "he/him", online: true, connected: true, world_idx: Some(14), privacy: "Public", avatar: "Orbital Crew", bio: "Astronomy nerd and shader hobbyist." },
    MockUserMeta { id: "u-20", name: "Hanna", rank: "User", pronouns: "she/her", online: true, connected: true, world_idx: Some(18), privacy: "Friends", avatar: "Winter Knit", bio: "Campfire hangs, acoustic guitar, and slow evenings." },
    MockUserMeta { id: "u-21", name: "Joonas", rank: "User", pronouns: "he/him", online: true, connected: true, world_idx: Some(11), privacy: "Friends", avatar: "Nordic Parka", bio: "Mod tester and occasional world uploader." },
    MockUserMeta { id: "u-22", name: "Nadia", rank: "User", pronouns: "she/her", online: false, connected: false, world_idx: None, privacy: "", avatar: "Quiet Reader", bio: "Piano player and conservatory world enjoyer." },
    MockUserMeta { id: "u-23", name: "Caleb", rank: "User", pronouns: "he/him", online: true, connected: true, world_idx: Some(15), privacy: "Public", avatar: "Field Runner", bio: "Physics toys, skateparks, and testing movement mods." },
    MockUserMeta { id: "u-24", name: "Signe", rank: "User", pronouns: "she/her", online: false, connected: false, world_idx: None, privacy: "", avatar: "Harbor Raincoat", bio: "Coastal landscapes and ambient sound design." },
    MockUserMeta { id: "u-25", name: "Riku", rank: "User", pronouns: "he/him", online: true, connected: true, world_idx: Some(20), privacy: "Public", avatar: "Metro Commuter", bio: "Building small alleyways and tea rooms in Unity." },
    MockUserMeta { id: "u-26", name: "Elena", rank: "User", pronouns: "she/her", online: true, connected: true, world_idx: Some(21), privacy: "Friends+", avatar: "Vespera", bio: "Train rides, lo-fi radio, and quiet hangouts." },
];

pub fn build_mock_host() -> HostStateSnapshot {
    let worlds: Vec<ContentCardItem> = MOCK_WORLDS
        .iter()
        .enumerate()
        .map(|(i, w)| ContentCardItem {
            id: String::from(w.id),
            name: String::from(w.name),
            image_key: format!("mock:world:{i}"),
            player_count: w.players,
        })
        .collect();

    let avatars: Vec<ContentCardItem> = [
        ("a-1", "Slate Runner v2"),
        ("a-2", "Kestrel Synth"),
        ("a-3", "Mono Hooded"),
        ("a-4", "Vespera"),
        ("a-5", "Nordic Parka"),
        ("a-6", "Courier Jacket"),
        ("a-7", "Studio Tech"),
        ("a-8", "Winter Knit"),
        ("a-9", "Orbital Crew"),
        ("a-10", "Botanist Coat"),
    ]
    .iter()
    .enumerate()
    .map(|(i, (id, name))| ContentCardItem {
        id: String::from(*id),
        name: String::from(*name),
        image_key: format!("mock:avatar:{i}"),
        player_count: 0,
    })
    .collect();

    let props: Vec<ContentCardItem> = [
        ("p-1", "Portable Mirror"),
        ("p-2", "Laser Pointer"),
        ("p-3", "Acoustic Guitar"),
        ("p-4", "Desk Lamp"),
        ("p-5", "Tripod Camera"),
        ("p-6", "Campfire Ring"),
        ("p-7", "Vinyl Turntable"),
        ("p-8", "Whiteboard"),
        ("p-9", "Coffee Thermos"),
        ("p-10", "Folding Chair"),
    ]
    .iter()
    .enumerate()
    .map(|(i, (id, name))| ContentCardItem {
        id: String::from(*id),
        name: String::from(*name),
        image_key: format!("mock:prop:{i}"),
        player_count: 0,
    })
    .collect();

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
        online_friends: MOCK_USERS
            .iter()
            .enumerate()
            .filter(|(_, u)| u.online && u.connected)
            .take(8)
            .map(|(i, u)| {
                let w_name = u
                    .world_idx
                    .and_then(|wi| MOCK_WORLDS.get(wi))
                    .map(|w| w.name)
                    .unwrap_or("Obsidian Loft");
                let status = if u.world_idx == Some(0) {
                    "Here"
                } else {
                    "In Instance"
                };
                OnlineFriendItem {
                    id: String::from(u.id),
                    name: String::from(u.name),
                    world_name: String::from(w_name),
                    status: String::from(status),
                    image_key: format!("mock:pfp:{i}"),
                }
            })
            .collect(),
        active_worlds: [2usize, 8, 20, 25, 6, 11, 0, 21]
            .iter()
            .map(|&wi| {
                let w = &MOCK_WORLDS[wi];
                ActiveWorldItem {
                    id: String::from(w.id),
                    name: String::from(w.name),
                    player_count: w.players,
                    region: String::from(w.region),
                    image_key: format!("mock:world:{wi}"),
                }
            })
            .collect(),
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
                    image_key: String::from("mock:avatar:0"),
                },
                PinnedContentItem {
                    kind: String::from("world"),
                    id: String::from("w-1"),
                    name: String::from("Obsidian Loft"),
                    image_key: String::from("mock:world:0"),
                },
                PinnedContentItem {
                    kind: String::from("prop"),
                    id: String::from("p-1"),
                    name: String::from("Portable Mirror"),
                    image_key: String::from("mock:prop:0"),
                },
                PinnedContentItem {
                    kind: String::from("world"),
                    id: String::from("w-3"),
                    name: String::from("Neon Arcade"),
                    image_key: String::from("mock:world:2"),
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
            discover_worlds: worlds.into_iter().take(10).collect(),
            discover_avatars: avatars.into_iter().take(10).collect(),
            discover_props: props.into_iter().take(10).collect(),
            discover_loaded: true,
            ..Default::default()
        },
        social: SocialSnapshot {
            friends: MOCK_USERS
                .iter()
                .enumerate()
                .map(|(i, u)| {
                    let (inst_id, inst_name) = match u.world_idx {
                        Some(wi) => {
                            let w = &MOCK_WORLDS[wi];
                            (
                                format!("inst-{}", wi + 1),
                                format!("{} #{}", w.name, 1042 + wi * 317),
                            )
                        }
                        None => (String::new(), String::new()),
                    };
                    FriendEntryItem {
                        id: String::from(u.id),
                        name: String::from(u.name),
                        image_key: format!("mock:pfp:{i}"),
                        is_online: u.online,
                        is_connected: u.connected,
                        instance_id: inst_id,
                        instance_name: inst_name,
                        instance_privacy: String::from(u.privacy),
                    }
                })
                .collect(),
            recent_users: vec![
                RecentUserEntryItem {
                    id: String::from("u-7"),
                    name: String::from("Lukas"),
                    image_key: String::from("mock:pfp:6"),
                    rank: String::from("User"),
                    world_name: String::from("Obsidian Loft"),
                    instance_name: String::from("Obsidian Loft #4821"),
                    instance_privacy: String::from("Public"),
                    last_seen_text: String::from("12 min ago"),
                    ..Default::default()
                },
                RecentUserEntryItem {
                    id: String::from("u-15"),
                    name: String::from("Oskar"),
                    image_key: String::from("mock:pfp:14"),
                    rank: String::from("User"),
                    world_name: String::from("Harbor Pier"),
                    instance_name: String::from("Harbor Pier #2944"),
                    instance_privacy: String::from("Public"),
                    last_seen_text: String::from("1 hr ago"),
                    ..Default::default()
                },
                RecentUserEntryItem {
                    id: String::from("u-18"),
                    name: String::from("Linnea"),
                    image_key: String::from("mock:pfp:17"),
                    rank: String::from("User"),
                    instance_name: String::new(),
                    last_seen_text: String::from("Yesterday"),
                    ..Default::default()
                },
            ],
            instance_players: vec![
                InstancePlayerItem {
                    id: String::from("usr-local"),
                    name: String::from("LensError"),
                    image_key: String::from("mock:pfp:26"),
                    rank: String::from("Legend"),
                    is_local: true,
                    ..Default::default()
                },
                InstancePlayerItem {
                    id: String::from("u-2"),
                    name: String::from("Maren"),
                    image_key: String::from("mock:pfp:1"),
                    rank: String::from("Community Guide"),
                    is_friend: true,
                    ..Default::default()
                },
                InstancePlayerItem {
                    id: String::from("u-6"),
                    name: String::from("Sora"),
                    image_key: String::from("mock:pfp:5"),
                    rank: String::from("User"),
                    is_friend: true,
                    ..Default::default()
                },
                InstancePlayerItem {
                    id: String::from("u-17"),
                    name: String::from("Matteo"),
                    image_key: String::from("mock:pfp:16"),
                    rank: String::from("User"),
                    is_friend: true,
                    ..Default::default()
                },
                InstancePlayerItem {
                    id: String::from("u-12"),
                    name: String::from("Freja"),
                    image_key: String::from("mock:pfp:11"),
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
            image_key: String::from("mock:avatar:2"),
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
                AvatarSettingEntry {
                    name: String::from("Camera Zoom"),
                    param: String::from("CameraZoom"),
                    kind: String::from("inputsingle"),
                    val_x: 45.0,
                    ..Default::default()
                },
                AvatarSettingEntry {
                    name: String::from("Eye Offset"),
                    param: String::from("EyeOffset"),
                    kind: String::from("inputvector2"),
                    val_x: 2.5,
                    val_y: -1.25,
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
    let world_idx = MOCK_WORLDS.iter().position(|w| w.id == id);
    let world_meta = world_idx.map(|i| &MOCK_WORLDS[i]);
    let image_key = match kind {
        "world" => format!("mock:world:{}", world_idx.unwrap_or(0)),
        "avatar" => {
            let idx = content.avatars.items.iter().position(|a| a.id == id).unwrap_or(0);
            format!("mock:avatar:{idx}")
        }
        _ => {
            let idx = content.props.items.iter().position(|p| p.id == id).unwrap_or(0);
            format!("mock:prop:{idx}")
        }
    };
    let author_name = world_meta.map(|w| w.author).unwrap_or("LensError");
    let author_idx = MOCK_USERS
        .iter()
        .position(|u| u.name == author_name)
        .unwrap_or(0);
    ContentDetailSnapshot {
        kind: String::from(kind),
        id: String::from(id),
        name: name.clone(),
        image_key,
        description: String::from(
            world_meta
                .map(|w| w.description)
                .unwrap_or("Optimized community content ready for desktop and VR sessions."),
        ),
        author_name: String::from(author_name),
        author_image_key: format!("mock:pfp:{author_idx}"),
        uploaded_at: String::from(world_meta.map(|w| w.uploaded).unwrap_or("2026-09-14")),
        updated_at: String::from(world_meta.map(|w| w.updated).unwrap_or("2026-11-20")),
        file_size_text: String::from(world_meta.map(|w| w.size_mb).unwrap_or("24.8 MB")),
        platforms: vec![String::from("PC"), String::from("Quest")],
        tags: if kind == "world" {
            vec![String::from("Chill"), String::from("Video Player")]
        } else {
            vec![String::from("FBT Ready"), String::from("Custom Gestures")]
        },
        has_3d_preview: kind == "avatar",
        is_public: true,
        can_use: true,
        categories: vec![String::from("Public"), String::from("Featured")],
        instances: if kind == "world" {
            let sample_members: Vec<InstanceMemberItem> = MOCK_USERS
                .iter()
                .enumerate()
                .take(8)
                .map(|(i, u)| InstanceMemberItem {
                    id: String::from(u.id),
                    name: String::from(u.name),
                    image_key: format!("mock:pfp:{i}"),
                })
                .collect();
            let base_players = world_meta.map(|w| w.players).unwrap_or(14);
            let region = world_meta.map(|w| w.region).unwrap_or("EU");
            vec![
                WorldInstanceItem {
                    id: format!("inst-{id}-1"),
                    name: format!("{name} #4821"),
                    player_count: base_players,
                    max_players: 32,
                    region: String::from(region),
                    members: sample_members,
                },
                WorldInstanceItem {
                    id: format!("inst-{id}-2"),
                    name: format!("{name} #9012"),
                    player_count: (base_players / 3).max(2),
                    max_players: 24,
                    region: String::from(if region == "EU" { "US" } else { "EU" }),
                    members: MOCK_USERS
                        .iter()
                        .enumerate()
                        .skip(8)
                        .take(3)
                        .map(|(i, u)| InstanceMemberItem {
                            id: String::from(u.id),
                            name: String::from(u.name),
                            image_key: format!("mock:pfp:{i}"),
                        })
                        .collect(),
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

pub fn mock_uilib_player_page() -> UiLibPageSnapshot {
    fn s(v: &str) -> String {
        String::from(v)
    }
    let info = |header: &str, text: &str, badge: bool| UiLibDetailBlock {
        header: s(header),
        text: s(text),
        badge,
    };
    let el = |id: &str, kind: &str, label: &str| UiLibElement {
        id: s(id),
        kind: s(kind),
        label: s(label),
        ..Default::default()
    };
    let meta = &MOCK_USERS[0];
    UiLibPageSnapshot {
        id: s("CVRUI-QMUI-PlayerSelectPage"),
        title: s(meta.name),
        subtitle: s("Player Details"),
        can_go_back: true,
        selected_player_id: s(meta.id),
        player_bio: s(meta.bio),
        status_badges: vec![
            UiLibStatusBadge { text: s("Friend"), bg_hex: s("#34D399"), ..Default::default() },
            UiLibStatusBadge { text: s("Talking"), icon: s("vibe"), ..Default::default() },
        ],
        categories: vec![
            UiLibCategory {
                id: s("player_info"),
                name: s("Player Info"),
                elements: vec![UiLibElement {
                    icon_key: s("mock:pfp:0"),
                    detail_blocks: vec![
                        info("", meta.name, false),
                        info("", meta.rank, true),
                        info("", meta.pronouns, true),
                        info("World", MOCK_WORLDS[1].name, false),
                        info("Ping", "38 ms", false),
                    ],
                    extra_buttons: vec![
                        UiLibExtraButton { id: s("player_add_friend"), label: s("Add Friend"), ..Default::default() },
                        UiLibExtraButton { id: s("player_send_invite"), label: s("Send Invite"), ..Default::default() },
                        UiLibExtraButton { id: s("player_request_invite"), label: s("Request Invite"), ..Default::default() },
                    ],
                    ..el("player_details", "content_details", "")
                }],
                ..Default::default()
            },
            UiLibCategory {
                id: s("player_quick_actions"),
                name: s("Quick Actions"),
                elements: vec![
                    UiLibElement { icon_key: s("mock:avatar:0"), ..el("player_avatar", "button", meta.avatar) },
                    UiLibElement {
                        float_val: 100.0,
                        max_val: 200.0,
                        default_val: 100.0,
                        allow_reset: true,
                        ..el("player_voice_volume", "slider", "Player Voice Volume")
                    },
                ],
                ..Default::default()
            },
            UiLibCategory {
                id: s("player_moderation"),
                name: s("Moderation"),
                show_header: true,
                elements: vec![
                    el("player_mute", "toggle", "Mute"),
                    el("player_block", "toggle", "Block"),
                    UiLibElement { bool_val: true, ..el("player_show_avatar", "toggle", "Show Avatar") },
                    el("player_hide_props", "toggle", "Hide Props"),
                    el("player_kick", "button", "Kick"),
                    el("player_report", "button", "Report"),
                ],
                ..Default::default()
            },
            UiLibCategory {
                id: s("player_interactions"),
                name: s("Interactions"),
                show_header: true,
                can_collapse: true,
                elements: vec![
                    el("player_teleport", "button", "Teleport To"),
                    el("player_copy_avatar", "button", "Clone Avatar"),
                    UiLibElement { bool_val: true, ..el("player_allow_touch", "toggle", "Allow Touch") },
                ],
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

pub fn mock_user_detail(host: &HostStateSnapshot, user_id: &str) -> UserDetailSnapshot {
    let meta_idx = MOCK_USERS.iter().position(|u| u.id == user_id);
    let meta = meta_idx.map(|i| &MOCK_USERS[i]);
    let friend = host.social.friends.iter().find(|f| f.id == user_id);
    let player = host
        .social
        .instance_players
        .iter()
        .find(|p| p.id == user_id);
    let name = meta
        .map(|m| String::from(m.name))
        .or_else(|| friend.map(|f| f.name.clone()))
        .or_else(|| player.map(|p| p.name.clone()))
        .unwrap_or_else(|| String::from("Player"));
    let image_key = meta_idx
        .map(|i| format!("mock:pfp:{i}"))
        .or_else(|| friend.map(|f| f.image_key.clone()))
        .unwrap_or_else(|| String::from("mock:pfp:0"));
    let world_idx = meta.and_then(|m| m.world_idx).unwrap_or(0);
    let world = &MOCK_WORLDS[world_idx];
    UserDetailSnapshot {
        id: String::from(user_id),
        name,
        image_key,
        rank: meta
            .map(|m| String::from(m.rank))
            .or_else(|| player.map(|p| p.rank.clone()))
            .unwrap_or_else(|| String::from("Community Guide")),
        pronouns: String::from(meta.map(|m| m.pronouns).unwrap_or("they/them")),
        bio: String::from(
            meta.map(|m| m.bio)
                .unwrap_or("Environment artist and VR regular. Usually hanging out in chill worlds."),
        ),
        featured_badge: String::from("Early Supporter"),
        featured_group: String::from("Lumenic Testers"),
        avatar_name: String::from(meta.map(|m| m.avatar).unwrap_or("Slate Runner v2")),
        online_state: friend.map(|f| f.is_online).unwrap_or(true),
        is_connected: friend.map(|f| f.is_connected).unwrap_or(true),
        is_friend: friend.is_some(),
        is_local: player.map(|p| p.is_local).unwrap_or(false),
        voice_volume: 100,
        instance_id: format!("inst-{}", world_idx + 1),
        instance_name: format!("{} #{}", world.name, 1042 + world_idx * 317),
        instance_region: String::from(world.region),
        instance_player_count: world.players,
        instance_max_players: 32,
        world_id: String::from(world.id),
        world_name: String::from(world.name),
        world_image_key: format!("mock:world:{world_idx}"),
        instance_members: MOCK_USERS
            .iter()
            .enumerate()
            .take(8)
            .map(|(i, u)| InstanceMemberItem {
                id: String::from(u.id),
                name: String::from(u.name),
                image_key: format!("mock:pfp:{i}"),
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
        can_invite: true,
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

/// Ten notifications covering every CVR message category and button layout.
pub fn mock_notification_variety() -> Vec<NotificationItem> {
    let btn = |id: &str, text: &str, accept: bool, decline: bool| NotificationButton {
        id: id.to_owned(),
        text: text.to_owned(),
        is_accept: accept,
        is_decline: decline,
    };
    let n = |id: &str, title: &str, body: &str, category: &str, buttons: Vec<NotificationButton>| {
        NotificationItem {
            id: id.to_owned(),
            title: title.to_owned(),
            body: body.to_owned(),
            category: category.to_owned(),
            buttons,
        }
    };
    vec![
        n("nv-1", "Invite from Kestrel", "Join Rainy Rooftop #1042 (Friends+)", "Invite",
            vec![btn("nv-1a", "Accept", true, false), btn("nv-1d", "Decline", false, true)]),
        n("nv-7", "Group invite: Lumenic Testers", "You were invited to join the group Lumenic Testers by LensError", "Group",
            vec![btn("nv-7a", "Join", true, false), btn("nv-7l", "Later", false, false), btn("nv-7d", "Decline", false, true)]),
        n("nv-2", "Maren requests an invite", "Maren wants to join your instance", "InviteRequests",
            vec![btn("nv-2a", "Invite", true, false), btn("nv-2d", "Ignore", false, true)]),
        n("nv-3", "Friend request", "Taro wants to be your friend", "FriendRequests",
            vec![btn("nv-3a", "Accept", true, false), btn("nv-3d", "Decline", false, true)]),
        n("nv-4", "Vote kick: Henrik", "Henrik was reported for disruptive behaviour. Vote to remove them from this instance?", "Votes",
            vec![btn("nv-4a", "Yes", true, false), btn("nv-4d", "No", false, true)]),
        n("nv-5", "System", "Connection to the game server was restored after 12 seconds", "SystemNotif", Vec::new()),
        n("nv-6", "Update available", "LumenicMenu 0.5.1 is ready", "Other",
            vec![btn("nv-6a", "View", false, false)]),
        n("nv-8", "Invite from Kestrel the Extremely Long Named Traveller of Worlds",
            "Join Neon Arcade Midnight Mega Party #2077 (Public) with everyone from the lobby tonight, bring friends and snacks", "Invite",
            vec![btn("nv-8a", "Accept", true, false), btn("nv-8d", "Decline", false, true)]),
        n("nv-9", "Silenced message", "", "Silenced", Vec::new()),
        n("nv-10", "Prop limit reached", "You can only have 20 props spawned in this instance", "SystemNotif",
            vec![btn("nv-10a", "Clear my props", false, true)]),
    ]
}
