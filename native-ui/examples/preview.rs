use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use lumenic::{App, Color, LoopMode, OffscreenHost, OffscreenSurfaceConfig, UiContext, WindowConfig};
use lumenic_cvr_ui::main_menu::render_main_menu;
use lumenic_cvr_ui::open_fx::OpenFx;
use lumenic_cvr_ui::mock_data::{
    build_mock_host, find_content_name, mock_content_detail, mock_uilib_mod_page,
    mock_uilib_player_page, mock_user_content, mock_user_detail,
};
use lumenic_cvr_ui::quick_menu::render_quick_menu;
use lumenic_cvr_ui::state::{
    AppState, MediaSnapshot, PinnedContentItem, SearchResultItem, UiAction,
    UiLibModalSnapshot,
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

// Curated atmospheric palettes (sky top, sky horizon, foreground silhouette, warm/accent glow).
const SCENE_PALETTES: [([u8; 3], [u8; 3], [u8; 3], [u8; 3]); 12] = [
    ([18, 26, 46], [56, 78, 112], [14, 18, 28], [248, 186, 116]),   // Obsidian evening
    ([24, 38, 52], [72, 108, 124], [18, 24, 30], [186, 224, 236]),  // Rainy slate
    ([20, 18, 44], [86, 42, 110], [12, 12, 22], [255, 110, 168]),   // Arcade dusk
    ([42, 30, 22], [116, 82, 54], [24, 18, 14], [252, 206, 134]),   // Warm timber
    ([10, 16, 30], [32, 58, 96], [10, 14, 22], [130, 210, 255]),    // Orbital blue
    ([26, 42, 68], [132, 168, 204], [22, 30, 44], [240, 246, 255]), // Alpine snow
    ([28, 44, 54], [126, 148, 152], [20, 28, 34], [246, 198, 136]), // Harbor fog
    ([32, 46, 36], [94, 128, 92], [18, 26, 20], [234, 222, 174]),   // Cedar & fern
    ([36, 22, 38], [166, 86, 74], [22, 16, 24], [255, 196, 122]),   // Diner sunset
    ([18, 30, 40], [54, 98, 112], [14, 22, 28], [164, 232, 212]),   // Nordic fjord
    ([48, 34, 28], [186, 122, 76], [28, 20, 18], [255, 226, 164]),  // Desert dusk
    ([22, 24, 32], [68, 74, 92], [16, 18, 24], [238, 162, 92]),     // Industrial studio
];

fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] as f32 * (1.0 - t) + b[0] as f32 * t,
        a[1] as f32 * (1.0 - t) + b[1] as f32 * t,
        a[2] as f32 * (1.0 - t) + b[2] as f32 * t,
    ]
}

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
    let (top, mid, fg, glow) = SCENE_PALETTES[(index * 5 + 1) % SCENE_PALETTES.len()];
    let s = size as f32;
    let half = s * 0.5;
    let style = index % 4;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 - half) / half;
            let ny = (y as f32 - half) / half;
            let t = (y as f32 / s + x as f32 / s * 0.25).clamp(0.0, 1.0);
            let mut col = lerp_rgb(top, mid, t);

            // Soft radial studio backlight behind silhouette.
            let r_back = ((nx + 0.08 * ((index % 3) as f32 - 1.0)).powi(2) + (ny + 0.12).powi(2)).sqrt();
            let halo = (1.0 - r_back * 0.9).clamp(0.0, 1.0).powi(2) * 0.42;
            for c in 0..3 {
                col[c] = col[c] * (1.0 - halo) + glow[c] as f32 * halo;
            }

            // Subtle geometric ring for variety.
            if style == 1 || style == 3 {
                let ring = (1.0 - ((r_back - 0.72).abs() / 0.045)).clamp(0.0, 1.0) * 0.22;
                for c in 0..3 {
                    col[c] += glow[c] as f32 * ring;
                }
            }

            // Clean stylized portrait silhouette (head + shoulders + subtle rim).
            let head_r = if style == 2 { 0.30 } else { 0.28 };
            let head_d = (nx.powi(2) + (ny + 0.16).powi(2)).sqrt();
            let in_head = head_d < head_r;
            let shoulder_w = 0.68 - ((ny - 0.22).max(0.0) * 0.22);
            let in_body = ny > 0.20 && (nx / shoulder_w.max(0.1)).powi(2) + ((ny - 0.92) / 0.72).powi(2) < 1.0;

            if in_head || in_body {
                let rim = if in_head {
                    ((head_d / head_r).powi(3) * 0.35).clamp(0.0, 0.45)
                } else {
                    ((1.0 - (ny - 0.20).clamp(0.0, 0.8)) * 0.18).clamp(0.0, 0.25)
                };
                for c in 0..3 {
                    let base = fg[c] as f32 * 0.85 + 28.0;
                    col[c] = base * (1.0 - rim) + glow[c] as f32 * rim;
                }
            }

            for v in col {
                rgba.push(v.clamp(0.0, 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    rgba
}

fn mock_world_rgba(index: usize, width: u32, height: u32) -> Vec<u8> {
    let (top, hor, fg, glow) = SCENE_PALETTES[index % SCENE_PALETTES.len()];
    let archetype = index % 6;
    let w = width as f32;
    let h = height as f32;
    let phase = (index as f32) * 1.37;
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);

    for y in 0..height {
        let ny = y as f32 / h;
        for x in 0..width {
            let nx = x as f32 / w;
            let mut col = lerp_rgb(top, hor, ny.powf(0.85));

            // Soft sun / moon / horizon glow
            let sx = 0.25 + ((index * 37) % 55) as f32 / 100.0;
            let sy = 0.26 + ((index * 19) % 24) as f32 / 100.0;
            let sd = ((nx - sx).powi(2) + (ny - sy).powi(2)).sqrt();
            let halo = (1.0 - sd * 2.1).clamp(0.0, 1.0).powi(2) * 0.55;
            for c in 0..3 {
                col[c] = col[c] * (1.0 - halo) + glow[c] as f32 * halo;
            }
            if sd < 0.085 && archetype != 1 {
                for c in 0..3 {
                    col[c] = col[c] * 0.25 + glow[c] as f32 * 0.75;
                }
            }

            // Star speckles in upper sky for night/orbital scenes
            if ny < 0.55 && (archetype == 0 || archetype == 3 || archetype == 4) {
                let hash = ((x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263) ^ (index as u32).wrapping_mul(2246822519)) >> 20) & 0xFF;
                if hash == 7 {
                    for c in 0..3 {
                        col[c] = (col[c] + 150.0).min(255.0);
                    }
                }
            }

            match archetype {
                // 0: Layered mountain ridges + calm lake reflection
                0 | 5 => {
                    let far_ridge = 0.56 + 0.09 * (nx * 5.5 + phase).sin() + 0.04 * (nx * 13.0).cos();
                    let near_ridge = 0.68 + 0.07 * (nx * 8.0 + phase * 1.6).sin() + 0.03 * (nx * 19.0).sin();
                    if ny > 0.78 {
                        // Water reflection
                        let ripple = ((ny * 48.0 + nx * 9.0).sin() * 0.06).clamp(-0.08, 0.08);
                        for c in 0..3 {
                            col[c] = col[c] * 0.55 + fg[c] as f32 * 0.45 + glow[c] as f32 * (halo * 0.4 + ripple);
                        }
                    } else if ny > near_ridge {
                        for c in 0..3 {
                            col[c] = fg[c] as f32 * 0.85;
                        }
                    } else if ny > far_ridge {
                        for c in 0..3 {
                            col[c] = fg[c] as f32 * 0.55 + hor[c] as f32 * 0.45;
                        }
                    }
                }
                // 1: City skyline with lit windows
                1 => {
                    let col_i = (nx * 11.0).floor() as i32;
                    let b_seed = ((col_i.wrapping_mul(73) + index as i32 * 19).abs() % 100) as f32 / 100.0;
                    let roof = 0.38 + b_seed * 0.34;
                    if ny > roof {
                        for c in 0..3 {
                            col[c] = fg[c] as f32 * 0.9;
                        }
                        let wx = ((nx * 11.0).fract() * 4.0) as i32;
                        let wy = ((ny * 28.0).fract() * 2.0) as i32;
                        let lit = ((col_i * 17 + (ny * 28.0) as i32 * 31 + wx * 13 + index as i32) & 7) == 0;
                        if lit && wx > 0 && wx < 3 && wy == 0 {
                            for c in 0..3 {
                                col[c] = glow[c] as f32 * 0.92;
                            }
                        }
                    }
                }
                // 2: Coastal horizon + lighthouse / pier silhouette
                2 => {
                    if ny > 0.64 {
                        let wave = ((ny * 36.0 + nx * 12.0 + phase).sin() * 0.05).max(0.0);
                        for c in 0..3 {
                            col[c] = col[c] * 0.45 + fg[c] as f32 * 0.55 + glow[c] as f32 * (wave + halo * 0.5);
                        }
                    }
                    let cliff = 0.64 - ((0.35 - nx).max(0.0) * 0.55);
                    if ny > cliff && nx < 0.36 {
                        for c in 0..3 {
                            col[c] = fg[c] as f32;
                        }
                    }
                    // Tower silhouette
                    if (nx - 0.24).abs() < 0.025 && ny > 0.36 && ny < 0.60 {
                        for c in 0..3 {
                            col[c] = fg[c] as f32 * 0.9 + 20.0;
                        }
                    }
                }
                // 3: Observatory dome + canyon horizon
                3 => {
                    let dome_d = ((nx - 0.55).powi(2) + (ny - 0.66).powi(2)).sqrt();
                    let ground = 0.66 + 0.05 * (nx * 4.0 + phase).sin();
                    if dome_d < 0.16 && ny < 0.68 {
                        for c in 0..3 {
                            col[c] = fg[c] as f32 * 0.7 + hor[c] as f32 * 0.3;
                        }
                    } else if ny > ground {
                        for c in 0..3 {
                            col[c] = fg[c] as f32 * 0.9;
                        }
                    }
                }
                // 4: Cozy architectural window frame + warm interior lamp glow
                _ => {
                    let in_frame = nx < 0.10 || nx > 0.90 || ny < 0.10 || ny > 0.76 || (nx - 0.5).abs() < 0.02;
                    if in_frame {
                        for c in 0..3 {
                            col[c] = fg[c] as f32 * 0.95;
                        }
                    }
                    let lamp_d = ((nx - 0.72).powi(2) + (ny - 0.74).powi(2)).sqrt();
                    let lamp = (1.0 - lamp_d * 2.8).clamp(0.0, 1.0).powi(2) * 0.5;
                    for c in 0..3 {
                        col[c] = col[c] * (1.0 - lamp) + glow[c] as f32 * lamp;
                    }
                }
            }

            for v in col {
                rgba.push(v.clamp(0.0, 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    rgba
}

fn mock_avatar_rgba(index: usize, size: u32) -> Vec<u8> {
    let (top, hor, fg, glow) = SCENE_PALETTES[(index * 3 + 2) % SCENE_PALETTES.len()];
    let s = size as f32;
    let half = s * 0.5;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 - half) / half;
            let ny = (y as f32 - half) / half;
            let mut col = lerp_rgb(top, hor, (y as f32 / s).powf(1.2));
            // Studio floor vignette
            if ny > 0.62 {
                for c in 0..3 {
                    col[c] *= 0.65;
                }
            }
            // Subtle pedestal spotlight
            let spot = (1.0 - (nx.powi(2) + (ny - 0.1).powi(2)).sqrt() * 0.95).clamp(0.0, 1.0).powi(2) * 0.35;
            for c in 0..3 {
                col[c] = col[c] * (1.0 - spot) + glow[c] as f32 * spot;
            }
            // Full-body stylized avatar silhouette
            let head = (nx.powi(2) + (ny + 0.44).powi(2)).sqrt() < 0.17;
            let torso = ny > -0.24 && ny < 0.28 && nx.abs() < (0.28 - (ny + 0.24) * 0.14);
            let legs = ny >= 0.28 && ny < 0.78 && ((nx - 0.11).abs() < 0.085 || (nx + 0.11).abs() < 0.085);
            if head || torso || legs {
                let edge = (nx.abs() * 1.4).clamp(0.0, 0.4);
                for c in 0..3 {
                    col[c] = (fg[c] as f32 + 24.0) * (1.0 - edge) + glow[c] as f32 * edge;
                }
            }
            for v in col {
                rgba.push(v.clamp(0.0, 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    rgba
}

fn mock_prop_rgba(index: usize, size: u32) -> Vec<u8> {
    let (top, hor, fg, glow) = SCENE_PALETTES[(index * 7 + 4) % SCENE_PALETTES.len()];
    let s = size as f32;
    let half = s * 0.5;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 - half) / half;
            let ny = (y as f32 - half) / half;
            let mut col = lerp_rgb(top, hor, (y as f32 / s + 0.15).clamp(0.0, 1.0));
            // Isometric diamond / cube emblem in center
            let manhattan = nx.abs() + ny.abs();
            if manhattan < 0.52 {
                let shade = if ny < 0.0 {
                    0.82
                } else if nx < 0.0 {
                    0.52
                } else {
                    0.34
                };
                for c in 0..3 {
                    col[c] = fg[c] as f32 * (1.0 - shade) + glow[c] as f32 * shade;
                }
            } else if manhattan < 0.56 {
                for c in 0..3 {
                    col[c] = glow[c] as f32 * 0.65;
                }
            }
            for v in col {
                rgba.push(v.clamp(0.0, 255.0) as u8);
            }
            rgba.push(255);
        }
    }
    rgba
}

fn collect_mock_image_keys(state: &AppState) -> Vec<String> {
    let mut keys: Vec<String> = vec![
        state.host.media.art_key.clone(),
        state.host.local_pfp_key.clone(),
        state.host.avatar_settings.image_key.clone(),
    ];
    keys.extend(state.host.online_friends.iter().map(|f| f.image_key.clone()));
    keys.extend(state.host.social.friends.iter().map(|f| f.image_key.clone()));
    keys.extend(state.host.social.recent_users.iter().map(|u| u.image_key.clone()));
    keys.extend(state.host.social.instance_players.iter().map(|p| p.image_key.clone()));
    keys.extend(state.host.active_worlds.iter().map(|w| w.image_key.clone()));
    keys.extend(state.host.content.worlds.items.iter().map(|w| w.image_key.clone()));
    keys.extend(state.host.content.avatars.items.iter().map(|a| a.image_key.clone()));
    keys.extend(state.host.content.props.items.iter().map(|p| p.image_key.clone()));
    keys.extend(state.host.content.discover_worlds.iter().map(|w| w.image_key.clone()));
    keys.extend(state.host.content.discover_avatars.iter().map(|a| a.image_key.clone()));
    keys.extend(state.host.content.discover_props.iter().map(|p| p.image_key.clone()));
    keys.extend(state.host.content.pinned_items.iter().map(|p| p.image_key.clone()));
    if let Some(ref d) = state.host.content.detail {
        keys.push(d.image_key.clone());
        keys.push(d.author_image_key.clone());
        for inst in &d.instances {
            keys.extend(inst.members.iter().map(|m| m.image_key.clone()));
        }
    }
    if let Some(ref p) = state.host.uilib.active_page {
        for cat in &p.categories {
            keys.extend(cat.elements.iter().map(|e| e.icon_key.clone()));
        }
    }
    if let Some(ref u) = state.host.social.user_detail {
        keys.push(u.image_key.clone());
        keys.push(u.world_image_key.clone());
        keys.extend(u.instance_members.iter().map(|m| m.image_key.clone()));
    }
    keys
}

fn generate_mock_texture(key: &str) -> Option<(u32, u32, Vec<u8>)> {
    let parse = |prefix: &str| key.strip_prefix(prefix).and_then(|t| t.parse::<usize>().ok());
    if let Some(n) = parse("mock:art:") {
        Some((256, 256, mock_art_rgba(n, 256)))
    } else if let Some(n) = parse("mock:pfp:") {
        Some((128, 128, mock_pfp_rgba(n, 128)))
    } else if let Some(n) = parse("mock:world:") {
        Some((256, 256, mock_world_rgba(n, 256, 256)))
    } else if let Some(n) = parse("mock:avatar:") {
        Some((256, 256, mock_avatar_rgba(n, 256)))
    } else if let Some(n) = parse("mock:prop:") {
        Some((256, 256, mock_prop_rgba(n, 256)))
    } else {
        None
    }
}

fn ensure_mock_art(app: &mut App, state: &mut AppState) {
    for key in collect_mock_image_keys(state) {
        if key.is_empty() || state.main_textures.get(&key).is_some() {
            continue;
        }
        if let Some((w, h, rgba)) = generate_mock_texture(&key) {
            if let Ok(tex) = app.create_texture_rgba(w, h, &rgba) {
                state.main_textures.insert(app, key, tex);
            }
        }
    }
}

fn ensure_quick_mock_art(app: &mut App, state: &mut AppState) {
    for key in collect_mock_image_keys(state) {
        if key.is_empty() || state.quick_textures.get(&key).is_some() {
            continue;
        }
        if let Some((w, h, rgba)) = generate_mock_texture(&key) {
            if let Ok(tex) = app.create_texture_rgba(w, h, &rgba) {
                state.quick_textures.insert(app, key, tex);
            }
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
    open_fx: Option<f32>,
    surface: String,
    tab: Option<String>,
    qm_tab: Option<String>,
    qm_player: bool,
    detail: Option<(String, String)>,
    detail_ui: String,
    settings_tab: Option<String>,
    settings_sub: usize,
    settings_search: Option<String>,
    user: Option<String>,
    user_tab: u8,
    friends_filter: usize,
    messages_filter: Option<String>,
    no_social: bool,
    group: bool,
    locale: String,
    font_scale: f32,
    media: String,
    onboarding: bool,
    calendar: bool,
    exit_menu: bool,
    home_worlds: bool,
    home_activity: bool,
    notif_test: bool,
    qm_actions_collapsed: bool,
    qm_move_mode: bool,
    vr: bool,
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
            qm_player: false,
            detail: None,
            detail_ui: String::new(),
            settings_tab: None,
            settings_sub: 0,
            settings_search: None,
            user: None,
            user_tab: 0,
            friends_filter: 0,
            messages_filter: None,
            no_social: false,
            group: false,
            locale: String::from("en"),
            font_scale: 1.0,
            media: String::from("playing"),
            onboarding: false,
            calendar: false,
            exit_menu: false,
            home_worlds: false,
            home_activity: false,
            notif_test: false,
            qm_actions_collapsed: false,
            qm_move_mode: false,
            open_fx: None,
            vr: false,
            transparent: false,
            out_dir: PathBuf::from("../.preview-shots"),
        }
    }
}

const LONG_DETAIL_DESC: &str = "A quiet penthouse loft above a rain-soaked city. Warm indirect lighting, a synced video lounge with a 4K screen, a rooftop terrace with a working telescope and a small recording booth for podcasts. Mirrors in the bathroom and the dance floor, seats everywhere, and a calm ambient soundtrack that follows the time of day. Please keep the music area respectful and use the private booth for loud sessions.";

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
            "--qm-player" => opts.qm_player = true,
            "--detail" => {
                opts.detail = args.next().and_then(|v| {
                    v.split_once(':').map(|(k, i)| (k.to_string(), i.to_string()))
                });
            }
            "--detail-ui" => {
                opts.detail_ui = args.next().unwrap_or_default();
            }
            "--settings-tab" => {
                opts.settings_tab = args.next();
            }
            "--settings-sub" => {
                if let Some(v) = args.next().and_then(|v| v.parse::<usize>().ok()) {
                    opts.settings_sub = v;
                }
            }
            "--settings-search" => {
                opts.settings_search = args.next();
            }
            "--user" => {
                opts.user = args.next();
            }
            "--user-tab" => {
                if let Some(v) = args.next().and_then(|v| v.parse::<u8>().ok()) {
                    opts.user_tab = v;
                }
            }
            "--friends-filter" => {
                if let Some(v) = args.next().and_then(|v| v.parse::<usize>().ok()) {
                    opts.friends_filter = v;
                }
            }
            "--messages-filter" => {
                opts.messages_filter = args.next();
            }
            "--no-social" => {
                opts.no_social = true;
            }
            "--group" => {
                opts.group = true;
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
            "--calendar" => opts.calendar = true,
            "--exit-menu" => opts.exit_menu = true,
            "--home-worlds" => opts.home_worlds = true,
            "--home-activity" => opts.home_activity = true,
            "--notif-test" => opts.notif_test = true,
            "--qm-actions-collapsed" => opts.qm_actions_collapsed = true,
            "--qm-move-mode" => opts.qm_move_mode = true,
            "--vr" => opts.vr = true,
            "--open-fx" => {
                opts.open_fx = args.next().and_then(|v| v.parse::<f32>().ok());
            }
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
    open_fx: Option<f32>,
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
                ensure_quick_mock_art(app, state);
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

    // Deterministic still of the open-dust effect: capture the settled menu, then draw the particle
    // layer at the requested progress (0 = just spawned, 1 = fully formed).
    if let Some(progress) = open_fx {
        let mut fx = OpenFx::default();
        fx.scratch_mut().extend_from_slice(&rgba);
        fx.begin(width, height, lumenic_cvr_ui::theme::resolve_player_accent(state));
        fx.seek(progress);
        for _ in 0..2 {
            actions.clear();
            host.step_frame_forced(sid, 0.016, |ui, app| {
                if !fx.hides_ui() {
                    if is_main {
                        render_main_menu(ui, app, state, &mut actions);
                    } else {
                        render_quick_menu(ui, app, state, &mut actions);
                    }
                }
                fx.draw(ui);
            })
            .map_err(|e| format!("step_frame_forced: {e}"))?;
        }
        host.read_pixels_rgba_into(sid, &mut rgba, false)
            .map_err(|e| format!("read_pixels_rgba_into: {e}"))?;
        println!("open-fx progress {progress:.2}: {} particles", fx.particle_count());
    }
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
    if let Some(ref id) = opts.settings_tab {
        ctx.state.main_menu.active_tab = String::from("settings");
        ctx.state.main_menu.settings_tab = lumenic_cvr_ui::settings_view::tab_index(id);
        ctx.state.main_menu.lumenic_sub_tab = opts.settings_sub;
        ctx.state.main_menu.safety_sub_tab = opts.settings_sub;
        ctx.state.main_menu.legal_sub_tab = opts.settings_sub;
    }
    if let Some(ref text) = opts.settings_search {
        ctx.state.main_menu.active_tab = String::from("settings");
        ctx.state.main_menu.search_scope_tab = String::from("settings");
        ctx.state.main_menu.search_input.set_text(text);
    }
    if let Some(ref tab_id) = opts.qm_tab {
        if tab_id == "video" || tab_id == "ext" {
            rebuild_demo_extensions(ctx, true);
        } else {
            let tab_id = if tab_id == "audio" {
                String::from(lumenic_cvr_ui::quick_audio::AUDIO_TAB_ID)
            } else {
                tab_id.clone()
            };
            handle_actions(ctx, vec![UiAction::UiLibSelectTab { tab_id }]);
        }
    }
    if opts.qm_player {
        handle_actions(ctx, vec![UiAction::UiLibSelectTab { tab_id: String::from("players") }]);
    }
    if let Some((ref kind, ref id)) = opts.detail {
        ctx.state.main_menu.active_tab = format!("{kind}s");
        handle_actions(ctx, vec![UiAction::ContentLoadDetail { kind: kind.clone(), id: id.clone() }]);
        // Comma list: long (long description), expand (description + Details open), popover, pano.
        let ui_flags: Vec<&str> = opts.detail_ui.split(',').map(str::trim).collect();
        let mm = &mut ctx.state.main_menu;
        mm.det_ui_id = id.clone();
        mm.det_desc_expanded = ui_flags.contains(&"expand");
        mm.det_details_open = ui_flags.contains(&"expand");
        mm.det_inst_opts_open = ui_flags.contains(&"popover");
        mm.world_pano_enabled = ui_flags.contains(&"pano");
        if let Some(d) = ctx.state.host.content.detail.as_mut() {
            if d.kind == "world" {
                d.pano_url = String::from("mock://pano");
            }
            if ui_flags.contains(&"long") {
                d.description = String::from(LONG_DETAIL_DESC);
            }
        }
    }
    ctx.state.main_menu.friends_filter = opts.friends_filter;
    if let Some(ref f) = opts.messages_filter {
        ctx.state.main_menu.messages_filter = f.clone();
    }
    if opts.group {
        ctx.state.main_menu.active_tab = String::from("friends");
        ctx.state.host.social.group_detail = Some(lumenic_cvr_ui::mock_data::mock_group_detail());
    }
    if opts.no_social {
        ctx.state.host.social.friends.clear();
        ctx.state.host.social.recent_users.clear();
        ctx.state.host.notifications.clear();
    }
    if let Some(ref user_id) = opts.user {
        ctx.state.main_menu.active_tab = String::from("friends");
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
    if opts.calendar {
        ctx.state.main_menu.calendar_modal_open = true;
        ctx.state.quick.show_calendar_modal = true;
    }
    if opts.exit_menu {
        ctx.state.main_menu.exit_menu_open = true;
    }
    if opts.home_worlds {
        ctx.state.main_menu.leaflet_tab = 1;
    }
    if opts.home_activity {
        ctx.state.main_menu.home_inbox_tab = Some(1);
    }
    if opts.vr {
        ctx.state.host.is_vr = true;
    }
    if opts.qm_move_mode {
        ctx.state.host.is_vr = true;
        ctx.state.host.qm_move_mode = true;
    }
    if opts.qm_actions_collapsed {
        ctx.state.quick.qm_actions_collapsed = true;
    }
    if opts.notif_test {
        ctx.state.host.notifications = lumenic_cvr_ui::mock_data::mock_notification_variety();
    }

    let clear = if opts.transparent {
        Color::TRANSPARENT
    } else {
        Color::rgb(12, 16, 24)
    };

    let mut host = OffscreenHost::new().map_err(|e| format!("OffscreenHost::new: {e}"))?;
    let settings_tag = opts.settings_tab.as_ref().map(|t| format!("settings_{t}{}", opts.settings_sub));
    let tag = match (&opts.user, opts.tab.as_deref(), opts.qm_tab.as_deref()) {
        _ if opts.qm_player => String::from("qm_player"),
        (None, _, None) if opts.detail.is_some() => opts
            .detail
            .as_ref()
            .map(|(k, i)| {
                if opts.detail_ui.is_empty() {
                    format!("detail_{k}_{i}")
                } else {
                    format!("detail_{k}_{i}_{}", opts.detail_ui.replace(',', "-"))
                }
            })
            .unwrap_or_default(),
        (None, _, None) if opts.settings_search.is_some() => String::from("settings_search"),
        (None, _, None) if settings_tag.is_some() => settings_tag.clone().unwrap_or_default(),
        (Some(_), _, _) => format!("user{}", opts.user_tab),
        (None, t, Some(q)) => format!("{}_{}", t.unwrap_or("home"), q.replace(':', "_")),
        (None, t, None) => t.unwrap_or("home").to_string(),
    };

    let fx_tag = opts
        .open_fx
        .map(|p| format!("_dust{:03}", (p * 100.0).round() as i32))
        .unwrap_or_default();

    if opts.surface == "main" || opts.surface == "all" {
        let filename = if opts.onboarding {
            format!("main_onboarding_{}.png", opts.locale)
        } else if opts.calendar {
            format!("main_calendar_{}.png", opts.locale)
        } else if opts.exit_menu {
            format!("main_exit_menu_{}.png", opts.locale)
        } else {
            format!("main_{}_{}{}.png", tag, opts.locale, fx_tag)
        };
        render_surface_png(
            &mut host,
            &mut ctx.state,
            true,
            MM_SIZE.0,
            MM_SIZE.1,
            clear,
            opts.open_fx,
            &opts.out_dir.join(filename),
        )?;
    }

    if opts.surface == "quick" || opts.surface == "all" {
        let filename = if opts.calendar {
            format!("quick_calendar_{}.png", opts.locale)
        } else {
            format!("quick_{}_{}{}.png", tag, opts.locale, fx_tag)
        };
        render_surface_png(
            &mut host,
            &mut ctx.state,
            false,
            QM_SIZE.0,
            QM_SIZE.1,
            clear,
            opts.open_fx,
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
    ensure_quick_mock_art(app, &mut ctx.state);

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
            UiAction::SetMenuOpenDust { enabled } => {
                ctx.state.host.menu_open_dust = enabled;
                ctx.last_action = format!("Menu open dust: {enabled}");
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
            UiAction::DismissExtTabsHint => {
                ctx.state.host.ext_tabs_hint_seen = true;
                ctx.last_action = String::from("Extension tabs hint dismissed");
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
            UiAction::QmEnterMoveMode => {
                ctx.state.host.qm_move_mode = !ctx.state.host.qm_move_mode;
                ctx.last_action = String::from("Toggled QM move mode (menu button exits in game)");
            }
            UiAction::QmResetPosition => {
                ctx.last_action = String::from("Reset QM hand offsets");
            }
            UiAction::SetQmAnchorToHand { value } => {
                ctx.state.host.qm_anchor_to_hand = value;
                ctx.last_action = format!("QM anchored to hand: {value}");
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
                ctx.state.host.content.detail = Some(mock_content_detail(&ctx.state.host.content, &kind, &id));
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
                ctx.state.host.social.user_detail = Some(mock_user_detail(&ctx.state.host, &user_id));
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
                    *bucket = mock_user_content(&kind);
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
                ctx.state.host.uilib.active_page = match tab_id.as_str() {
                    "mod:lumenic" => Some(mock_uilib_mod_page(&ctx.state.host)),
                    "players" => Some(mock_uilib_player_page()),
                    _ => None,
                };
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
                for e in &mut ctx.state.host.avatar_settings.entries {
                    if e.param == param {
                        e.val_x = value;
                    } else if param == format!("{}-x", e.param) || param == format!("{}-r", e.param) {
                        e.val_x = value;
                    } else if param == format!("{}-y", e.param) || param == format!("{}-g", e.param) {
                        e.val_y = value;
                    } else if param == format!("{}-z", e.param) || param == format!("{}-b", e.param) {
                        e.val_z = value;
                    }
                }
                ctx.last_action = format!("Avatar param {param} = {value:.2}");
            }
            UiAction::SocialInviteUserToGroup {
                group_id,
                user_name,
                ..
            } => {
                if let Some(gd) = ctx.state.host.social.group_detail.as_mut() {
                    if gd.id == group_id {
                        gd.status_msg = format!("Invited {user_name} to group.");
                        gd.error.clear();
                    }
                }
                ctx.last_action = format!("Invited {user_name} to group {group_id}");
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
            UiAction::SetQuickJoinPrivacy { privacy } => {
                ctx.state.host.quick_join_privacy = privacy.clone();
                ctx.last_action = format!("Quick Join fallback privacy -> {privacy}");
            }
            UiAction::ContentQuickJoinWorld { world_id } => {
                ctx.last_action = format!(
                    "Quick Join world {world_id} (fallback: {} / {})",
                    ctx.state.host.quick_join_privacy,
                    ctx.state.host.default_instance_region
                );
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


fn rebuild_demo_extensions(ctx: &mut DemoContext, open_video_tab: bool) {
    use lumenic_cvr_ui::ext::{
        ExtNode, ExtNodeStyle, ExtPageSnapshot, ExtTabSnapshot,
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
