use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use lumenic::{App, Color, LoopMode, OffscreenHost, OffscreenSurfaceConfig, UiContext, WindowConfig};
use lumenic_cvr_ui::main_menu::render_main_menu;
use lumenic_cvr_ui::quick_menu::render_quick_menu;
use lumenic_cvr_ui::state::{
    ActiveWorldItem, ActivityFeedItem, AppState, AvatarSettingEntry, AvatarSettingsSnapshot,
    ContentBrowserSnapshot, ContentCardItem, ContentCategoryItem, ContentDetailSnapshot,
    ContentListSnapshot, CvrSettingItem, CvrSettingsSnapshot, FriendEntryItem, HostStateSnapshot,
    InstanceMemberItem, InstancePlayerItem, MediaSnapshot, NotificationButton, NotificationItem,
    OnlineFriendItem, PinnedContentItem, SearchResultItem, SocialSnapshot, UiAction, UiLibCategory,
    UiLibDetailBlock, UiLibElement, UiLibModalSnapshot, UiLibPageSnapshot, UiLibSnapshot, UiLibTab,
    UixCategorySnapshot, UixCustomControlSnapshot, UixEntrySnapshot, UserBadgeItem,
    UserContentBucket, UserContentItem, UserDetailSnapshot, UserGroupItem, WorldInstanceItem,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DemoSurface {
    MainMenu,
    QuickMenu,
}

struct DemoContext {
    surface: DemoSurface,
    state: AppState,
    last_action: String,
    video_playing: bool,
    video_volume: f32,
    video_pos: f32,
    video_loop: bool,
    video_tab: usize,
    video_url: String,
    video_queue: Vec<(String, String)>,
    media_mode: u8,
    media_track: usize,
    media_playing: bool,
    media_base_secs: f32,
    media_anchor: std::time::Instant,
}

const DEMO_TRACKS: [(&str, &str, &str, u32); 3] = [
    ("Midnight City", "M83", "Spotify", 243),
    ("Resonance", "HOME", "Chrome", 210),
    ("Nightcall", "Kavinsky", "Spotify", 258),
];

const DEMO_ART_PALETTES: [([u8; 3], [u8; 3]); 3] = [
    ([124, 58, 237], [14, 165, 233]),
    ([244, 114, 182], [251, 191, 36]),
    ([16, 185, 129], [30, 64, 175]),
];

fn mock_art_rgba(track: usize, size: u32) -> Vec<u8> {
    let (a, b) = DEMO_ART_PALETTES[track % DEMO_ART_PALETTES.len()];
    let half = size as f32 * 0.5;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let t = (x + y) as f32 / (2.0 * size as f32);
            let d = ((x as f32 - half).powi(2) + (y as f32 - half).powi(2)).sqrt() / half;
            let ring = (1.0 - ((d - 0.62).abs() / 0.07)).clamp(0.0, 1.0) * 0.35;
            let disc = if d < 0.3 { 0.55 } else { 0.0 };
            for c in 0..3 {
                let base = a[c] as f32 * (1.0 - t) + b[c] as f32 * t;
                let v = base * (1.0 - disc) + 255.0 * ring;
                rgba.push(v.clamp(0.0, 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    rgba
}

fn mock_pfp_rgba(index: usize, size: u32) -> Vec<u8> {
    let (a, b) = DEMO_ART_PALETTES[(index + 1) % DEMO_ART_PALETTES.len()];
    let half = size as f32 * 0.5;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let t = y as f32 / size as f32;
            let dx = x as f32 - half;
            let head = ((dx).powi(2) + (y as f32 - half * 0.82).powi(2)).sqrt() < half * 0.34;
            let body = y as f32 > half * 1.3 && dx.abs() < half * 0.7 - (y as f32 - half * 1.3) * 0.25;
            let shade = if head || body { 0.0 } else { 1.0 };
            for c in 0..3 {
                let bg = a[c] as f32 * (1.0 - t) + b[c] as f32 * t;
                let v = bg * shade + 235.0 * (1.0 - shade);
                rgba.push(v.clamp(0.0, 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    rgba
}

fn mock_world_rgba(index: usize, width: u32, height: u32) -> Vec<u8> {
    let (a, b) = DEMO_ART_PALETTES[index % DEMO_ART_PALETTES.len()];
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let t = y as f32 / height as f32;
            let sun = ((x as f32 - width as f32 * 0.7).powi(2) + (y as f32 - height as f32 * 0.35).powi(2)).sqrt()
                < height as f32 * 0.16;
            let ridge = height as f32 * (0.62 + 0.12 * ((x as f32 / width as f32) * 9.0).sin());
            let ground = y as f32 > ridge;
            for c in 0..3 {
                let sky = a[c] as f32 * (1.0 - t) + b[c] as f32 * t;
                let v = if sun {
                    250.0
                } else if ground {
                    sky * 0.35
                } else {
                    sky
                };
                rgba.push(v.clamp(0.0, 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    rgba
}

fn ensure_mock_art(app: &mut App, state: &mut AppState) {
    let mut keys: Vec<String> = vec![state.host.media.art_key.clone()];
    keys.extend(state.host.online_friends.iter().map(|f| f.image_key.clone()));
    keys.extend(state.host.active_worlds.iter().map(|w| w.image_key.clone()));
    for key in keys {
        if key.is_empty() || state.main_textures.get(&key).is_some() {
            continue;
        }
        let parse = |prefix: &str| key.strip_prefix(prefix).and_then(|t| t.parse::<usize>().ok());
        let (w, h, rgba) = if let Some(n) = parse("mock:art:") {
            (256, 256, mock_art_rgba(n, 256))
        } else if let Some(n) = parse("mock:pfp:") {
            (96, 96, mock_pfp_rgba(n, 96))
        } else if let Some(n) = parse("mock:world:") {
            (144, 96, mock_world_rgba(n, 144, 96))
        } else {
            continue;
        };
        if let Ok(tex) = app.create_texture_rgba(w, h, &rgba) {
            state.main_textures.insert(app, key, tex);
        }
    }
}

fn demo_media_position(ctx: &DemoContext) -> f32 {
    let (.., duration) = DEMO_TRACKS[ctx.media_track % DEMO_TRACKS.len()];
    let elapsed = if ctx.media_playing {
        ctx.media_anchor.elapsed().as_secs_f32()
    } else {
        0.0
    };
    (ctx.media_base_secs + elapsed).min(duration as f32)
}

fn restart_demo_media_clock(ctx: &mut DemoContext, base_secs: f32) {
    ctx.media_base_secs = base_secs;
    ctx.media_anchor = std::time::Instant::now();
}

fn apply_demo_media(ctx: &mut DemoContext) {
    let track = ctx.media_track % DEMO_TRACKS.len();
    let (title, artist, source, duration) = DEMO_TRACKS[track];
    let position = demo_media_position(ctx) as u32;
    ctx.state.host.media = match ctx.media_mode {
        0 => MediaSnapshot {
            supported: true,
            has_session: true,
            title: String::from(title),
            artist: String::from(artist),
            source: String::from(source),
            playback_state: String::from(if ctx.media_playing { "Playing" } else { "Paused" }),
            art_key: format!("mock:art:{track}"),
            position_secs: position,
            duration_secs: duration,
            ..Default::default()
        },
        1 => MediaSnapshot {
            supported: true,
            ..Default::default()
        },
        _ => MediaSnapshot::default(),
    };
}

// Logical canvas sizes, mirroring MenuSurfaceHost (reference height 720 / 860 boosted to 800 / 960).
const MM_SIZE: (u32, u32) = (1280, 800);
const QM_SIZE: (u32, u32) = (860, 960);

struct SnapOpts {
    enabled: bool,
    surface: String,
    tab: Option<String>,
    qm_tab: Option<String>,
    user: Option<String>,
    user_tab: u8,
    locale: String,
    font_scale: f32,
    media: String,
    onboarding: bool,
    transparent: bool,
    out_dir: PathBuf,
}

impl Default for SnapOpts {
    fn default() -> Self {
        Self {
            enabled: false,
            surface: String::from("all"),
            tab: None,
            qm_tab: None,
            user: None,
            user_tab: 0,
            locale: String::from("en"),
            font_scale: 1.0,
            media: String::from("playing"),
            onboarding: false,
            transparent: false,
            out_dir: PathBuf::from("../.preview-shots"),
        }
    }
}

fn parse_snap_opts() -> SnapOpts {
    let mut opts = SnapOpts::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--snap" => opts.enabled = true,
            "--surface" => {
                if let Some(v) = args.next() {
                    opts.surface = v;
                }
            }
            "--tab" => {
                opts.tab = args.next();
            }
            "--qm-tab" => {
                opts.qm_tab = args.next();
            }
            "--user" => {
                opts.user = args.next();
            }
            "--user-tab" => {
                if let Some(v) = args.next().and_then(|v| v.parse::<u8>().ok()) {
                    opts.user_tab = v;
                }
            }
            "--locale" => {
                if let Some(v) = args.next() {
                    opts.locale = v;
                }
            }
            "--font-scale" => {
                if let Some(v) = args.next() {
                    if let Ok(s) = v.parse::<f32>() {
                        if s.is_finite() && s > 0.0 {
                            opts.font_scale = s.clamp(0.5, 2.0);
                        }
                    }
                }
            }
            "--media" => {
                if let Some(v) = args.next() {
                    opts.media = v;
                }
            }
            "--onboarding" => opts.onboarding = true,
            "--transparent" => opts.transparent = true,
            "--out" => {
                if let Some(v) = args.next() {
                    opts.out_dir = PathBuf::from(v);
                }
            }
            _ => {}
        }
    }
    opts
}

fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create_dir_all: {e}"))?;
    }
    let file = File::create(path).map_err(|e| format!("File::create({}): {e}", path.display()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("png write_header: {e}"))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| format!("png write_image_data: {e}"))?;
    Ok(())
}

fn render_surface_png(
    host: &mut OffscreenHost,
    state: &mut AppState,
    is_main: bool,
    width: u32,
    height: u32,
    clear_color: Color,
    out_path: &Path,
) -> Result<(), String> {
    let cfg = OffscreenSurfaceConfig::new(width, height)
        .scale_factor(1.0)
        .clear_color(clear_color);
    let sid = host
        .create_surface(cfg)
        .map_err(|e| format!("create_surface: {e}"))?;
    if let Some(s) = host.surface_mut(sid) {
        s.ui_mut().set_hud_hotkey_enabled(false);
        s.ui_mut().set_hud_visible(false);
    }

    let mut actions = Vec::new();
    for _ in 0..3 {
        actions.clear();
        host.step_frame_forced(sid, 0.016, |ui, app| {
            if is_main {
                ensure_mock_art(app, state);
                render_main_menu(ui, app, state, &mut actions);
            } else {
                render_quick_menu(ui, app, state, &mut actions);
            }
        })
        .map_err(|e| format!("step_frame_forced: {e}"))?;
    }

    let byte_len = host
        .surface(sid)
        .map(|s| s.rgba_byte_len())
        .ok_or_else(|| String::from("surface missing"))?;
    let mut rgba = vec![0u8; byte_len];
    host.read_pixels_rgba_into(sid, &mut rgba, false)
        .map_err(|e| format!("read_pixels_rgba_into: {e}"))?;
    let _ = host.make_not_current();

    write_png(out_path, width, height, &rgba)?;
    println!("{}", out_path.display());
    Ok(())
}

fn run_headless_snap(ctx: &mut DemoContext, opts: &SnapOpts) -> Result<(), String> {
    ctx.state.host.ui_language = opts.locale.clone();
    ctx.state.host.font_scale = opts.font_scale;
    ctx.state.host.mm_width = MM_SIZE.0;
    ctx.state.host.mm_height = MM_SIZE.1;
    ctx.state.host.qm_width = QM_SIZE.0;
    ctx.state.host.qm_height = QM_SIZE.1;

    match opts.media.as_str() {
        "playing" => {
            ctx.state.host.enable_media_metadata = true;
            ctx.media_mode = 0;
            apply_demo_media(ctx);
        }
        "empty" => {
            ctx.state.host.enable_media_metadata = true;
            ctx.media_mode = 1;
            apply_demo_media(ctx);
        }
        "off" => {
            ctx.state.host.enable_media_metadata = false;
            ctx.media_mode = 2;
            apply_demo_media(ctx);
        }
        _ => {}
    }

    if let Some(ref tab) = opts.tab {
        ctx.state.main_menu.active_tab = tab.clone();
    }
    if let Some(ref tab_id) = opts.qm_tab {
        let tab_id = if tab_id == "audio" {
            String::from(lumenic_cvr_ui::quick_audio::AUDIO_TAB_ID)
        } else {
            tab_id.clone()
        };
        handle_actions(ctx, vec![UiAction::UiLibSelectTab { tab_id }]);
    }
    if let Some(ref user_id) = opts.user {
        ctx.state.main_menu.user_detail_tab = opts.user_tab.into();
        handle_actions(
            ctx,
            vec![
                UiAction::SocialLoadUserDetail {
                    user_id: user_id.clone(),
                },
                UiAction::SocialLoadUserContent {
                    user_id: user_id.clone(),
                    kind: String::from("avatars"),
                },
                UiAction::SocialLoadUserContent {
                    user_id: user_id.clone(),
                    kind: String::from("props"),
                },
            ],
        );
    }
    if opts.onboarding {
        ctx.state.host.onboarding_completed = false;
        ctx.state.main_menu.onboarding_stage =
            lumenic_cvr_ui::state::OnboardingStage::SpotlightTour(0);
    }

    let clear = if opts.transparent {
        Color::TRANSPARENT
    } else {
        Color::rgb(12, 16, 24)
    };

    let mut host = OffscreenHost::new().map_err(|e| format!("OffscreenHost::new: {e}"))?;
    let tag = match (&opts.user, opts.tab.as_deref(), opts.qm_tab.as_deref()) {
        (Some(_), _, _) => format!("user{}", opts.user_tab),
        (None, t, Some(q)) => format!("{}_{q}", t.unwrap_or("home")),
        (None, t, None) => t.unwrap_or("home").to_string(),
    };

    if opts.surface == "main" || opts.surface == "all" {
        let filename = if opts.onboarding {
            format!("main_onboarding_{}.png", opts.locale)
        } else {
            format!("main_{}_{}.png", tag, opts.locale)
        };
        render_surface_png(
            &mut host,
            &mut ctx.state,
            true,
            MM_SIZE.0,
            MM_SIZE.1,
            clear,
            &opts.out_dir.join(filename),
        )?;
    }

    if opts.surface == "quick" || opts.surface == "all" {
        let filename = format!("quick_{}_{}.png", tag, opts.locale);
        render_surface_png(
            &mut host,
            &mut ctx.state,
            false,
            QM_SIZE.0,
            QM_SIZE.1,
            clear,
            &opts.out_dir.join(filename),
        )?;
    }

    Ok(())
}

fn main() {
    let opts = parse_snap_opts();
    let mut ctx = DemoContext {
        surface: DemoSurface::MainMenu,
        state: AppState {
            host: build_mock_host(),
            ..Default::default()
        },
        last_action: String::from("Mock host ready"),
        video_playing: true,
        video_volume: 75.0,
        video_pos: 84.0,
        video_loop: false,
        video_tab: 0,
        video_url: String::new(),
        video_queue: vec![
            (
                String::from("Synthwave ChilloutVR Mix"),
                String::from("Requested by Nova"),
            ),
            (
                String::from("Lofi Beats to Hang Out In VR"),
                String::from("Requested by Kairo"),
            ),
            (
                String::from("Cyberpunk Ambient Rain (4K)"),
                String::from("Requested by Luna"),
            ),
        ],
        media_mode: 0,
        media_track: 0,
        media_playing: true,
        media_base_secs: 84.0,
        media_anchor: std::time::Instant::now(),
    };
    apply_demo_media(&mut ctx);
    rebuild_demo_extensions(&mut ctx, false);

    if opts.enabled {
        if let Err(err) = run_headless_snap(&mut ctx, &opts) {
            eprintln!("snap failed: {err}");
            std::process::exit(1);
        }
        return;
    }

    let config = WindowConfig {
        title: String::from("LumenicMenu - Internal Preview"),
        width: 1360,
        height: 820,
        ..Default::default()
    };

    let _ = lumenic::run(config, LoopMode::Idle, move |ui, app| {
        render_demo(ui, app, &mut ctx);
    });
}

fn render_demo(ui: &mut UiContext, app: &mut App, ctx: &mut DemoContext) {
    let [vw, vh] = ui.viewport_size();
    if ctx.media_mode == 0 && ctx.media_playing {
        let pos = demo_media_position(ctx) as u32;
        if pos != ctx.state.host.media.position_secs {
            apply_demo_media(ctx);
        }
    }
    ensure_mock_art(app, &mut ctx.state);

    ui.col(|ui| {
        render_toolbar(ui, ctx);

        ui.col(|ui| {
            let avail_w = (vw - 24.0).max(320.0);
            let avail_h = (vh - 64.0).max(320.0);

            let (target_w, target_h) = match ctx.surface {
                DemoSurface::MainMenu => {
                    let (w, h) = (MM_SIZE.0 as f32, MM_SIZE.1 as f32);
                    let scale = (avail_w / w).min(avail_h / h).min(1.0);
                    (w * scale, h * scale)
                }
                DemoSurface::QuickMenu => {
                    let (w, h) = (QM_SIZE.0 as f32, QM_SIZE.1 as f32);
                    let scale = (avail_w / w).min(avail_h / h).min(1.0);
                    (w * scale, h * scale)
                }
            };

            ui.col(|ui| {
                let mut actions = Vec::new();
                match ctx.surface {
                    DemoSurface::MainMenu => {
                        render_main_menu(ui, app, &mut ctx.state, &mut actions);
                    }
                    DemoSurface::QuickMenu => {
                        render_quick_menu(ui, app, &mut ctx.state, &mut actions);
                    }
                }
                if !actions.is_empty() {
                    handle_actions(ctx, actions);
                }
            })
            .w(target_w)
            .h(target_h)
            .bg(Color::rgb(11, 13, 18))
            .bd(1.0, Color::rgba(148, 163, 184, 50))
            .r(10.0)
            .clip();
        })
        .grow(1.0)
        .w_frac(1.0)
        .center()
        .p(12.0);
    })
    .w_frac(1.0)
    .h_frac(1.0)
    .bg(Color::rgb(9, 11, 15));
}

fn toolbar_btn(ui: &mut UiContext, id: &str, label: &str, active: bool) -> bool {
    let bg = if active {
        Color::rgb(50, 29, 113)
    } else {
        Color::rgb(24, 28, 38)
    };
    let border = if active {
        Color::rgb(108, 79, 224)
    } else {
        Color::rgba(148, 163, 184, 45)
    };
    ui.btn_with(id, |ui| {
        ui.txt(label)
            .sz(12.0)
            .semibold()
            .fg(Color::rgb(230, 232, 238));
    })
    .px(10.0)
    .py(5.0)
    .bg(bg)
    .bd(1.0, border)
    .r(5.0)
    .clicked()
}

fn render_toolbar(ui: &mut UiContext, ctx: &mut DemoContext) {
    ui.row(|ui| {
        ui.txt("LumenicMenu WASM Demo")
            .sz(13.0)
            .semibold()
            .fg(Color::rgb(230, 232, 238));

        if toolbar_btn(
            ui,
            "demo_main_menu",
            "Main Menu (1280x800)",
            ctx.surface == DemoSurface::MainMenu,
        ) {
            ctx.surface = DemoSurface::MainMenu;
        }
        if toolbar_btn(
            ui,
            "demo_quick_menu",
            "Quick Menu (860x960)",
            ctx.surface == DemoSurface::QuickMenu,
        ) {
            ctx.surface = DemoSurface::QuickMenu;
        }

        if toolbar_btn(ui, "demo_vr", "VR Mode", ctx.state.host.is_vr) {
            ctx.state.host.is_vr = !ctx.state.host.is_vr;
        }
        let media_label = match ctx.media_mode {
            0 => "Media: Playing",
            1 => "Media: No Session",
            _ => "Media: Unsupported",
        };
        if toolbar_btn(ui, "demo_media_mode", media_label, ctx.media_mode != 0) {
            ctx.media_mode = (ctx.media_mode + 1) % 3;
            apply_demo_media(ctx);
        }
        if toolbar_btn(
            ui,
            "demo_onboarding",
            "Onboarding",
            lumenic_cvr_ui::onboarding::is_active(&ctx.state),
        ) {
            ctx.surface = DemoSurface::MainMenu;
            lumenic_cvr_ui::onboarding::start_onboarding(&mut ctx.state);
        }

        ui.row(|ui| {
            let presets: [(&str, (u8, u8, u8), (u8, u8, u8)); 4] = [
                ("Violet", (168, 85, 247), (56, 189, 248)),
                ("Cyan", (56, 189, 248), (129, 140, 248)),
                ("Emerald", (52, 211, 153), (56, 189, 248)),
                ("Amber", (251, 191, 36), (244, 114, 182)),
            ];
            for (name, c1, c2) in presets {
                let is_cur = ctx.state.host.accent_r == c1.0
                    && ctx.state.host.accent_g == c1.1
                    && ctx.state.host.accent_b == c1.2;
                if toolbar_btn(ui, &format!("demo_accent_{name}"), name, is_cur) {
                    ctx.state.host.colorize_menu = true;
                    ctx.state.host.accent_r = c1.0;
                    ctx.state.host.accent_g = c1.1;
                    ctx.state.host.accent_b = c1.2;
                    ctx.state.host.accent2_r = c2.0;
                    ctx.state.host.accent2_g = c2.1;
                    ctx.state.host.accent2_b = c2.2;
                }
            }
        })
        .gap(6.0);

        ui.col(|_| {}).grow(1.0);

        ui.txt(&ctx.last_action)
            .sz(11.0)
            .fg(Color::rgb(148, 163, 184))
            .ellipsis();
    })
    .w_frac(1.0)
    .h(44.0)
    .px(14.0)
    .gap(8.0)
    .center()
    .bg(Color::rgb(15, 17, 23))
    .bd(1.0, Color::rgba(148, 163, 184, 38));
}

fn handle_actions(ctx: &mut DemoContext, actions: Vec<UiAction>) {
    for action in actions {
        match action {
            UiAction::ToggleMute => {
                ctx.state.host.is_muted = !ctx.state.host.is_muted;
                ctx.last_action = format!("Muted: {}", ctx.state.host.is_muted);
            }
            UiAction::MediaPrev => {
                ctx.media_track = (ctx.media_track + DEMO_TRACKS.len() - 1) % DEMO_TRACKS.len();
                ctx.media_playing = true;
                restart_demo_media_clock(ctx, 0.0);
                apply_demo_media(ctx);
                ctx.last_action = String::from("Media: previous");
            }
            UiAction::MediaNext => {
                ctx.media_track = (ctx.media_track + 1) % DEMO_TRACKS.len();
                ctx.media_playing = true;
                restart_demo_media_clock(ctx, 0.0);
                apply_demo_media(ctx);
                ctx.last_action = String::from("Media: next");
            }
            UiAction::MediaPlayPause => {
                let pos = demo_media_position(ctx);
                ctx.media_playing = !ctx.media_playing;
                restart_demo_media_clock(ctx, pos);
                apply_demo_media(ctx);
                ctx.last_action = format!("Media playing: {}", ctx.media_playing);
            }
            UiAction::SetEnableMediaMetadata { enabled } => {
                ctx.state.host.enable_media_metadata = enabled;
                ctx.media_mode = if enabled { 0 } else { 2 };
                apply_demo_media(ctx);
                ctx.last_action = format!("Media metadata: {enabled}");
            }
            UiAction::ToggleFlight => {
                if ctx.state.host.flight_allowed {
                    ctx.state.host.is_flying = !ctx.state.host.is_flying;
                    ctx.last_action = format!("Flight: {}", ctx.state.host.is_flying);
                }
            }
            UiAction::ToggleSeatedOrRecalibrate => {
                ctx.state.host.is_seated = !ctx.state.host.is_seated;
                ctx.last_action = format!("Seated: {}", ctx.state.host.is_seated);
            }
            UiAction::ToggleFullBody => {
                ctx.state.host.fbt_enabled = !ctx.state.host.fbt_enabled;
                ctx.last_action = format!("FBT: {}", ctx.state.host.fbt_enabled);
            }
            UiAction::ToggleCamera => {
                ctx.state.host.camera_open = !ctx.state.host.camera_open;
                ctx.last_action = format!("Camera: {}", ctx.state.host.camera_open);
            }
            UiAction::ToggleMirror { .. } => {
                ctx.state.host.mirror_open = !ctx.state.host.mirror_open;
                ctx.last_action = format!("Mirror: {}", ctx.state.host.mirror_open);
            }
            UiAction::SetAudioVolume { key, value } => {
                let v = value.clamp(0, ctx.state.host.audio.max);
                let idx = match key.as_str() {
                    "AudioMasterLevel" => Some(0),
                    "AudioPlayerVoiceLevel" => Some(1),
                    "AudioAvatarLevel" => Some(2),
                    "AudioPropLevel" => Some(3),
                    "AudioWorldSFXLevel" => Some(4),
                    "AudioVideoPlayerLevel" => Some(5),
                    _ => None,
                };
                if let Some(i) = idx {
                    ctx.state.host.audio.levels[i] = v;
                }
                ctx.last_action = format!("Volume {key}: {v}%");
            }
            UiAction::SetFontScale { scale } => {
                ctx.state.host.font_scale = scale.clamp(0.5, 2.5);
                ctx.last_action = format!("Font Scale: {:.0}%", ctx.state.host.font_scale * 100.0);
            }
            UiAction::SetUiLanguage { code } => {
                ctx.state.host.ui_language = code.clone();
                lumenic_cvr_ui::i18n::set_active_locale(&code);
                ctx.last_action = format!("Language: {code}");
            }
            UiAction::SetOnboardingCompleted { completed } => {
                ctx.state.host.onboarding_completed = completed;
                ctx.last_action = format!("Onboarding completed: {completed}");
            }
            UiAction::AcceptDisclaimer => {
                ctx.state.host.disclaimer_accepted = true;
                ctx.last_action = String::from("Disclaimer accepted");
            }
            UiAction::SwitchTourSurface { surface } => {
                ctx.surface = if surface == "quick" {
                    DemoSurface::QuickMenu
                } else {
                    DemoSurface::MainMenu
                };
                ctx.last_action = format!("Tour surface: {surface}");
            }
            UiAction::SetColorizeMenu { enabled } => {
                ctx.state.host.colorize_menu = enabled;
                ctx.last_action = format!("Colorize Menu: {enabled}");
            }
            UiAction::ExtSelectTab { surface, tab_id } => {
                if surface == "quick" {
                    let open = !tab_id.is_empty();
                    rebuild_demo_extensions(ctx, open);
                    ctx.last_action = format!("Ext tab (quick): {tab_id}");
                }
                if surface == "main" {
                    let open = !tab_id.is_empty();
                    rebuild_demo_extensions(ctx, open);
                    ctx.state.extensions.mm_active_page = ctx.state.extensions.qm_active_page.clone();
                    ctx.last_action = format!("Ext tab (main): {tab_id}");
                }
            }
            UiAction::ExtEvent {
                node_id,
                float_val,
                string_val,
                ..
            } => {
                match node_id.as_str() {
                    "vp_play" => ctx.video_playing = !ctx.video_playing,
                    "vp_loop" => ctx.video_loop = !ctx.video_loop,
                    "vp_scrub" => ctx.video_pos = float_val.clamp(0.0, 225.0),
                    "vp_vol" => ctx.video_volume = float_val.clamp(0.0, 100.0),
                    "vp_tabs" => ctx.video_tab = float_val.round() as usize,
                    "vp_url" => ctx.video_url = string_val,
                    "vp_add" => {
                        let title = if ctx.video_url.trim().is_empty() {
                            String::from("New Queued Video")
                        } else {
                            ctx.video_url.trim().to_owned()
                        };
                        ctx.video_queue
                            .push((title, String::from("Requested by You")));
                        ctx.video_url.clear();
                    }
                    "vp_open" => {
                        rebuild_demo_extensions(ctx, true);
                        return;
                    }
                    other if other.starts_with("vp_rm_") => {
                        if let Ok(idx) = other["vp_rm_".len()..].parse::<usize>() {
                            if idx < ctx.video_queue.len() {
                                ctx.video_queue.remove(idx);
                            }
                        }
                    }
                    _ => {}
                }
                let is_open = ctx.state.extensions.qm_active_page.is_some();
                rebuild_demo_extensions(ctx, is_open);
                ctx.last_action = format!("Ext event: {node_id}");
            }
            UiAction::OpenMainMenuPage { page } => {
                ctx.surface = DemoSurface::MainMenu;
                ctx.state.main_menu.active_tab = page.clone();
                ctx.last_action = format!("Opened Main Menu: {page}");
            }
            UiAction::NotificationDismiss { message_id } => {
                ctx.state.host.notifications.retain(|n| n.id != message_id);
                ctx.last_action = String::from("Dismissed notification");
            }
            UiAction::NotificationButtonClick { button_id } => {
                ctx.state
                    .host
                    .notifications
                    .retain(|n| !n.buttons.iter().any(|b| b.id == button_id));
                ctx.last_action = format!("Notification action: {button_id}");
            }
            UiAction::CvrSetBool { key, value } => {
                if let Some(item) = ctx
                    .state
                    .host
                    .cvr_settings
                    .items
                    .iter_mut()
                    .find(|i| i.key == key)
                {
                    item.bool_val = value;
                }
                ctx.last_action = format!("Setting {key} = {value}");
            }
            UiAction::CvrSetInt { key, value } => {
                if let Some(item) = ctx
                    .state
                    .host
                    .cvr_settings
                    .items
                    .iter_mut()
                    .find(|i| i.key == key)
                {
                    item.int_val = value;
                }
                ctx.last_action = format!("Setting {key} = {value}");
            }
            UiAction::CvrSetFloat { key, value } => {
                if let Some(item) = ctx
                    .state
                    .host
                    .cvr_settings
                    .items
                    .iter_mut()
                    .find(|i| i.key == key)
                {
                    item.float_val = value;
                }
                ctx.last_action = format!("Setting {key} = {value:.2}");
            }
            UiAction::CvrSetString { key, value } => {
                if let Some(item) = ctx
                    .state
                    .host
                    .cvr_settings
                    .items
                    .iter_mut()
                    .find(|i| i.key == key)
                {
                    item.str_val = value.clone();
                }
                ctx.last_action = format!("Setting {key} = {value}");
            }
            UiAction::UixSetBool {
                category,
                entry,
                value,
            } => {
                if let Some(cat) = ctx
                    .state
                    .host
                    .uix_categories
                    .iter_mut()
                    .find(|c| c.id == category)
                {
                    if let Some(e) = cat.entries.iter_mut().find(|e| e.id == entry) {
                        e.bool_val = value;
                    }
                }
                ctx.last_action = format!("UIX {entry} = {value}");
            }
            UiAction::UixSetNumber {
                category,
                entry,
                value,
                ..
            } => {
                if let Some(cat) = ctx
                    .state
                    .host
                    .uix_categories
                    .iter_mut()
                    .find(|c| c.id == category)
                {
                    if let Some(e) = cat.entries.iter_mut().find(|e| e.id == entry) {
                        e.num_val = value;
                    }
                }
                ctx.last_action = format!("UIX {entry} = {value:.0}");
            }
            UiAction::UixSetEnum {
                category,
                entry,
                index,
            } => {
                if let Some(cat) = ctx
                    .state
                    .host
                    .uix_categories
                    .iter_mut()
                    .find(|c| c.id == category)
                {
                    if let Some(e) = cat.entries.iter_mut().find(|e| e.id == entry) {
                        e.enum_index = index;
                    }
                }
                ctx.last_action = format!("UIX {entry} index = {index}");
            }
            UiAction::ContentTogglePin { kind, id } => {
                let name = find_content_name(&ctx.state.host.content, &kind, &id);
                let pinned = &mut ctx.state.host.content.pinned_items;
                if let Some(pos) = pinned.iter().position(|p| p.kind == kind && p.id == id) {
                    pinned.remove(pos);
                    ctx.last_action = format!("Unpinned {kind} {id}");
                } else if pinned.len() < 60 {
                    pinned.push(PinnedContentItem {
                        kind,
                        id,
                        name,
                        image_key: String::new(),
                    });
                    ctx.last_action = String::from("Pinned item");
                }
            }
            UiAction::ContentUnpin { kind, id } => {
                ctx.state
                    .host
                    .content
                    .pinned_items
                    .retain(|p| !(p.kind == kind && p.id == id));
                ctx.last_action = format!("Unpinned {id}");
            }
            UiAction::ContentLoadDetail { kind, id } => {
                let name = find_content_name(&ctx.state.host.content, &kind, &id);
                ctx.state.host.content.detail = Some(ContentDetailSnapshot {
                    kind: kind.clone(),
                    id: id.clone(),
                    name,
                    description: String::from(
                        "Mock item preview inside the LumenicMenu WebAssembly demo.",
                    ),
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
                });
                ctx.last_action = format!("Opened {kind} detail");
            }
            UiAction::ContentCloseDetail => {
                ctx.state.host.content.detail = None;
            }
            UiAction::QmOpenWorldDetails { world_id } => {
                ctx.surface = DemoSurface::MainMenu;
                ctx.state.main_menu.active_tab = String::from("worlds");
                handle_actions(
                    ctx,
                    vec![UiAction::ContentLoadDetail {
                        kind: String::from("world"),
                        id: world_id,
                    }],
                );
            }
            UiAction::ContentGlobalSearch { query } => {
                let q = query.trim().to_lowercase();
                ctx.state.host.content.search_query = query.clone();
                let mut results = Vec::new();
                for w in &ctx.state.host.content.worlds.items {
                    if q.is_empty() || w.name.to_lowercase().contains(&q) {
                        results.push(SearchResultItem {
                            id: w.id.clone(),
                            name: w.name.clone(),
                            kind: String::from("world"),
                            image_key: String::new(),
                        });
                    }
                }
                for a in &ctx.state.host.content.avatars.items {
                    if q.is_empty() || a.name.to_lowercase().contains(&q) {
                        results.push(SearchResultItem {
                            id: a.id.clone(),
                            name: a.name.clone(),
                            kind: String::from("avatar"),
                            image_key: String::new(),
                        });
                    }
                }
                for p in &ctx.state.host.content.props.items {
                    if q.is_empty() || p.name.to_lowercase().contains(&q) {
                        results.push(SearchResultItem {
                            id: p.id.clone(),
                            name: p.name.clone(),
                            kind: String::from("prop"),
                            image_key: String::new(),
                        });
                    }
                }
                ctx.state.host.content.search_results = results;
                ctx.last_action = format!("Search: {query}");
            }
            UiAction::SocialLoadUserDetail { user_id } => {
                let friend = ctx
                    .state
                    .host
                    .social
                    .friends
                    .iter()
                    .find(|f| f.id == user_id);
                let player = ctx
                    .state
                    .host
                    .social
                    .instance_players
                    .iter()
                    .find(|p| p.id == user_id);
                let name = friend
                    .map(|f| f.name.clone())
                    .or_else(|| player.map(|p| p.name.clone()))
                    .unwrap_or_else(|| String::from("Player"));
                ctx.state.host.social.user_detail = Some(UserDetailSnapshot {
                    id: user_id.clone(),
                    name,
                    rank: player
                        .map(|p| p.rank.clone())
                        .unwrap_or_else(|| String::from("Community Guide")),
                    pronouns: String::from("they/them"),
                    bio: String::from("Mock user profile in the LumenicMenu WASM demo."),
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
                });
                ctx.last_action = format!("Opened user {user_id}");
            }
            UiAction::SocialLoadUserContent { user_id, kind } => {
                if let Some(detail) = ctx
                    .state
                    .host
                    .social
                    .user_detail
                    .as_mut()
                    .filter(|detail| detail.id == user_id)
                {
                    let bucket = match kind.as_str() {
                        "avatars" => &mut detail.content_avatars,
                        "worlds" => &mut detail.content_worlds,
                        "props" => &mut detail.content_props,
                        _ => return,
                    };
                    let (prefix, names, icon) = match kind.as_str() {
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
                    *bucket = UserContentBucket {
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
                    };
                }
                ctx.last_action = format!("Loaded public {kind} for {user_id}");
            }
            UiAction::SocialCloseUserDetail => {
                ctx.state.host.social.user_detail = None;
            }
            UiAction::SocialSetPlayerMute { muted, .. } => {
                if let Some(u) = ctx.state.host.social.user_detail.as_mut() {
                    u.is_muted = muted;
                }
            }
            UiAction::SocialSetBlocked { blocked, .. } => {
                if let Some(u) = ctx.state.host.social.user_detail.as_mut() {
                    u.is_blocked = blocked;
                }
            }
            UiAction::SocialSetPlayerVolume { volume, .. } => {
                if let Some(u) = ctx.state.host.social.user_detail.as_mut() {
                    u.voice_volume = volume;
                }
            }
            UiAction::UiLibSelectTab { tab_id } => {
                ctx.state.extensions.qm_active_page = None;
                for t in &mut ctx.state.host.uilib.tabs {
                    t.active = t.id == tab_id;
                }
                if tab_id == "mod:lumenic" {
                    ctx.state.host.uilib.active_page = Some(mock_uilib_mod_page(&ctx.state.host));
                } else {
                    ctx.state.host.uilib.active_page = None;
                }
                ctx.last_action = format!("UILib tab: {tab_id}");
            }
            UiAction::UiLibToggleCategory { category_id } => {
                if let Some(page) = ctx.state.host.uilib.active_page.as_mut() {
                    if let Some(cat) = page.categories.iter_mut().find(|c| c.id == category_id) {
                        cat.collapsed = !cat.collapsed;
                    }
                }
            }
            UiAction::UiLibToggle { element_id, value } => {
                if let Some(page) = ctx.state.host.uilib.active_page.as_mut() {
                    for cat in &mut page.categories {
                        if let Some(el) = cat.elements.iter_mut().find(|e| e.id == element_id) {
                            el.bool_val = value;
                        }
                    }
                }
                ctx.last_action = format!("UILib toggle {element_id} = {value}");
            }
            UiAction::UiLibSlider {
                element_id,
                value,
                reset,
            } => {
                if let Some(page) = ctx.state.host.uilib.active_page.as_mut() {
                    for el in &mut page.top_sliders {
                        if el.id == element_id {
                            el.float_val = if reset { el.default_val } else { value };
                        }
                    }
                }
            }
            UiAction::UiLibClick { element_id } => {
                if element_id == "uilib_toast_btn" {
                    ctx.state.host.uilib.toast =
                        String::from("Mock UILib toast triggered from WASM demo");
                } else if element_id == "uilib_modal_btn" {
                    ctx.state.host.uilib.modal = Some(UiLibModalSnapshot {
                        kind: String::from("confirm"),
                        title: String::from("Mock Confirmation"),
                        body: String::from("This is a simulated UILib confirmation modal."),
                        yes_text: String::from("Confirm"),
                        no_text: String::from("Cancel"),
                        revision: 1,
                        ..Default::default()
                    });
                }
                ctx.last_action = format!("UILib click: {element_id}");
            }
            UiAction::UiLibModalConfirm { .. }
            | UiAction::UiLibModalNoticeOk
            | UiAction::UiLibModalSelectOption { .. }
            | UiAction::UiLibModalNumberSubmit { .. }
            | UiAction::UiLibModalDismiss => {
                ctx.state.host.uilib.modal = None;
            }
            UiAction::AvatarSetParam { param, value } => {
                if let Some(e) = ctx
                    .state
                    .host
                    .avatar_settings
                    .entries
                    .iter_mut()
                    .find(|e| e.param == param)
                {
                    e.val_x = value;
                }
                ctx.last_action = format!("Avatar param {param} = {value:.2}");
            }
            UiAction::AvatarSetHeight { height } => {
                ctx.state.host.avatar_settings.avatar_height = height;
            }
            UiAction::AvatarResetHeight => {
                ctx.state.host.avatar_settings.avatar_height =
                    ctx.state.host.avatar_settings.initial_height;
            }
            UiAction::AvatarLoadProfile { profile, mode } => {
                if mode == "preview"
                    || (mode.is_empty() && !ctx.state.host.avatar_settings.auto_apply)
                {
                    ctx.state.host.avatar_settings.staged_profile = profile.clone();
                    ctx.state.host.avatar_settings.has_staged = true;
                    ctx.last_action = format!("Previewing avatar profile: {profile}");
                } else {
                    ctx.state.host.avatar_settings.current_profile = profile.clone();
                    ctx.state.host.avatar_settings.staged_profile.clear();
                    ctx.state.host.avatar_settings.has_staged = false;
                    ctx.last_action = format!("Loaded avatar profile: {profile}");
                }
            }
            UiAction::AvatarSaveProfile { profile } => {
                if !ctx
                    .state
                    .host
                    .avatar_settings
                    .profiles
                    .iter()
                    .any(|saved| saved == &profile)
                {
                    ctx.state
                        .host
                        .avatar_settings
                        .profiles
                        .push(profile.clone());
                }
                ctx.state.host.avatar_settings.current_profile = profile.clone();
                ctx.last_action = format!("Saved avatar profile: {profile}");
            }
            UiAction::AvatarDeleteProfile { profile } => {
                ctx.state
                    .host
                    .avatar_settings
                    .profiles
                    .retain(|saved| saved != &profile);
                ctx.last_action = format!("Deleted avatar profile: {profile}");
            }
            UiAction::AvatarReorderProfiles { profiles } => {
                ctx.state.host.avatar_settings.profiles = profiles;
                ctx.last_action = String::from("Reordered avatar profiles");
            }
            UiAction::SetQmPresetConfirmMode { mode } => {
                ctx.state.host.qm_preset_confirm_mode = mode;
            }
            UiAction::SetPanelOpacity { opacity } => {
                ctx.state.host.panel_opacity = opacity.clamp(0.5, 1.0);
            }
            UiAction::SetCursorGlow { enabled } => {
                ctx.state.host.cursor_glow = enabled;
            }
            UiAction::ToggleUiClickSounds => {
                ctx.state.host.ui_click_sounds = !ctx.state.host.ui_click_sounds;
            }
            UiAction::SetUiClickVolume { volume } => {
                ctx.state.host.ui_click_volume = volume.clamp(0.0, 1.0);
                ctx.last_action = format!("UI Click Volume: {:.0}%", ctx.state.host.ui_click_volume * 100.0);
            }
            UiAction::SetUiSoundPack { pack } => {
                ctx.state.host.ui_sound_pack = pack;
            }
            UiAction::SetMaxRefreshHz { hz } => {
                ctx.state.host.max_refresh_hz = hz.clamp(15, 144) as u32;
            }
            UiAction::SetTileOrder { target, order } => {
                if target == "qm" {
                    ctx.state.host.qm_quick_actions_order = order;
                } else if target == "mm" {
                    ctx.state.host.mm_quick_tools_order = order;
                }
            }
            _ => {}
        }
    }
}

fn find_content_name(content: &ContentBrowserSnapshot, kind: &str, id: &str) -> String {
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

fn mock_uilib_mod_page(host: &HostStateSnapshot) -> UiLibPageSnapshot {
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

fn build_mock_host() -> HostStateSnapshot {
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
        date_text: String::from("Mon, Nov 23"),
        fps: 120,
        game_ping: 24,
        voice_ping: 18,
        flight_allowed: true,
        fbt_available: true,
        audio: lumenic_cvr_ui::state::AudioMix {
            levels: [85, 90, 40, 55, 60, 65],
            focus_mode: true,
            ..Default::default()
        },
        colorize_menu: false,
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
                    id: String::from(lumenic_cvr_ui::quick_audio::AUDIO_TAB_ID),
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
                    is_online: true,
                    is_connected: true,
                    instance_id: String::from("inst-9"),
                    instance_name: String::from("Rainy Rooftop #1042"),
                    ..Default::default()
                },
                FriendEntryItem {
                    id: String::from("u-2"),
                    name: String::from("Maren"),
                    is_online: true,
                    is_connected: true,
                    instance_id: String::from("inst-1"),
                    instance_name: String::from("Obsidian Loft #4821"),
                    ..Default::default()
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
                    id: String::from("u-4"),
                    name: String::from("Nori"),
                    is_online: false,
                    is_connected: false,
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
                    category: String::from("Graphics"),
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
                    category: String::from("Graphics"),
                    group: String::from("Rendering"),
                    kind: String::from("bool"),
                    bool_val: true,
                    ..Default::default()
                },
                CvrSettingItem {
                    key: String::from("AudioVoiceVolume"),
                    label: String::from("Player Voice Volume"),
                    tooltip: String::from("Incoming voice chat volume"),
                    category: String::from("Audio"),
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
                    category: String::from("Audio"),
                    group: String::from("Microphone"),
                    kind: String::from("bool"),
                    bool_val: true,
                    ..Default::default()
                },
                CvrSettingItem {
                    key: String::from("VrComfortTurning"),
                    label: String::from("Snap Turning"),
                    tooltip: String::from("Use discrete snap angles instead of smooth turn"),
                    category: String::from("VR"),
                    group: String::from("Locomotion"),
                    kind: String::from("bool"),
                    bool_val: false,
                    ..Default::default()
                },
                CvrSettingItem {
                    key: String::from("SafetyNameplates"),
                    label: String::from("Show Nameplates"),
                    tooltip: String::from("Display floating player nameplates"),
                    category: String::from("Safety"),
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

fn rebuild_demo_extensions(ctx: &mut DemoContext, open_video_tab: bool) {
    use lumenic_cvr_ui::ext::{
        ExtNode, ExtNodeStyle, ExtPageSnapshot, ExtSectionPatch, ExtSlotEntry, ExtTabSnapshot,
    };

    let fmt_time = |s: f32| -> String {
        let secs = s.max(0.0).round() as i32;
        format!("{:02}:{:02}", secs / 60, secs % 60)
    };

    ctx.state.extensions.qm_tabs = vec![
        ExtTabSnapshot {
            ext_id: String::from("hub:lumenic.mods"),
            id: String::from("index"),
            label: String::from("Extensions"),
            icon: String::from("extension"),
            icon_key: String::new(),
            badge: String::new(),
        },
        ExtTabSnapshot {
            ext_id: String::from("demo_video"),
            id: String::from("remote"),
            label: String::from("Video"),
            icon: String::from("smart_display"),
            icon_key: String::new(),
            badge: if ctx.video_queue.is_empty() {
                String::new()
            } else {
                ctx.video_queue.len().to_string()
            },
        },
    ];

    ctx.state.extensions.mm_tabs = ctx.state.extensions.qm_tabs.clone();

    // Compact Now Playing banner mounted on qm.home.banner
    let banner_node = ExtNode {
        kind: String::from("card"),
        style: ExtNodeStyle {
            px: Some(10.0),
            py: Some(6.0),
            ..Default::default()
        },
        children: vec![ExtNode {
            kind: String::from("row"),
            style: ExtNodeStyle {
                align: String::from("center"),
                gap: Some(8.0),
                ..Default::default()
            },
            children: vec![
                ExtNode {
                    kind: String::from("icon"),
                    icon: String::from("smart_display"),
                    size: Some(16.0),
                    fg: String::from("accent"),
                    ..Default::default()
                },
                ExtNode {
                    kind: String::from("col"),
                    style: ExtNodeStyle {
                        grow: Some(1.0),
                        gap: Some(3.0),
                        ..Default::default()
                    },
                    children: vec![
                        ExtNode {
                            kind: String::from("text"),
                            text: format!(
                                "Now Playing: Synthwave Mix ({} / 03:45)",
                                fmt_time(ctx.video_pos)
                            ),
                            size: Some(11.0),
                            weight: String::from("semibold"),
                            ellipsis: true,
                            ..Default::default()
                        },
                        ExtNode {
                            kind: String::from("progress"),
                            value: ctx.video_pos,
                            min: 0.0,
                            max: 225.0,
                            style: ExtNodeStyle {
                                h: Some(4.0),
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                ExtNode {
                    kind: String::from("button"),
                    id: String::from("vp_play"),
                    icon: String::from(if ctx.video_playing {
                        "pause"
                    } else {
                        "play_arrow"
                    }),
                    variant: String::from("accent"),
                    ..Default::default()
                },
                ExtNode {
                    kind: String::from("button"),
                    id: String::from("vp_open"),
                    text: String::from("Remote"),
                    icon: String::from("open_in_new"),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }],
        ..Default::default()
    };

    ctx.state.extensions.sections.insert(
        String::from("qm.home.banner"),
        ExtSectionPatch {
            inside_end: vec![ExtSlotEntry {
                ext_id: String::from("demo_video"),
                slot_id: String::from("banner"),
                root: banner_node,
            }],
            ..Default::default()
        },
    );

    if !open_video_tab {
        ctx.state.extensions.qm_active_page = None;
        return;
    }

    let mut queue_rows = Vec::new();
    for (idx, (title, req)) in ctx.video_queue.iter().enumerate() {
        queue_rows.push(ExtNode {
            kind: String::from("row"),
            style: ExtNodeStyle {
                align: String::from("center"),
                gap: Some(8.0),
                px: Some(9.0),
                py: Some(6.0),
                bg: String::from("card_inner"),
                radius: Some(6.0),
                ..Default::default()
            },
            children: vec![
                ExtNode {
                    kind: String::from("col"),
                    style: ExtNodeStyle {
                        grow: Some(1.0),
                        gap: Some(1.5),
                        ..Default::default()
                    },
                    children: vec![
                        ExtNode {
                            kind: String::from("text"),
                            text: title.clone(),
                            size: Some(11.5),
                            weight: String::from("semibold"),
                            ellipsis: true,
                            ..Default::default()
                        },
                        ExtNode {
                            kind: String::from("text"),
                            text: req.clone(),
                            size: Some(10.0),
                            fg: String::from("muted"),
                            ellipsis: true,
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                ExtNode {
                    kind: String::from("button"),
                    id: format!("vp_rm_{idx}"),
                    icon: String::from("delete"),
                    variant: String::from("danger"),
                    ..Default::default()
                },
            ],
            ..Default::default()
        });
    }

    let tab_body = if ctx.video_tab == 0 {
        ExtNode {
            kind: String::from("scroll"),
            id: String::from("vp_queue_scroll"),
            hide_scrollbar: true,
            style: ExtNodeStyle {
                grow: Some(1.0),
                gap: Some(5.0),
                ..Default::default()
            },
            children: queue_rows,
            ..Default::default()
        }
    } else {
        ExtNode {
            kind: String::from("col"),
            style: ExtNodeStyle {
                grow: Some(1.0),
                gap: Some(6.0),
                ..Default::default()
            },
            children: vec![
                ExtNode {
                    kind: String::from("toggle"),
                    id: String::from("vp_loop"),
                    text: String::from("Loop Current Track"),
                    icon: String::from("repeat"),
                    active: ctx.video_loop,
                    ..Default::default()
                },
                ExtNode {
                    kind: String::from("row"),
                    style: ExtNodeStyle {
                        align: String::from("center"),
                        gap: Some(8.0),
                        ..Default::default()
                    },
                    children: vec![
                        ExtNode {
                            kind: String::from("text"),
                            text: String::from("Playback Speed"),
                            size: Some(11.5),
                            weight: String::from("semibold"),
                            style: ExtNodeStyle {
                                grow: Some(1.0),
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                        ExtNode {
                            kind: String::from("dropdown"),
                            id: String::from("vp_speed"),
                            options: vec![
                                String::from("0.5x"),
                                String::from("0.75x"),
                                String::from("1.0x"),
                                String::from("1.25x"),
                                String::from("1.5x"),
                                String::from("2.0x"),
                            ],
                            selected_index: 2,
                            style: ExtNodeStyle {
                                w: Some(120.0),
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
            ],
            ..Default::default()
        }
    };

    ctx.state.extensions.qm_active_page = Some(ExtPageSnapshot {
        ext_id: String::from("demo_video"),
        tab_id: String::from("remote"),
        page_id: String::from("remote"),
        title: String::from("VideoPlayer Remote"),
        subtitle: String::from("LumenicMenu.Api Demo Extension"),
        can_go_back: false,
        hide_header: false,
        header_actions: Vec::new(),
        root: ExtNode {
            kind: String::from("col"),
            style: ExtNodeStyle {
                grow: Some(1.0),
                gap: Some(8.0),
                ..Default::default()
            },
            children: vec![
                ExtNode {
                    kind: String::from("card"),
                    children: vec![
                        ExtNode {
                            kind: String::from("row"),
                            style: ExtNodeStyle {
                                align: String::from("center"),
                                gap: Some(10.0),
                                ..Default::default()
                            },
                            children: vec![
                                ExtNode {
                                    kind: String::from("image"),
                                    image_key: String::from("ext:demo_thumb"),
                                    icon: String::from("smart_display"),
                                    size: Some(26.0),
                                    style: ExtNodeStyle {
                                        w: Some(112.0),
                                        h: Some(64.0),
                                        radius: Some(6.0),
                                        ..Default::default()
                                    },
                                    ..Default::default()
                                },
                                ExtNode {
                                    kind: String::from("col"),
                                    style: ExtNodeStyle {
                                        grow: Some(1.0),
                                        gap: Some(4.0),
                                        ..Default::default()
                                    },
                                    children: vec![
                                        ExtNode {
                                            kind: String::from("row"),
                                            style: ExtNodeStyle {
                                                align: String::from("center"),
                                                gap: Some(6.0),
                                                ..Default::default()
                                            },
                                            children: vec![
                                                ExtNode {
                                                    kind: String::from("text"),
                                                    text: String::from("Synthwave ChilloutVR Mix"),
                                                    size: Some(13.0),
                                                    weight: String::from("bold"),
                                                    ellipsis: true,
                                                    style: ExtNodeStyle {
                                                        grow: Some(1.0),
                                                        ..Default::default()
                                                    },
                                                    ..Default::default()
                                                },
                                                ExtNode {
                                                    kind: String::from("badge"),
                                                    text: String::from(if ctx.video_playing {
                                                        "Playing"
                                                    } else {
                                                        "Paused"
                                                    }),
                                                    fg: String::from(if ctx.video_playing {
                                                        "emerald"
                                                    } else {
                                                        "amber"
                                                    }),
                                                    ..Default::default()
                                                },
                                            ],
                                            ..Default::default()
                                        },
                                        ExtNode {
                                            kind: String::from("slider"),
                                            id: String::from("vp_scrub"),
                                            text: format!("{} / 03:45", fmt_time(ctx.video_pos)),
                                            value: ctx.video_pos,
                                            min: 0.0,
                                            max: 225.0,
                                            step: 1.0,
                                            style: ExtNodeStyle {
                                                w_frac: Some(1.0),
                                                ..Default::default()
                                            },
                                            ..Default::default()
                                        },
                                    ],
                                    ..Default::default()
                                },
                            ],
                            ..Default::default()
                        },
                        ExtNode {
                            kind: String::from("row"),
                            style: ExtNodeStyle {
                                align: String::from("center"),
                                gap: Some(6.0),
                                ..Default::default()
                            },
                            children: vec![
                                ExtNode {
                                    kind: String::from("button"),
                                    id: String::from("vp_play"),
                                    text: String::from(if ctx.video_playing {
                                        "Pause"
                                    } else {
                                        "Play"
                                    }),
                                    icon: String::from(if ctx.video_playing {
                                        "pause"
                                    } else {
                                        "play_arrow"
                                    }),
                                    variant: String::from("accent"),
                                    ..Default::default()
                                },
                                ExtNode {
                                    kind: String::from("slider"),
                                    id: String::from("vp_vol"),
                                    text: format!("Vol {:.0}%", ctx.video_volume),
                                    value: ctx.video_volume,
                                    min: 0.0,
                                    max: 100.0,
                                    step: 1.0,
                                    style: ExtNodeStyle {
                                        grow: Some(1.0),
                                        ..Default::default()
                                    },
                                    ..Default::default()
                                },
                            ],
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                ExtNode {
                    kind: String::from("row"),
                    style: ExtNodeStyle {
                        align: String::from("center"),
                        gap: Some(6.0),
                        ..Default::default()
                    },
                    children: vec![
                        ExtNode {
                            kind: String::from("input"),
                            id: String::from("vp_url"),
                            text: ctx.video_url.clone(),
                            placeholder: String::from("Paste video URL to queue..."),
                            style: ExtNodeStyle {
                                grow: Some(1.0),
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                        ExtNode {
                            kind: String::from("button"),
                            id: String::from("vp_add"),
                            text: String::from("Queue"),
                            icon: String::from("add"),
                            variant: String::from("accent"),
                            ..Default::default()
                        },
                    ],
                    ..Default::default()
                },
                ExtNode {
                    kind: String::from("tabs"),
                    id: String::from("vp_tabs"),
                    options: vec![
                        format!("Queue ({})", ctx.video_queue.len()),
                        String::from("Settings"),
                    ],
                    selected_index: ctx.video_tab,
                    ..Default::default()
                },
                tab_body,
            ],
            ..Default::default()
        },
    });
}
