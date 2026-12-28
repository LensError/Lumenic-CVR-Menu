//! Layout audit: renders every Main Menu / Quick Menu screen through the real offscreen host across
//! font scales and locales and inspects the semantic tree for overflow, clipping, overlap and
//! undersized hit targets.
//!
//! Scroll containers are the only clipping region the semantic tree exposes (as named `Container`
//! nodes). Their subtree is reconstructed from preorder + `scroll_max_*`, so nodes scrolled out of
//! view are treated as hidden instead of overflowing.

use std::collections::BTreeMap;

use lumenic::{Color, OffscreenHost, OffscreenSurfaceConfig, OffscreenSurfaceId, Role};

use crate::mock_data;
use crate::state::{AppState, HostStateSnapshot, NotificationButton, NotificationItem, UiAction};

const MM_SIZE: (u32, u32) = (1280, 800);
const QM_SIZE: (u32, u32) = (860, 960);

/// Minimum logical hit target (VR laser pointing) in both dimensions.
const MIN_HIT: f32 = 32.0;
/// Geometry tolerance in logical px.
const EPS: f32 = 1.5;

const SCALES: [f32; 4] = [0.8, 1.0, 1.2, 1.4];

const GENERIC_CONTAINERS: [&str; 6] = ["row", "col", "zstack", "grid", "stack", "grid_auto"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Surf {
    Main,
    Quick,
}

#[derive(Clone, Debug)]
pub(crate) struct Node {
    pub role: Role,
    pub label: String,
    pub b: [f32; 4],
    /// Paint layer: each full-viewport scrim button starts a new one; `is_overlay` nodes are offset by 100.
    pub layer: u8,
    /// Visible part of the node after intersecting every enclosing scroll window (None when fully hidden).
    pub vis: Option<[f32; 4]>,
    /// Innermost enclosing scroll window and its scroll axis (true = vertical).
    pub win: Option<([f32; 4], bool)>,
    /// Bounds of the nearest preceding container that contains this node's centre.
    pub parent: Option<[f32; 4]>,
    pub parent_scroll: bool,
}

pub(crate) struct Snap {
    pub vw: f32,
    pub vh: f32,
    pub nodes: Vec<Node>,
}

fn isect(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 4]> {
    let x0 = a[0].max(b[0]);
    let y0 = a[1].max(b[1]);
    let x1 = (a[0] + a[2]).min(b[0] + b[2]);
    let y1 = (a[1] + a[3]).min(b[1] + b[3]);
    (x1 - x0 > 0.01 && y1 - y0 > 0.01).then_some([x0, y0, x1 - x0, y1 - y0])
}

fn area(r: [f32; 4]) -> f32 {
    r[2] * r[3]
}

fn contains(outer: [f32; 4], inner: [f32; 4], tol: f32) -> bool {
    inner[0] >= outer[0] - tol
        && inner[1] >= outer[1] - tol
        && inner[0] + inner[2] <= outer[0] + outer[2] + tol
        && inner[1] + inner[3] <= outer[1] + outer[3] + tol
}

struct Win {
    rect: [f32; 4],
    /// `rect` extended by the scrollable overflow along the main axis.
    region: [f32; 4],
    vertical: bool,
    /// Furthest main-axis edge reached by nodes assigned to this window so far.
    content_end: f32,
    /// Bounds of the current direct child ("item") of the scroll container.
    item: Option<[f32; 4]>,
}

impl Win {
    /// Whether the next preorder node still belongs to this scroll container's subtree.
    fn owns(&self, b: [f32; 4]) -> bool {
        let (m, c) = if self.vertical { (1, 0) } else { (0, 1) };
        let r = self.region;
        let cross_ok = b[c] >= r[c] - 1.0 && b[c] < r[c] + r[c + 2] + 1.0;
        let main_ok = b[m] >= r[m] - 1.0 && b[m] < r[m] + r[m + 2] - 0.5;
        if !cross_ok || !main_ok {
            return false;
        }
        let in_item = self.item.is_some_and(|it| contains(it, b, 2.0));
        let complete = self.content_end >= r[m] + r[m + 2] - 6.0;
        in_item || !complete
    }

    fn take(&mut self, b: [f32; 4]) {
        let m = if self.vertical { 1 } else { 0 };
        if !self.item.is_some_and(|it| contains(it, b, 2.0)) {
            self.item = Some(b);
        }
        self.content_end = self.content_end.max(b[m] + b[m + 2]);
    }
}

pub(crate) struct Rig {
    host: OffscreenHost,
    main: OffscreenSurfaceId,
    quick: OffscreenSurfaceId,
}

impl Rig {
    pub fn new() -> Rig {
        let mut host = OffscreenHost::new().expect("OffscreenHost::new");
        let mk = |host: &mut OffscreenHost, (w, h): (u32, u32)| {
            let id = host
                .create_surface(
                    OffscreenSurfaceConfig::new(w, h)
                        .scale_factor(1.0)
                        .clear_color(Color::TRANSPARENT),
                )
                .expect("create_surface");
            if let Some(s) = host.surface_mut(id) {
                s.ui_mut().set_hud_hotkey_enabled(false);
                s.ui_mut().set_hud_visible(false);
            }
            id
        };
        let main = mk(&mut host, MM_SIZE);
        let quick = mk(&mut host, QM_SIZE);
        let _ = host.make_not_current();
        Rig { host, main, quick }
    }

    pub fn snap(&mut self, surf: Surf, state: &mut AppState) -> Snap {
        let (sid, size) = match surf {
            Surf::Main => (self.main, MM_SIZE),
            Surf::Quick => (self.quick, QM_SIZE),
        };
        state.host.mm_width = MM_SIZE.0;
        state.host.mm_height = MM_SIZE.1;
        state.host.qm_width = QM_SIZE.0;
        state.host.qm_height = QM_SIZE.1;
        let mut actions: Vec<UiAction> = Vec::new();
        for _ in 0..6 {
            actions.clear();
            self.host
                .step_frame_forced(sid, 0.1, |ui, app| match surf {
                    Surf::Main => crate::main_menu::render_main_menu(ui, app, state, &mut actions),
                    Surf::Quick => {
                        crate::quick_menu::render_quick_menu(ui, app, state, &mut actions)
                    }
                })
                .expect("step_frame_forced");
        }
        let _ = self.host.make_not_current();
        let s = self.host.surface(sid).expect("surface");
        Snap::capture(s.ui(), size)
    }
}

impl Snap {
    /// Builds the audit model from a surface's semantic tree. `size` is the logical viewport.
    pub(crate) fn capture(ui: &lumenic::UiContext, size: (u32, u32)) -> Snap {
        let sem = ui.semantics();
        let mut nodes: Vec<Node> = Vec::with_capacity(sem.len());
        let mut wins: Vec<Win> = Vec::new();
        // (rect, is_scroll_window) of every container seen so far, in preorder.
        let mut containers: Vec<([f32; 4], bool)> = Vec::new();
        let mut scrims = 0u8;
        for n in sem {
            let b = [n.bounds.x, n.bounds.y, n.bounds.w, n.bounds.h];
            if n.role == Role::Button && b[2] >= size.0 as f32 - 1.0 && b[3] >= size.1 as f32 - 1.0 {
                scrims += 1;
            }
            while wins.last().is_some_and(|w| !w.owns(b)) {
                wins.pop();
            }
            for w in wins.iter_mut() {
                w.take(b);
            }

            let mut vis = Some(b);
            for w in &wins {
                vis = vis.and_then(|v| isect(v, w.rect));
            }
            let win = wins.last().map(|w| (w.rect, w.vertical));

            let cx = b[0] + b[2] * 0.5;
            let cy = b[1] + b[3] * 0.5;
            let parent = containers.iter().rev().find(|(c, _)| {
                cx >= c[0] && cx <= c[0] + c[2] && cy >= c[1] && cy <= c[1] + c[3]
            });
            let (parent_rect, parent_scroll) = match parent {
                Some((r, sc)) => (Some(*r), *sc),
                None => (None, false),
            };

            if n.role == Role::Container {
                let mut is_scroll = false;
                if !GENERIC_CONTAINERS.contains(&n.label.as_str()) {
                    let my = ui.scroll_max_y(&n.label);
                    let mx = ui.scroll_max_x(&n.label);
                    if my > 0.5 || mx > 0.5 {
                        is_scroll = true;
                        let vertical = my >= mx;
                        let region = if vertical {
                            [b[0], b[1], b[2], b[3] + my]
                        } else {
                            [b[0], b[1], b[2] + mx, b[3]]
                        };
                        wins.push(Win {
                            rect: b,
                            region,
                            vertical,
                            content_end: if vertical { b[1] } else { b[0] },
                            item: None,
                        });
                    }
                }
                containers.push((b, is_scroll));
            }

            nodes.push(Node {
                role: n.role,
                label: n.label.clone(),
                b,
                layer: scrims + if n.is_overlay { 100 } else { 0 },
                vis,
                win,
                parent: parent_rect,
                parent_scroll,
            });
        }
        Snap {
            vw: size.0 as f32,
            vh: size.1 as f32,
            nodes,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Checks
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
pub(crate) struct Report {
    /// (category, stable key) -> conditions it was seen under.
    found: BTreeMap<(String, String), Vec<String>>,
    pub frames: usize,
}

/// Widget id prefixes exempt from the hit-target and viewport checks, each with its justification.
const ALLOW: &[(&str, &str)] = &[
    (
        "mm_tour_scrim_",
        "spotlight tour scrim panels around the highlight cutout: they only swallow clicks and are not controls",
    ),
];

fn allowed(label: &str) -> bool {
    ALLOW.iter().any(|(prefix, _)| label.starts_with(prefix))
}

fn is_text_role(r: Role) -> bool {
    matches!(
        r,
        Role::Button | Role::Label | Role::Toggle | Role::Slider | Role::TextInput | Role::Dropdown
    )
}

fn is_control(r: Role) -> bool {
    matches!(
        r,
        Role::Button | Role::Toggle | Role::Slider | Role::TextInput | Role::Dropdown
    )
}

impl Report {
    fn add(&mut self, cat: &str, key: String, cond: &str) {
        self.found
            .entry((cat.to_owned(), key))
            .or_default()
            .push(cond.to_owned());
    }

    pub fn check(&mut self, scenario: &str, cond: &str, snap: &Snap) {
        self.frames += 1;
        let vw = snap.vw;
        let vh = snap.vh;
        let nodes = &snap.nodes;
        let short = |s: &str| -> String { s.chars().take(40).collect() };

        for (i, n) in nodes.iter().enumerate() {
            let b = n.b;
            let Some(vis) = n.vis else { continue };
            let interactive = is_text_role(n.role);

            if n.role != Role::Container
                && n.role != Role::Viewport
                && n.role != Role::Window
                && n.role != Role::Divider
                && !allowed(&n.label)
            {
                if vis[0] < -EPS || vis[0] + vis[2] > vw + EPS {
                    self.add(
                        "X-OVF",
                        format!("{scenario} {:?} '{}'", n.role, short(&n.label)),
                        cond,
                    );
                }
                if vis[1] < -EPS || vis[1] + vis[3] > vh + EPS {
                    self.add(
                        "Y-OVF",
                        format!("{scenario} {:?} '{}'", n.role, short(&n.label)),
                        cond,
                    );
                }
            }
            if n.role == Role::Container && !GENERIC_CONTAINERS.contains(&n.label.as_str()) {
                if vis[1] + vis[3] > vh + EPS || vis[0] + vis[2] > vw + EPS {
                    self.add(
                        "WIN-OVF",
                        format!("{scenario} window '{}'", short(&n.label)),
                        cond,
                    );
                }
            }

            // Cross-axis clipping inside a scroll window.
            if interactive && !n.label.is_empty() {
                if let Some((w, vertical)) = n.win {
                    let bad = if vertical {
                        b[0] < w[0] - EPS || b[0] + b[2] > w[0] + w[2] + EPS
                    } else {
                        b[1] < w[1] - EPS || b[1] + b[3] > w[1] + w[3] + EPS
                    };
                    if bad {
                        self.add(
                            "SCROLL-XCLIP",
                            format!("{scenario} {:?} '{}'", n.role, short(&n.label)),
                            cond,
                        );
                    }
                }
            }

            // Label bigger than the container that holds it.
            if n.role == Role::Label && !n.label.is_empty() && !n.parent_scroll {
                if let Some(p) = n.parent {
                    if b[0] + b[2] > p[0] + p[2] + EPS || b[0] < p[0] - EPS {
                        self.add(
                            "LBL-OUT",
                            format!("{scenario} '{}'", short(&n.label)),
                            cond,
                        );
                    }
                }
            }

            // Label vs the smallest button that visibly holds its centre.
            if n.role == Role::Label
                && !n.label.is_empty()
                && vis[2] * vis[3] >= 0.4 * b[2] * b[3]
            {
                let cx = vis[0] + vis[2] * 0.5;
                let cy = vis[1] + vis[3] * 0.5;
                let mut best: Option<&Node> = None;
                for other in nodes.iter().filter(|o| o.role == Role::Button && o.layer == n.layer) {
                    let Some(ov) = other.vis else { continue };
                    if cx >= ov[0] - 4.0
                        && cx <= ov[0] + ov[2] + 4.0
                        && cy >= ov[1] - 4.0
                        && cy <= ov[1] + ov[3] + 4.0
                        && best.is_none_or(|p| area(other.b) < area(p.b))
                    {
                        best = Some(other);
                    }
                }
                if let Some(btn) = best {
                    let bb = btn.b;
                    let ov_x = b[0] < bb[0] - EPS || b[0] + b[2] > bb[0] + bb[2] + EPS;
                    let ov_y = b[1] < bb[1] - EPS || b[1] + b[3] > bb[1] + bb[3] + EPS;
                    if ov_x || ov_y {
                        self.add(
                            "BTN-CLIP",
                            format!("{scenario} '{}' in {}", short(&n.label), short(&btn.label)),
                            cond,
                        );
                    }
                }
            }

            // Undersized hit target.
            if is_control(n.role)
                && !n.label.is_empty()
                && (b[2] < MIN_HIT - 0.5 || b[3] < MIN_HIT - 0.5)
                && !allowed(&n.label)
            {
                let cat = if n.role == Role::Button { "BTN-TOO-SMALL" } else { "CTL-TOO-SMALL" };
                self.add(
                    cat,
                    format!("{scenario} {:?} '{}'", n.role, short(&n.label)),
                    &format!("{cond} {:.0}x{:.0}", b[2], b[3]),
                );
            }

            for (j, o) in nodes.iter().enumerate().skip(i + 1) {
                let Some(ov) = o.vis else { continue };
                if o.layer != n.layer {
                    continue;
                }
                // Sibling buttons must not partially overlap.
                if n.role == Role::Button && o.role == Role::Button {
                    if let Some(x) = isect(vis, ov) {
                        let nested = contains(vis, ov, 1.0) || contains(ov, vis, 1.0);
                        if !nested && x[2] > 2.0 && x[3] > 2.0 {
                            self.add(
                                "BTN-OVERLAP",
                                format!(
                                    "{scenario} '{}' x '{}'",
                                    short(&n.label),
                                    short(&o.label)
                                ),
                                cond,
                            );
                        }
                    }
                }
                // Text on text.
                if n.role == Role::Label
                    && o.role == Role::Label
                    && !n.label.is_empty()
                    && !o.label.is_empty()
                    && j > i
                {
                    if let Some(x) = isect(vis, ov) {
                        let small = area(vis).min(area(ov));
                        if small > 0.0 && area(x) > 0.35 * small && x[2] > 3.0 && x[3] > 3.0 {
                            self.add(
                                "TXT-OVERLAP",
                                format!(
                                    "{scenario} '{}' x '{}'",
                                    short(&n.label),
                                    short(&o.label)
                                ),
                                cond,
                            );
                        }
                    }
                }
            }
        }
    }

    pub fn finish(self, title: &str) {
        if self.found.is_empty() {
            return;
        }
        let mut by_cat: BTreeMap<&str, usize> = BTreeMap::new();
        for ((cat, _), _) in &self.found {
            *by_cat.entry(cat.as_str()).or_default() += 1;
        }
        let mut out = String::new();
        for ((cat, key), conds) in &self.found {
            let mut c = conds.clone();
            c.dedup();
            let shown: Vec<_> = c.iter().take(4).cloned().collect();
            out.push_str(&format!(
                "{cat} {key} :: {}{}\n",
                shown.join(" | "),
                if c.len() > 4 {
                    format!(" (+{} more)", c.len() - 4)
                } else {
                    String::new()
                }
            ));
        }
        panic!(
            "layout audit '{title}' over {} frames: {:?}\n{out}",
            self.frames, by_cat
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Scenario data
// ---------------------------------------------------------------------------------------------

pub(crate) fn notification(i: usize, with_buttons: bool) -> NotificationItem {
    NotificationItem {
        id: format!("notif-{i}"),
        title: format!("Invite from Kestrel the Extremely Long Named {i}"),
        body: String::from("Join Rainy Rooftop #1042 (Friends+) with everyone from the lobby tonight"),
        category: String::from(["Invite", "Friend", "Group", "System"][i % 4]),
        buttons: if with_buttons {
            vec![
                NotificationButton {
                    id: format!("accept-{i}"),
                    text: String::from("Accept"),
                    is_accept: true,
                    is_decline: false,
                },
                NotificationButton {
                    id: format!("decline-{i}"),
                    text: String::from("Decline"),
                    is_accept: false,
                    is_decline: true,
                },
            ]
        } else {
            Vec::new()
        },
    }
}

fn stress_host(h: &mut HostStateSnapshot) {
    h.username = String::from("LensErrorLongName");
    h.user_rank = String::from("Community Guide");
    h.featured_badge = String::from("Founder Badge");
    h.featured_group = String::from("Lumenic Builders");
    h.notifications = (0..5).map(|i| notification(i, i % 2 == 0)).collect();
    h.world_name = String::from("ChilloutVR Home World With A Long Name");
    h.cvr_settings = mock_data::mock_cvr_settings_stress();
    h.enable_recent_history = true;
}

pub(crate) fn fresh_state(scale: f32, locale: &str) -> AppState {
    let mut host = mock_data::build_mock_host();
    stress_host(&mut host);
    host.font_scale = scale;
    host.ui_language = locale.to_owned();
    host.onboarding_completed = true;
    host.disclaimer_accepted = true;
    host.enable_media_metadata = true;
    host.media = crate::state::MediaSnapshot {
        supported: true,
        has_session: true,
        title: String::from("Midnight City (Extended Remastered Edition)"),
        artist: String::from("M83 feat. Many Collaborators"),
        source: String::from("Spotify"),
        playback_state: String::from("Playing"),
        position_secs: 84,
        duration_secs: 243,
        ..Default::default()
    };
    let mut st = AppState {
        host,
        ..Default::default()
    };
    let tabs = vec![
        crate::ext::ExtTabSnapshot {
            ext_id: String::from("hub:lumenic.mods"),
            id: String::from("index"),
            label: String::from("Extensions"),
            icon: String::from("extension"),
            icon_key: String::new(),
            badge: String::new(),
        },
        crate::ext::ExtTabSnapshot {
            ext_id: String::from("demo_video"),
            id: String::from("remote"),
            label: String::from("Video Player Remote"),
            icon: String::from("smart_display"),
            icon_key: String::new(),
            badge: String::from("3"),
        },
    ];
    st.extensions.qm_tabs = tabs.clone();
    st.extensions.mm_tabs = tabs;
    st
}

pub(crate) type Setup = Box<dyn Fn(&mut AppState)>;

pub(crate) struct Scenario {
    pub name: String,
    pub surf: Surf,
    pub setup: Setup,
}

fn sc(name: impl Into<String>, surf: Surf, setup: impl Fn(&mut AppState) + 'static) -> Scenario {
    Scenario {
        name: name.into(),
        surf,
        setup: Box::new(setup),
    }
}

fn main_tab(name: &str) -> Scenario {
    let t = name.to_owned();
    sc(format!("MM[{name}]"), Surf::Main, move |s| {
        s.main_menu.active_tab = t.clone();
    })
}

fn open_user(s: &mut AppState, tab: usize, content_tab: usize) {
    let mut ud = mock_data::mock_user_detail(&s.host, "u-1");
    ud.content_avatars = mock_data::mock_user_content("avatars");
    ud.content_worlds = mock_data::mock_user_content("worlds");
    ud.content_props = mock_data::mock_user_content("props");
    s.host.social.user_detail = Some(ud);
    s.main_menu.active_tab = String::from("friends");
    s.main_menu.user_detail_tab = tab;
    s.main_menu.user_content_tab = content_tab;
}

fn onboarding(name: &str, stage: crate::state::OnboardingStage) -> Scenario {
    sc(format!("MM[onboarding-{name}]"), Surf::Main, move |s| {
        s.host.onboarding_completed = false;
        s.main_menu.onboarding_stage = stage;
    })
}

/// Main Menu pages that do not depend on the Settings sidebar.
pub(crate) fn main_scenarios() -> Vec<Scenario> {
    use crate::state::OnboardingStage as O;
    let mut v = Vec::new();
    for t in ["home", "avatars", "worlds", "props", "modSettings", "search", "avatarSettings"] {
        v.push(main_tab(t));
    }
    for f in 0..4 {
        v.push(sc(format!("MM[friends-filter{f}]"), Surf::Main, move |s| {
            s.main_menu.active_tab = String::from("friends");
            s.main_menu.friends_filter = f;
        }));
    }
    v.push(sc("MM[friends-empty]", Surf::Main, |s| {
        s.main_menu.active_tab = String::from("friends");
        s.host.social.friends.clear();
        s.host.social.recent_users.clear();
    }));
    for f in ["all", "Invite", "Friend", "Group", "System"] {
        v.push(sc(format!("MM[messages-{f}]"), Surf::Main, move |s| {
            s.main_menu.active_tab = String::from("messages");
            s.main_menu.messages_filter = f.to_owned();
        }));
    }
    v.push(sc("MM[messages-empty]", Surf::Main, |s| {
        s.main_menu.active_tab = String::from("messages");
        s.host.notifications.clear();
    }));
    for d in 0..3 {
        v.push(sc(format!("MM[discover{d}]"), Surf::Main, move |s| {
            s.main_menu.active_tab = String::from("discover");
            s.main_menu.discover_tab = d;
        }));
    }
    v.push(sc("MM[instance]", Surf::Main, |s| {
        s.main_menu.active_tab = String::from("currentInstance");
    }));
    v.push(sc("MM[search-results]", Surf::Main, |s| {
        s.main_menu.active_tab = String::from("search");
        s.host.content.search_query = String::from("loft");
        s.host.content.search_results = vec![
            crate::state::SearchResultItem {
                id: String::from("w-1"),
                name: String::from("Obsidian Loft"),
                kind: String::from("world"),
                image_key: String::new(),
            },
            crate::state::SearchResultItem {
                id: String::from("a-1"),
                name: String::from("Slate Runner v2 With A Very Long Avatar Name"),
                kind: String::from("avatar"),
                image_key: String::new(),
            },
        ];
    }));
    v.push(sc("MM[cb-manage-categories]", Surf::Main, |s| {
        s.main_menu.active_tab = String::from("avatars");
        s.main_menu.cb_manage_categories = true;
    }));
    v.push(sc("MM[instance-detail]", Surf::Main, |s| {
        s.main_menu.active_tab = String::from("worlds");
        s.host.content.instance_detail = Some(crate::state::InstanceDetailSnapshot {
            id: String::from("inst-1"),
            name: String::from("Obsidian Loft #4821 With A Long Instance Name"),
            world_id: String::from("w-1"),
            world_name: String::from("Obsidian Loft"),
            world_author_name: String::from("LensError"),
            privacy: String::from("Friends+"),
            region: String::from("EU"),
            owner_name: String::from("ExtremelyLongUsernameHere"),
            group_name: String::from("Lumenic Testers"),
            player_count: 14,
            max_players: 32,
            can_join: true,
            members: (0..12)
                .map(|i| crate::state::InstanceMemberItem {
                    id: format!("u-{i}"),
                    name: format!("Player Number {i} With A Long Name"),
                    image_key: String::new(),
                })
                .collect(),
            ..Default::default()
        });
    }));
    // User detail tabs (+ content sub tabs).
    for t in 0..3 {
        v.push(sc(format!("MM[user-tab{t}]"), Surf::Main, move |s| open_user(s, t, 0)));
    }
    for c in 0..3 {
        v.push(sc(format!("MM[user-content{c}]"), Surf::Main, move |s| open_user(s, 3, c)));
    }
    v.push(sc("MM[user-local]", Surf::Main, |s| {
        open_user(s, 0, 0);
        let uid = s.host.user_id.clone();
        if let Some(u) = s.host.social.user_detail.as_mut() {
            u.is_local = true;
            u.id = uid;
        }
    }));
    v.push(sc("MM[user-blocked-muted]", Surf::Main, |s| {
        open_user(s, 0, 0);
        if let Some(u) = s.host.social.user_detail.as_mut() {
            u.is_blocked = true;
            u.is_muted = true;
            u.name = String::from("ExtremelyLongUsernameThatNeverEnds");
            u.bio = String::from("A very long biography that must wrap across the card without clipping or overlapping anything else on the profile page, even when it goes on for several lines.");
        }
    }));
    // Group detail.
    for t in 0..3 {
        v.push(sc(format!("MM[group-tab{t}]"), Surf::Main, move |s| {
            s.host.social.group_detail = Some(mock_data::mock_group_detail());
            s.main_menu.active_tab = String::from("friends");
            s.main_menu.group_detail_tab = t;
        }));
    }
    // Content detail (avatar / world / prop).
    for kind in ["world", "avatar", "prop"] {
        let tab = format!("{kind}s");
        v.push(sc(format!("MM[detail-{kind}]"), Surf::Main, move |s| {
            let id = match kind {
                "world" => "w-1",
                "avatar" => "a-1",
                _ => "p-1",
            };
            s.host.content.detail = Some(mock_data::mock_content_detail(&s.host.content, kind, id));
            s.main_menu.active_tab = tab.clone();
        }));
    }
    // Content detail foldouts, long description, Instance Options popover and 360 pano mode.
    const LONG_DESC: &str = "A quiet penthouse loft above a rain-soaked city with warm indirect lighting, a synced video lounge, a rooftop terrace with a working telescope and a small recording booth. Mirrors in the bathroom and on the dance floor, seats everywhere, and a calm ambient soundtrack that follows the time of day.";
    for (kind, id) in [("world", "w-1"), ("avatar", "a-1"), ("prop", "p-1")] {
        v.push(sc(format!("MM[detail-{kind}-expanded]"), Surf::Main, move |s| {
            let mut d = mock_data::mock_content_detail(&s.host.content, kind, id);
            d.description = String::from(LONG_DESC);
            s.host.content.detail = Some(d);
            s.main_menu.active_tab = format!("{kind}s");
            s.main_menu.det_ui_id = String::from(id);
            s.main_menu.det_desc_expanded = true;
            s.main_menu.det_details_open = true;
        }));
    }
    for (name, privacy, pano) in [
        ("popover", "FriendsOfFriends", false),
        ("popover-group", "GroupPlus", false),
        ("pano", "Friends", true),
    ] {
        v.push(sc(format!("MM[detail-world-{name}]"), Surf::Main, move |s| {
            let mut d = mock_data::mock_content_detail(&s.host.content, "world", "w-1");
            d.pano_url = String::from("mock://pano");
            d.description = String::from(LONG_DESC);
            s.host.content.detail = Some(d);
            s.host.default_instance_privacy = String::from(privacy);
            s.main_menu.active_tab = String::from("worlds");
            s.main_menu.det_ui_id = String::from("w-1");
            s.main_menu.det_inst_opts_open = !pano;
            s.main_menu.world_pano_enabled = pano;
        }));
    }
    // Header, dock, modals and their armed states.
    v.push(sc("MM[info-modal]", Surf::Main, |s| s.main_menu.info_modal_open = true));
    v.push(sc("MM[info-modal-instance]", Surf::Main, |s| {
        s.main_menu.info_modal_open = true;
        s.main_menu.info_tab = 1;
    }));
    v.push(sc("MM[quit-armed]", Surf::Main, |s| {
        s.main_menu.exit_menu_open = true;
        s.main_menu.quit_confirm = true;
    }));
    v.push(sc("MM[leave-armed]", Surf::Main, |s| {
        s.main_menu.exit_menu_open = true;
        s.main_menu.leave_confirm = true;
    }));
    v.push(sc("MM[go-home-armed]", Surf::Main, |s| s.main_menu.go_home_confirm = true));
    v.push(sc("MM[dropdown-modal]", Surf::Main, |s| {
        s.main_menu.active_dropdown = Some(crate::state::ActiveDropdown {
            title: String::from("Outfit Selection With A Long Title"),
            options: (0..14)
                .map(|i| crate::state::DropdownOption {
                    label: format!("Option number {i} with a rather long label"),
                    action: UiAction::PlayUiSound { sound: String::from("Click") },
                    selected: i == 2,
                })
                .collect(),
        });
    }));
    v.push(sc("MM[share-modal]", Surf::Main, |s| {
        s.main_menu.active_tab = String::from("worlds");
        s.main_menu.share_modal_open = true;
        s.main_menu.share_modal_content_id = String::from("w-1");
    }));
    v.push(sc("MM[group-invite-modal]", Surf::Main, |s| {
        s.main_menu.active_tab = String::from("friends");
        s.host.social.group_detail = Some(crate::mock_data::mock_group_detail());
        s.main_menu.group_invite_modal_open = true;
        s.main_menu.group_invite_group_id = String::from("g-1");
    }));
    v.push(sc("MM[home-reorder]", Surf::Main, |s| s.main_menu.mm_tools_reorder_mode = true));
    v.push(sc("MM[home-no-media]", Surf::Main, |s| {
        s.host.media = Default::default();
        s.host.enable_media_metadata = false;
    }));
    v.push(sc("MM[home-media-empty]", Surf::Main, |s| {
        s.host.media = crate::state::MediaSnapshot {
            supported: true,
            ..Default::default()
        };
    }));
    v.push(sc("MM[home-no-social]", Surf::Main, |s| {
        s.host.online_friends.clear();
        s.host.active_worlds.clear();
        s.host.activity_feed.clear();
        s.host.notifications.clear();
        s.host.media = Default::default();
    }));
    v.push(sc("MM[home-many-notifs]", Surf::Main, |s| {
        s.host.notifications = (0..12).map(|i| notification(i, true)).collect();
    }));
    v.push(sc("MM[home-notif-variety]", Surf::Main, |s| {
        s.host.notifications = crate::mock_data::mock_notification_variety();
    }));
    v.push(sc("MM[home-worlds]", Surf::Main, |s| s.main_menu.leaflet_tab = 1));
    v.push(sc("MM[home-activity]", Surf::Main, |s| s.main_menu.home_inbox_tab = Some(1)));
    v.push(sc("MM[home-many-friends]", Surf::Main, |s| {
        let base = s.host.online_friends.clone();
        s.host.online_friends = (0..40)
            .map(|i| {
                let mut f = base[i % base.len()].clone();
                f.id = format!("many-{i}");
                f
            })
            .collect();
    }));
    v.push(onboarding("language", O::Language));
    v.push(onboarding("welcome", O::WelcomeDisclaimer));
    v.push(onboarding("quick", O::QuickSettings));
    v.push(onboarding("offer", O::TourOffer));
    for i in 0..4 {
        v.push(onboarding(&format!("tour{i}"), O::SpotlightTour(i)));
    }
    v
}

/// Every Settings sidebar entry, every LumenicMenu / Safety / About sub-tab, plus search.
pub(crate) fn settings_scenarios() -> Vec<Scenario> {
    let mut v = Vec::new();
    let tabs = crate::settings_view::tab_ids();
    for (idx, id) in tabs.iter().enumerate() {
        let subs = match *id {
            "lumenic" => 5,
            "safety" => 2,
            "about" => 5,
            _ => 1,
        };
        for sub in 0..subs {
            v.push(sc(format!("MM[settings-{id}-{sub}]"), Surf::Main, move |s| {
                s.main_menu.active_tab = String::from("settings");
                s.main_menu.settings_tab = idx;
                s.main_menu.lumenic_sub_tab = sub;
                s.main_menu.safety_sub_tab = sub;
                s.main_menu.legal_sub_tab = sub;
            }));
        }
    }
    for q in ["a", "volume", "zzzz-nothing"] {
        v.push(sc(format!("MM[settings-search-{q}]"), Surf::Main, move |s| {
            s.main_menu.active_tab = String::from("settings");
            s.main_menu.search_scope_tab = String::from("settings");
            s.main_menu.search_input.set_text(q);
        }));
    }
    v
}

fn select_qm_tab(s: &mut AppState, id: &str) {
    for t in s.host.uilib.tabs.iter_mut() {
        t.active = t.id == id;
    }
    s.host.uilib.active_page = match id {
        "mod:lumenic" => Some(mock_data::mock_uilib_mod_page(&s.host)),
        "home" => None,
        i if i == crate::quick_audio::AUDIO_TAB_ID => None,
        _ => Some(mock_data::mock_uilib_stress_page(id)),
    };
}

pub(crate) fn quick_scenarios() -> Vec<Scenario> {
    use crate::state::UiLibModalSnapshot as M;
    let mut v = Vec::new();
    v.push(sc("QM[home]", Surf::Quick, |_| {}));
    v.push(sc("QM[home-3notif]", Surf::Quick, |s| {
        s.host.notifications = (0..3).map(|i| notification(i, true)).collect();
    }));
    v.push(sc("QM[home-no-notif]", Surf::Quick, |s| s.host.notifications.clear()));
    v.push(sc("QM[home-notif-variety]", Surf::Quick, |s| {
        s.host.notifications = crate::mock_data::mock_notification_variety();
    }));
    v.push(sc("QM[home-vr]", Surf::Quick, |s| s.host.is_vr = true));
    v.push(sc("QM[move-mode]", Surf::Quick, |s| {
        s.host.is_vr = true;
        s.host.qm_move_mode = true;
    }));
    v.push(sc("QM[home-actions-collapsed]", Surf::Quick, |s| {
        s.host.notifications = crate::mock_data::mock_notification_variety();
        s.quick.qm_actions_collapsed = true;
    }));
    v.push(sc("QM[home-no-instance]", Surf::Quick, |s| {
        s.host.instance_name.clear();
        s.host.world_name.clear();
        s.host.instance_privacy.clear();
        s.host.instance_players = 0;
    }));
    v.push(sc("QM[home-no-media]", Surf::Quick, |s| s.host.media = Default::default()));
    v.push(sc("QM[home-no-pins]", Surf::Quick, |s| s.host.content.pinned_items.clear()));
    v.push(sc("QM[home-pin-edit]", Surf::Quick, |s| {
        s.quick.qm_pinned_edit = true;
        s.quick.qm_pinned_filter = 2;
    }));
    v.push(sc("QM[info-modal]", Surf::Quick, |s| s.quick.show_info_modal = true));
    v.push(sc("QM[reorder]", Surf::Quick, |s| s.quick.qm_reorder_mode = true));
    v.push(sc("QM[presets-open]", Surf::Quick, |s| s.quick.qm_presets_open = true));
    v.push(sc("QM[go-home-armed]", Surf::Quick, |s| s.quick.go_home_confirm = true));
    v.push(sc("QM[world-modal]", Surf::Quick, |s| {
        s.quick.qm_world_modal = Some((String::from("w-1"), String::from("Obsidian Loft")));
    }));
    for tab in ["players", "props", "toolbox", "mod:lumenic", "mod:bettersit"] {
        v.push(sc(format!("QM[{tab}]"), Surf::Quick, move |s| select_qm_tab(s, tab)));
    }
    for (name, kind) in [
        ("confirm", "confirm"),
        ("notice", "notice"),
        ("multi", "multi_select"),
        ("number", "number_input"),
    ] {
        v.push(sc(format!("QM[uilib-modal-{name}]"), Surf::Quick, move |s| {
            select_qm_tab(s, "mod:bettersit");
            s.host.uilib.modal = Some(M {
                kind: String::from(kind),
                title: String::from("A Confirmation Title That Is Rather Long"),
                body: String::from("Body text explaining the consequence of this action in enough words to wrap."),
                yes_text: String::from("Confirm Action"),
                no_text: String::from("Cancel"),
                ok_text: String::from("Okay"),
                options: (0..8).map(|i| format!("Choice number {i}")).collect(),
                selected_index: 1,
                number_value: 12.5,
                revision: 1,
            });
        }));
    }
    v.push(sc("QM[uilib-toast]", Surf::Quick, |s| {
        select_qm_tab(s, "mod:bettersit");
        s.host.uilib.toast = String::from("A toast message that is quite long and has to fit");
    }));
    let audio = crate::quick_audio::AUDIO_TAB_ID;
    v.push(sc("QM[audio]", Surf::Quick, move |s| select_qm_tab(s, audio)));
    v.push(sc("QM[audio-focus-off]", Surf::Quick, move |s| {
        select_qm_tab(s, audio);
        s.host.audio.focus_mode = false;
    }));
    v.push(sc("QM[audio-boost]", Surf::Quick, move |s| {
        select_qm_tab(s, audio);
        s.host.audio.levels = [150, 0, 120, 100, 100, 100];
        s.host.audio.ducking = true;
    }));
    v
}

fn run(scenarios: &[Scenario], scales: &[f32], locales: &[&str]) -> Report {
    let mut rig = Rig::new();
    let mut report = Report::default();
    for sc in scenarios {
        for &scale in scales {
            for &loc in locales {
                let mut st = fresh_state(scale, loc);
                (sc.setup)(&mut st);
                let snap = rig.snap(sc.surf, &mut st);
                report.check(&sc.name, &format!("{loc}@{scale}"), &snap);
            }
        }
    }
    report
}

fn run_all(title: &str, scales: &[f32], locales: &[&str]) {
    let mut all = quick_scenarios();
    all.extend(main_scenarios());
    all.extend(settings_scenarios());
    run(&all, scales, locales).finish(title);
}

#[test]
fn audit_quick_menu_scales_en_fi() {
    run(&quick_scenarios(), &SCALES, &["en", "fi"]).finish("quick menu");
}

#[test]
fn audit_main_menu_scales_en_fi() {
    run(&main_scenarios(), &SCALES, &["en", "fi"]).finish("main menu");
}

#[test]
fn audit_settings_scales_en_fi() {
    run(&settings_scenarios(), &SCALES, &["en", "fi"]).finish("settings");
}

#[test]
fn audit_cjk_locales() {
    run_all("ja/zh-CN", &[1.0, 1.4], &["ja", "zh-CN"]);
}

/// Debug helper: `AUDIT_SCEN="QM[home]" AUDIT_SCALE=1.5 AUDIT_LOC=fi cargo test --lib dump_scenario -- --ignored --nocapture`
#[test]
#[ignore]
fn dump_scenario() {
    let name = std::env::var("AUDIT_SCEN").expect("AUDIT_SCEN");
    let scale: f32 = std::env::var("AUDIT_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    let loc = std::env::var("AUDIT_LOC").unwrap_or_else(|_| String::from("en"));
    let mut all = quick_scenarios();
    all.extend(main_scenarios());
    all.extend(settings_scenarios());
    let sc = all.iter().find(|s| s.name == name).expect("scenario");
    let mut rig = Rig::new();
    let mut st = fresh_state(scale, &loc);
    (sc.setup)(&mut st);
    let snap = rig.snap(sc.surf, &mut st);
    let want = std::env::var("AUDIT_FILTER").unwrap_or_default();
    for n in &snap.nodes {
        if !want.is_empty() && !n.label.contains(&want) {
            continue;
        }
        println!(
            "{:?} '{}' [{:.0},{:.0},{:.0}x{:.0}] vis={} win={}",
            n.role,
            n.label,
            n.b[0],
            n.b[1],
            n.b[2],
            n.b[3],
            n.vis.map_or(String::from("HIDDEN"), |v| format!(
                "[{:.0},{:.0},{:.0}x{:.0}]",
                v[0], v[1], v[2], v[3]
            )),
            n.win.map_or(String::from("-"), |(w, v)| format!(
                "{}[{:.0},{:.0},{:.0}x{:.0}]",
                if v { "V" } else { "H" },
                w[0],
                w[1],
                w[2],
                w[3]
            )),
        );
    }
}
