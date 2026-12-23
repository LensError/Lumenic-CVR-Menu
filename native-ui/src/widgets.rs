use std::cell::Cell;

use lumenic::{Color, ImageFit, Rect, TextAlign, TextureId, UiContext};

use crate::state::{UiAction, UserGroupItem};
use crate::theme::{
    border_subtle, card_inner_bg, push_click, tile_idle_bg, tile_idle_hover,
    tint_alpha, AMBER, EMERALD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, TILE_DISABLED_BG,
};


/// Button constructors that guarantee the `theme::hit()` floor. All clickable buttons in the UI go through these.
pub trait TapExt {
    fn tap_btn_with<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        f: F,
    ) -> lumenic::ButtonResponse<'_>;
    fn tap_btn(&mut self, label: &str) -> lumenic::ButtonResponse<'_>;
}

impl TapExt for UiContext {
    fn tap_btn_with<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        f: F,
    ) -> lumenic::ButtonResponse<'_> {
        self.btn_with(id_label, f).min_w(crate::theme::hit()).min_h(crate::theme::hit())
    }

    fn tap_btn(&mut self, label: &str) -> lumenic::ButtonResponse<'_> {
        self.btn(label).min_w(crate::theme::hit()).min_h(crate::theme::hit())
    }
}

/// Slider track height. The widget is its track plus 8px (its hit area); sliders are wide, so a
/// slightly shorter target than `theme::hit()` stays easy to grab while looking less heavy.
pub fn slider_track_h() -> f32 {
    crate::theme::hit() - 12.0
}

pub struct SliderResult {
    pub changed: bool,
    pub hovered: bool,
}

thread_local! {
    static SLIDER_RNG_STATE: Cell<u64> = const { Cell::new(0x9E37_79B9_7F4A_7C15) };
}

fn next_rand_f32(mix: u64) -> f32 {
    SLIDER_RNG_STATE.with(|cell| {
        let mut x = cell.get() ^ mix.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        if x == 0 {
            x = 0x9E37_79B9_7F4A_7C15;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        cell.set(x);
        ((x >> 40) as f32) / ((1u32 << 24) as f32)
    })
}

/// Computes the step size for a slider of width `span`.
/// In percent mode, scales by `raw_step%` of `span`.
/// In fixed mode, auto-scales normalized/small ranges (`span <= 2.5`, e.g. `0..1`, `-1..1`, `0.5..2.5`)
/// by `0.01` so step `1` acts as `0.01` and step `5` acts as `0.05`.
pub(crate) fn effective_fine_tune_step(span: f32, raw_step: f32, is_percent: bool) -> f32 {
    if is_percent {
        (span * (raw_step / 100.0)).max(1e-5)
    } else if span <= 2.5 {
        (raw_step * 0.01).max(1e-5)
    } else {
        raw_step.max(1e-5)
    }
}

/// Snaps `cur` strictly up (`dir > 0`) or down (`dir < 0`) to the next multiple of `step`
/// relative to `origin` (e.g. `1.22` with `+1` -> `2.0`, `2.0` with `+1` -> `3.0`).
pub(crate) fn step_slider_value(
    cur: f32,
    min_v: f32,
    max_v: f32,
    step: f32,
    origin: f32,
    dir: i32,
) -> f32 {
    let step = step.max(1e-5);
    let rel = (cur - origin) / step;
    let eps = 1e-4_f32;
    let idx = if dir > 0 {
        (rel + eps).floor() + 1.0
    } else {
        (rel - eps).ceil() - 1.0
    };
    let next = (origin + idx * step).clamp(min_v, max_v);
    if next.abs() < 1e-6 && min_v <= 0.0 && max_v >= 0.0 {
        0.0
    } else {
        next
    }
}

fn randomize_slider_value(cur: f32, min_v: f32, max_v: f32, step_override: Option<f32>) -> f32 {
    let span = max_v - min_v;
    if span <= 1e-6 {
        return min_v;
    }
    let mix = (cur.to_bits() as u64) ^ ((min_v.to_bits() as u64) << 16) ^ ((max_v.to_bits() as u64) << 32);
    let mut candidate = min_v + span * next_rand_f32(mix);
    if let Some(s) = step_override {
        if s > 0.0 {
            candidate = (((candidate - min_v) / s).round() * s + min_v).clamp(min_v, max_v);
        }
    }
    candidate.clamp(min_v, max_v)
}

#[derive(Clone, Copy, Default)]
pub struct SliderTrackOverrides {
    pub fine_tune: Option<bool>,
    pub fine_tune_step: Option<f32>,
    pub fine_tune_percent: Option<bool>,
    pub randomize: Option<bool>,
}

/// Shared slider track with optional `-` / `+` fine-tune and randomize controls
/// (per-slider overrides take precedence over global theme settings).
pub fn render_slider_track(
    ui: &mut UiContext,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    accent: Color,
    enabled: bool,
    step_override: Option<f32>,
    overrides: SliderTrackOverrides,
) -> SliderResult {
    let fine_tune = overrides
        .fine_tune
        .unwrap_or_else(crate::theme::slider_fine_tune);
    let randomize = overrides
        .randomize
        .unwrap_or_else(crate::theme::slider_randomize);
    if !fine_tune && !randomize {
        let mut resp = ui
            .slider("__track", value, range)
            .compact()
            .fill(accent)
            .no_bg()
            .borderless()
            .no_focus_ring()
            .track_h(slider_track_h())
            .track_bg(tile_idle_bg())
            .track_bd(1.0, border_subtle())
            .enabled(enabled)
            .w_frac(1.0);
        return SliderResult {
            changed: resp.changed(),
            hovered: resp.hovered(),
        };
    }

    let min_v = *range.start();
    let max_v = *range.end();
    let span = (max_v - min_v).abs();
    let raw_step = overrides
        .fine_tune_step
        .filter(|v| v.is_finite() && *v > 0.0)
        .map(|v| v.clamp(0.001, 10000.0))
        .unwrap_or_else(crate::theme::slider_fine_tune_step);
    let is_percent = overrides
        .fine_tune_percent
        .unwrap_or_else(crate::theme::slider_fine_tune_percent);
    let step = effective_fine_tune_step(span, raw_step, is_percent);
    let origin = if is_percent { min_v } else { 0.0 };

    let mut changed = false;
    let mut hovered = false;
    let mut row_resp = ui
        .row(|ui| {
            if fine_tune {
                let can_dec = enabled && (*value > min_v + 1e-5);
                let dec_btn = ui
                    .tap_btn_with("__ft_dec", |ui| {
                        crate::icons::icon(ui, "remove", 13.0)
                            .fg(if can_dec { TEXT_PRIMARY } else { TEXT_DIM });
                    })
                    .w(20.0)
                    .h(20.0)
                    .p(0.0)
                    .center()
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .r(4.0)
                    .enabled(can_dec)
                    .opacity(if can_dec { 1.0 } else { 0.45 });
                hovered |= dec_btn.hovered();
                if can_dec && dec_btn.clicked() {
                    let next = step_slider_value(*value, min_v, max_v, step, origin, -1);
                    if (next - *value).abs() > 1e-6 {
                        *value = next;
                        changed = true;
                    }
                }
            }

            let mut track_resp = ui
                .slider("__track", value, min_v..=max_v)
                .compact()
                .fill(accent)
                .no_bg()
                .borderless()
                .no_focus_ring()
                .track_h(slider_track_h())
                .track_bg(tile_idle_bg())
                .track_bd(1.0, border_subtle())
                .enabled(enabled)
                .grow(1.0);
            changed |= track_resp.changed();
            hovered |= track_resp.hovered();

            if fine_tune {
                let can_inc = enabled && (*value < max_v - 1e-5);
                let inc_btn = ui
                    .tap_btn_with("__ft_inc", |ui| {
                        crate::icons::icon(ui, "add", 13.0)
                            .fg(if can_inc { TEXT_PRIMARY } else { TEXT_DIM });
                    })
                    .w(20.0)
                    .h(20.0)
                    .p(0.0)
                    .center()
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .r(4.0)
                    .enabled(can_inc)
                    .opacity(if can_inc { 1.0 } else { 0.45 });
                hovered |= inc_btn.hovered();
                if can_inc && inc_btn.clicked() {
                    let next = step_slider_value(*value, min_v, max_v, step, origin, 1);
                    if (next - *value).abs() > 1e-6 {
                        *value = next;
                        changed = true;
                    }
                }
            }

            if randomize {
                let rnd_btn = ui
                    .tap_btn_with("__ft_rnd", |ui| {
                        crate::icons::icon(ui, "casino", 13.0)
                            .fg(if enabled { accent } else { TEXT_DIM });
                    })
                    .w(20.0)
                    .h(20.0)
                    .p(0.0)
                    .center()
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .r(4.0)
                    .enabled(enabled)
                    .opacity(if enabled { 1.0 } else { 0.45 });
                hovered |= rnd_btn.hovered();
                if enabled && rnd_btn.clicked() {
                    let next = randomize_slider_value(*value, min_v, max_v, step_override);
                    if (next - *value).abs() > 1e-6 {
                        *value = next;
                        changed = true;
                    }
                }
            }
        })
        .align_center()
        .gap(4.0)
        .w_frac(1.0);
    hovered |= row_resp.hovered();
    SliderResult { changed, hovered }
}

/// Unified LumenicMenu slider: static WidgetId (never drops drag mid-slide),
/// taller 14px track, stretched-hexagon chamfered container, and no focus outline on click.
#[allow(clippy::too_many_arguments)]
pub fn styled_slider(
    ui: &mut UiContext,
    id: &str,
    label: &str,
    value_text: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    accent: Color,
    enabled: bool,
    flat: bool,
) -> SliderResult {
    let mut changed = false;
    let mut hovered = false;
    ui.push_id(id);
    let col = ui.col(|ui| {
        ui.row(|ui| {
            ui.txt(label)
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(if enabled { TEXT_PRIMARY } else { TEXT_DIM })
                .ellipsis()
                .grow(1.0);
            if !value_text.is_empty() {
                ui.txt(value_text)
                    .sz(crate::theme::fs(11.0))
                    .medium()
                    .fg(if enabled { accent } else { TEXT_DIM });
            }
        })
        .align_center()
        .gap(6.0);

        let res = render_slider_track(
            ui,
            value,
            range,
            accent,
            enabled,
            None,
            SliderTrackOverrides::default(),
        );
        changed = res.changed;
        hovered = res.hovered;
    });
    let mut col_resp = if flat {
        col.px(2.0).py(3.0).gap(4.0).w_frac(1.0)
    } else {
        col.px(10.0)
            .py(7.0)
            .gap(5.0)
            .bg(card_inner_bg())
            .hover_bg(tile_idle_hover())
            .bd(1.0, border_subtle())
            .bevel(8.0)
            .opacity(if enabled { 1.0 } else { 0.48 })
            .grow(1.0)
    };
    hovered |= col_resp.hovered();
    ui.pop_id();
    SliderResult { changed, hovered }
}

pub struct TileColors {
    pub bg: Color,
    pub hover_bg: Color,
    pub border: Color,
    pub icon: Color,
    pub title: Color,
    pub status: Color,
}

/// Shared color resolution for Quick Menu action tiles and Main Menu utility tiles.
pub fn resolve_tile_colors(active: bool, enabled: bool, active_color: Color) -> TileColors {
    if !enabled {
        TileColors {
            bg: TILE_DISABLED_BG,
            hover_bg: TILE_DISABLED_BG,
            border: Color::rgba(100, 116, 139, 32),
            icon: TEXT_DIM,
            title: TEXT_DIM,
            status: TEXT_DIM,
        }
    } else if active {
        TileColors {
            bg: crate::theme::tint_bg(active_color, 54),
            hover_bg: crate::theme::tint_bg(active_color, 78),
            border: tint_alpha(active_color, 195),
            icon: active_color,
            title: TEXT_PRIMARY,
            status: active_color,
        }
    } else {
        TileColors {
            bg: tile_idle_bg(),
            hover_bg: tile_idle_hover(),
            border: border_subtle(),
            icon: Color::rgb(203, 213, 225),
            title: TEXT_PRIMARY,
            status: TEXT_MUTED,
        }
    }
}

/// Shared pointy-hexagon avatar with uppercase initial fallback.
pub fn hex_avatar(
    ui: &mut UiContext,
    tex: Option<TextureId>,
    name: &str,
    fallback_initial: char,
    size: f32,
    border_col: Color,
    border_w: f32,
) {
    if let Some(tex) = tex {
        ui.img(tex)
            .w(size)
            .h(size)
            .fit(ImageFit::Cover)
            .hexagon_pointy()
            .r(3.0)
            .bd(border_w, border_subtle());
        return;
    }
    let init = name
        .chars()
        .next()
        .unwrap_or(fallback_initial)
        .to_ascii_uppercase()
        .to_string();
    ui.col(|ui| {
        ui.txt(&init)
            .sz(crate::theme::fs((size * 0.36).clamp(10.0, 16.0)))
            .bold()
            .align(TextAlign::Center)
            .fg(border_col);
    })
    .center()
    .w(size)
    .h(size)
    .bg(crate::theme::tint_bg(border_col, 28))
    .bd(border_w, border_subtle())
    .hexagon_pointy()
    .r(3.0);
}

/// Maps an instance privacy label to its accent pill color.
/// ASCII case-insensitive substring test; `needle_lower` must already be ASCII-lowercased.
pub fn contains_ascii_ci(haystack: &str, needle_lower: &str) -> bool {
    let n = needle_lower.as_bytes();
    n.is_empty()
        || haystack
            .as_bytes()
            .windows(n.len())
            .any(|w| w.eq_ignore_ascii_case(n))
}

pub fn privacy_badge_color(privacy: &str, accent: Color) -> Color {
    let lower = privacy.to_ascii_lowercase();
    if lower.contains("public") {
        EMERALD
    } else if lower.contains("invite") {
        AMBER
    } else if lower.contains("group") {
        Color::rgb(56, 189, 248)
    } else {
        accent
    }
}

/// Renders a single key-value stat row inside info modals.
/// Standard accent "Retry" button for failed detail loads.
pub fn retry_btn(ui: &mut UiContext, id: &str, accent: Color) -> bool {
    let label = crate::i18n::t("common.retry");
    ui.tap_btn_with(id, |ui| {
        ui.txt(label.as_ref())
            .sz(crate::theme::fs(11.0))
            .bold()
            .fg(TEXT_PRIMARY);
    })
    .min_h(36.0)
    .px(14.0)
    .py(6.0)
    .bg(crate::theme::tint_bg(accent, 48))
    .hover_bg(crate::theme::tint_bg(accent, 78))
    .bd(1.0, tint_alpha(accent, 175))
    .bevel_rounded(6.0, 1.3)
    .clicked()
}

pub fn info_stat_row(ui: &mut UiContext, label: &str, value: &str, value_col: Color, px_pad: f32) {
    ui.row(|ui| {
        ui.txt(label)
            .sz(crate::theme::fs(11.5))
            .fg(TEXT_MUTED);
        ui.txt(value)
            .sz(crate::theme::fs(11.5))
            .semibold()
            .align(TextAlign::Right)
            .fg(value_col)
            .wrap()
            .grow(1.0);
    })
    .align_center()
    .gap(10.0)
    .px(px_pad)
    .py(6.0)
    .bg(card_inner_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(5.0, 1.3);
}

/// Instance privacy values (as sent to CVR) and their display labels.
pub const INSTANCE_PRIVACY_OPTIONS: [(&str, &str); 8] = [
    ("Public", "Public"),
    ("FriendsOfFriends", "Friends+"),
    ("Friends", "Friends"),
    ("EveryoneCanInvite", "Invite+"),
    ("OwnerMustInvite", "Invite"),
    ("Group", "Group"),
    ("GroupPlus", "Group+"),
    ("GroupPublic", "Group Public"),
];

/// Instance region values and their display labels.
pub const INSTANCE_REGION_OPTIONS: [(&str, &str); 3] = [("Eu", "EU"), ("Us", "US"), ("As", "Asia")];

pub fn instance_privacy_label(value: &str) -> &str {
    INSTANCE_PRIVACY_OPTIONS
        .iter()
        .find(|(v, _)| *v == value)
        .map(|(_, l)| *l)
        .unwrap_or(value)
}

pub fn instance_region_label(value: &str) -> &str {
    INSTANCE_REGION_OPTIONS
        .iter()
        .find(|(v, _)| *v == value)
        .map(|(_, l)| *l)
        .unwrap_or(value)
}

pub fn is_group_privacy(privacy: &str) -> bool {
    matches!(privacy, "Group" | "GroupPlus" | "GroupPublic")
}

/// Shared Create Instance form (privacy rows, group picker, region selector, error, Create & Join / Drop Portal).
#[allow(clippy::too_many_arguments)]
pub fn render_create_instance_form(
    ui: &mut UiContext,
    id_prefix: &str,
    world_id: &str,
    privacy: &mut String,
    region: &mut String,
    group_id: &mut String,
    my_groups: &[UserGroupItem],
    creating: bool,
    error_text: &str,
    compact_buttons: bool,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    render_instance_options_picker(
        ui,
        id_prefix,
        privacy,
        region,
        group_id,
        my_groups,
        5,
        compact_buttons,
        accent,
        actions,
    );

    if !error_text.is_empty() {
        ui.txt(error_text)
            .sz(crate::theme::fs(11.0))
            .fg(AMBER)
            .wrap();
    }

    let is_group_privacy = is_group_privacy(privacy);
    let missing_group = is_group_privacy && group_id.is_empty();
    let disabled = creating || missing_group;
    let action_py = if compact_buttons { 6.0 } else { 9.0 };
    let action_r = if compact_buttons { 6.0 } else { 6.5 };

    ui.row(|ui| {
        for (btn_suffix, idle_lbl, col, drop_portal) in [
            ("create", "Create & Join", EMERALD, false),
            ("portal", "Create & Drop Portal", accent, true),
        ] {
            if ui
                .tap_btn_with(&format!("{id_prefix}_{btn_suffix}"), |ui| {
                    ui.txt(if creating { "Creating..." } else { idle_lbl })
                        .sz(crate::theme::fs(11.0))
                        .bold()
                        .align(TextAlign::Center)
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);
                })
                .grow(1.0)
                .py(action_py)
                .bg(if creating {
                    crate::theme::tint_bg(AMBER, 45)
                } else {
                    crate::theme::tint_bg(col, 50)
                })
                .hover_bg(if disabled {
                    crate::theme::tint_bg(AMBER, 45)
                } else {
                    crate::theme::tint_bg(col, 84)
                })
                .bd(
                    1.5,
                    if creating {
                        tint_alpha(AMBER, 180)
                    } else {
                        tint_alpha(col, 195)
                    },
                )
                .bevel_rounded(action_r, 1.3)
                .opacity(if disabled { 0.55 } else { 1.0 })
                .clicked()
                && !disabled
            {
                push_click(actions);
                actions.push(UiAction::ContentCreateInstance {
                    world_id: String::from(world_id),
                    privacy: privacy.clone(),
                    region: region.clone(),
                    group_id: if is_group_privacy {
                        group_id.clone()
                    } else {
                        String::new()
                    },
                    drop_portal,
                });
            }
        }
    })
    .gap(8.0);
}

/// Privacy rows (`privacy_per_row` buttons each), group picker for group privacies, and region row.
/// Pushes `SetInstanceDefaults` whenever a choice changes.
#[allow(clippy::too_many_arguments)]
pub fn render_instance_options_picker(
    ui: &mut UiContext,
    id_prefix: &str,
    privacy: &mut String,
    region: &mut String,
    group_id: &mut String,
    my_groups: &[UserGroupItem],
    privacy_per_row: usize,
    compact_buttons: bool,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let mut defaults_changed = false;
    let priv_py = if compact_buttons { 5.0 } else { 6.0 };
    for row_items in INSTANCE_PRIVACY_OPTIONS.chunks(privacy_per_row.max(1)) {
        ui.row(|ui| {
            for &(val, lbl) in row_items {
                let active = privacy.as_str() == val;
                if ui
                    .tap_btn_with(&format!("{id_prefix}_priv_{val}"), |ui| {
                        ui.txt(lbl)
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .align(TextAlign::Center)
                            .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                            .grow(1.0);
                    })
                    .grow(1.0)
                    .py(priv_py)
                    .bg(if active {
                        crate::theme::tint_bg(accent, 48)
                    } else {
                        tile_idle_bg()
                    })
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                    .bevel_rounded(5.5, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    if privacy.as_str() != val {
                        *privacy = String::from(val);
                        defaults_changed = true;
                    }
                }
            }
        })
        .gap(5.0);
    }

    if is_group_privacy(privacy) {
        if !my_groups.is_empty() && !my_groups.iter().any(|g| g.id == *group_id) {
            *group_id = my_groups[0].id.clone();
        }
        if my_groups.is_empty() {
            ui.txt("You are not in any groups.")
                .sz(crate::theme::fs(11.0))
                .fg(AMBER);
        } else {
            ui.hscroll(&format!("{id_prefix}_grp_pick"), |ui| {
                for g in my_groups {
                    let active = *group_id == g.id;
                    let lbl = if g.tag.is_empty() {
                        g.name.clone()
                    } else {
                        format!("[{}] {}", g.tag, g.name)
                    };
                    if ui
                        .tap_btn_with(&format!("{id_prefix}_g_{}", g.id), |ui| {
                            ui.txt(&lbl)
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED });
                        })
                        .px(9.0)
                        .py(5.0)
                        .bg(if active {
                            crate::theme::tint_bg(EMERALD, 48)
                        } else {
                            card_inner_bg()
                        })
                        .hover_bg(tile_idle_hover())
                        .bd(
                            1.0,
                            if active {
                                tint_alpha(EMERALD, 185)
                            } else {
                                border_subtle()
                            },
                        )
                        .bevel_rounded(5.0, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        if *group_id != g.id {
                            *group_id = g.id.clone();
                            defaults_changed = true;
                        }
                    }
                }
            })
            .gap(4.0)
            .no_scrollbar();
        }
    }

    ui.txt(crate::i18n::t("cb.region").as_ref())
        .sz(crate::theme::fs(11.0))
        .semibold()
        .fg(TEXT_MUTED);
    ui.row(|ui| {
        for (val, lbl) in INSTANCE_REGION_OPTIONS {
            let active = region.as_str() == val;
            if ui
                .tap_btn_with(&format!("{id_prefix}_reg_{val}"), |ui| {
                    ui.txt(lbl)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .align(TextAlign::Center)
                        .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                        .grow(1.0);
                })
                .grow(1.0)
                .py(if compact_buttons { 5.5 } else { 6.5 })
                .bg(if active {
                    crate::theme::tint_bg(accent, 48)
                } else {
                    tile_idle_bg()
                })
                .hover_bg(tile_idle_hover())
                .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                .bevel_rounded(5.5, 1.3)
                .clicked()
            {
                push_click(actions);
                if region.as_str() != val {
                    *region = String::from(val);
                    defaults_changed = true;
                }
            }
        }
    })
    .gap(if compact_buttons { 5.0 } else { 6.0 });

    if defaults_changed {
        actions.push(UiAction::SetInstanceDefaults {
            privacy: privacy.clone(),
            region: region.clone(),
            group_id: group_id.clone(),
        });
    }
}

pub const DEFAULT_LONG_PRESS_SECS: f32 = 0.85;
pub const LONG_PRESS_GRACE_SECS: f32 = 0.25;

#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonGestureResult {
    pub clicked: bool,
    pub double_clicked: bool,
    pub long_pressed: bool,
    /// Normalized 0.0..=1.0 charge progress while holding a long-press button.
    pub hold_progress: f32,
}

/// Evaluates click, double-click, and long-press gestures for any button.
/// Pass `long_press_secs: Some(0.55)` to enable hold detection and automatic release-click suppression.
#[allow(clippy::too_many_arguments)]
pub fn eval_button_gestures(
    gestures: &mut crate::state::ButtonGestureState,
    widget_id: &str,
    enabled: bool,
    hovered: bool,
    raw_clicked: bool,
    raw_double_clicked: bool,
    enable_double_click: bool,
    long_press_secs: Option<f32>,
) -> ButtonGestureResult {
    if !enabled {
        return ButtonGestureResult::default();
    }

    let mut result = ButtonGestureResult::default();

    if let Some(target_secs) = long_press_secs {
        let threshold = target_secs.clamp(0.25, 3.0);
        if gestures.left_down && hovered {
            if gestures.active_id != widget_id {
                gestures.active_id.clear();
                gestures.active_id.push_str(widget_id);
                gestures.elapsed_secs = 0.0;
                gestures.triggered = false;
                gestures.started_sound_emitted = false;
            }
            gestures.charging_this_frame = true;
            if !gestures.triggered {
                gestures.elapsed_secs += gestures.frame_dt;
                if gestures.elapsed_secs >= threshold {
                    gestures.triggered = true;
                    gestures.suppress_click_id.clear();
                    gestures.suppress_click_id.push_str(widget_id);
                    gestures.pending_sound = Some("LongPress");
                    result.long_pressed = true;
                    result.hold_progress = 1.0;
                } else if gestures.elapsed_secs > LONG_PRESS_GRACE_SECS {
                    if !gestures.started_sound_emitted {
                        gestures.started_sound_emitted = true;
                        gestures.pending_sound = Some("LongPressStart");
                    }
                    let span = (threshold - LONG_PRESS_GRACE_SECS).max(0.05);
                    result.hold_progress =
                        ((gestures.elapsed_secs - LONG_PRESS_GRACE_SECS) / span).clamp(0.0, 1.0);
                }
            }
        }
    }

    let suppressed = gestures.suppress_click_id == widget_id;
    if suppressed && raw_clicked {
        gestures.suppress_click_id.clear();
    }

    if !suppressed {
        if enable_double_click && raw_double_clicked {
            result.double_clicked = true;
        } else if raw_clicked {
            result.clicked = true;
        }
    }

    result
}

/// Renders a sleek sweeping bottom progress bar + subtle tinted glow overlay over `rect`
/// while a long-press action is charging (`progress` in `0.0..=1.0`).
pub fn render_long_press_fill(
    ui: &mut UiContext,
    rect: Option<Rect>,
    progress: f32,
    color: Color,
) {
    let Some(r) = rect else {
        return;
    };
    let p = progress.clamp(0.0, 1.0);
    if p <= 0.005 || r.w <= 4.0 || r.h <= 4.0 {
        return;
    }

    let inset = 2.0_f32;
    let bar_max_w = (r.w - inset * 2.0).max(2.0);
    let bar_w = (bar_max_w * p).max(4.0);
    let bar_h = 4.0_f32;
    let tint_alpha_u8 = (18.0 + 48.0 * p).round() as u8;

    ui.overlay(|ui| {
        // Subtle sweeping wash over the button face
        ui.col(|_| {})
            .pos(r.x, r.y)
            .w((r.w * p).max(4.0))
            .h(r.h)
            .bg(crate::theme::tint_bg(color, tint_alpha_u8))
            .bevel_rounded(6.5, 1.3)
            .passthrough();

        // Crisp glowing bottom charge bar
        ui.col(|_| {})
            .pos(r.x + inset, r.y + r.h - bar_h - inset)
            .w(bar_w)
            .h(bar_h)
            .bg(color)
            .r(2.0)
            .passthrough();
    });
}

/// Compact Copy ID button with in-button "Copied!" feedback for 1.6s.
pub fn copy_id_btn(
    ui: &mut UiContext,
    gestures: &mut crate::state::ButtonGestureState,
    id: &str,
    value: &str,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    if value.is_empty() {
        return;
    }
    let copied = gestures.feedback_label(id).is_some();
    let lbl = gestures.feedback_label(id).unwrap_or("Copy ID");
    let col = if copied { EMERALD } else { accent };
    if ui
        .tap_btn_with(id, |ui| {
            ui.row(|ui| {
                crate::icons::icon(
                    ui,
                    if copied {
                        crate::icons::CHECK
                    } else {
                        "content_copy"
                    },
                    12.5,
                )
                .fg(col);
                ui.txt(lbl)
                    .sz(crate::theme::fs(11.0))
                    .semibold()
                    .fg(if copied { TEXT_PRIMARY } else { TEXT_MUTED });
            })
            .align_center()
            .gap(4.0);
        })
        .px(9.0)
        .py(5.0)
        .bg(if copied {
            crate::theme::tint_bg(EMERALD, 45)
        } else {
            tile_idle_bg()
        })
        .hover_bg(if copied {
            crate::theme::tint_bg(EMERALD, 65)
        } else {
            tile_idle_hover()
        })
        .bd(
            1.0,
            if copied {
                tint_alpha(EMERALD, 185)
            } else {
                border_subtle()
            },
        )
        .bevel_rounded(6.0, 1.3)
        .clicked()
    {
        push_click(actions);
        gestures.set_feedback(id, "Copied!", 1.6);
        actions.push(UiAction::CopyText {
            text: value.to_owned(),
        });
    }
}

/// Inline X clear button rendered inside search/filter rows whenever `input` is non-empty.
pub fn search_clear_btn(
    ui: &mut UiContext,
    id: &str,
    input: &mut lumenic::TextEditState,
    actions: &mut Vec<UiAction>,
) -> bool {
    if input.text().is_empty() {
        return false;
    }
    if ui
        .tap_btn_with(id, |ui| {
            crate::icons::icon(ui, crate::icons::CLOSE, 13.0).fg(TEXT_MUTED);
        })
        .px(6.0)
        .py(5.0)
        .center()
        .bg(tile_idle_bg())
        .hover_bg(tile_idle_hover())
        .bd(1.0, border_subtle())
        .bevel_rounded(5.0, 1.2)
        .clicked()
    {
        push_click(actions);
        *input = lumenic::TextEditState::new();
        return true;
    }
    false
}

/// Floating scroll-to-top button shown over the bottom-right of `scroll_rect` when scrolled past `220px`.
pub fn scroll_to_top_overlay(
    ui: &mut UiContext,
    scroll_id: &str,
    btn_id: &str,
    scroll_rect: Option<Rect>,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let Some(r) = scroll_rect else {
        return;
    };
    if ui.scroll_offset(scroll_id) <= 220.0 || r.w < 60.0 || r.h < 60.0 {
        return;
    }
    let btn_sz = 32.0_f32;
    ui.overlay(|ui| {
        if ui
            .tap_btn_with(btn_id, |ui| {
                crate::icons::icon(ui, "keyboard_arrow_up", 18.0).fg(accent);
            })
            .pos(r.x + r.w - btn_sz - 10.0, r.y + r.h - btn_sz - 10.0)
            .w(btn_sz)
            .h(btn_sz)
            .p(0.0)
            .center()
            .bg(crate::theme::tint_bg(accent, 64))
            .hover_bg(crate::theme::tint_bg(accent, 100))
            .bd(1.0, border_subtle())
            .bevel_rounded(7.5, 1.3)
            .shadow(10.0, Color::rgba(0, 0, 0, 150))
            .clicked()
        {
            push_click(actions);
            ui.scroll_to(scroll_id, 0.0);
        }
    });
}

/// Shared empty-state placeholder with icon, title, subtitle, and optional recovery action button.
pub fn empty_state(
    ui: &mut UiContext,
    icon: &str,
    title: &str,
    subtitle: &str,
    action_btn: Option<(&str, &str)>,
    accent: Color,
    actions: &mut Vec<UiAction>,
) -> bool {
    let mut action_clicked = false;
    ui.col(|ui| {
        crate::icons::icon(ui, icon, 30.0).fg(TEXT_DIM);
        ui.txt(title)
            .sz(crate::theme::fs(13.0))
            .semibold()
            .fg(TEXT_PRIMARY);
        if !subtitle.is_empty() {
            ui.txt(subtitle)
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_MUTED)
                .align(TextAlign::Center)
                .wrap();
        }
        if let Some((btn_id, btn_lbl)) = action_btn {
            if ui
                .tap_btn_with(btn_id, |ui| {
                    ui.txt(btn_lbl)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY);
                })
                .px(14.0)
                .py(6.0)
                .bg(crate::theme::tint_bg(accent, 45))
                .hover_bg(crate::theme::tint_bg(accent, 78))
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3)
                .clicked()
            {
                push_click(actions);
                action_clicked = true;
            }
        }
    })
    .center()
    .grow(1.0)
    .gap(7.0)
    .p(16.0);
    action_clicked
}

/// Shimmering skeleton card grid shown while paginated lists or profile content are loading.
pub fn shimmer_card_grid(ui: &mut UiContext, cols: usize, rows: usize, card_h: f32) {
    let cols = cols.max(1);
    let rows = rows.max(1);
    ui.col(|ui| {
        for _ in 0..rows {
            ui.row(|ui| {
                for _ in 0..cols {
                    ui.col(|ui| {
                        ui.col(|_| {})
                            .w_frac(1.0)
                            .h((card_h - 34.0).max(40.0))
                            .bg(tile_idle_bg())
                            .bevel_rounded(6.0, 1.2)
                            .shimmer();
                        ui.col(|_| {})
                            .w_frac(0.72)
                            .h(12.0)
                            .bg(tile_idle_bg())
                            .r(4.0)
                            .shimmer();
                    })
                    .grow(1.0)
                    .p(7.0)
                    .gap(7.0)
                    .bg(card_inner_bg())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(8.5, 1.3);
                }
            })
            .gap(8.0);
        }
    })
    .grow(1.0)
    .gap(8.0);
}

pub(crate) fn is_leap_year(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

pub(crate) fn days_in_month(y: i32, m: u8) -> u8 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(y) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Returns Monday = 0 .. Sunday = 6 (Sakamoto's algorithm).
pub(crate) fn weekday_mon0(year: i32, month: u8, day: u8) -> usize {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let m = month.clamp(1, 12) as usize;
    let y = if m < 3 { year - 1 } else { year };
    let sun0 = (y + y / 4 - y / 100 + y / 400 + T[m - 1] + day as i32).rem_euclid(7) as usize;
    (sun0 + 6) % 7
}

pub(crate) fn parse_iso_date(date_text: &str) -> (i32, u8, u8) {
    let mut parts = date_text.trim().split('-');
    if let (Some(ys), Some(ms), Some(ds)) = (parts.next(), parts.next(), parts.next()) {
        if let (Ok(y), Ok(m), Ok(d)) = (ys.parse::<i32>(), ms.parse::<u8>(), ds.parse::<u8>()) {
            if (1970..=2200).contains(&y) && (1..=12).contains(&m) {
                let clamped_d = d.clamp(1, days_in_month(y, m));
                return (y, m, clamped_d);
            }
        }
    }
    (2026, 12, 21)
}

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const WEEKDAY_LONG: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

const WEEKDAY_SHORT: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Shared Clock & full monthly Calendar popout modal for Main Menu and Quick Menu.
/// Returns `true` to remain open, `false` when dismissed.
#[allow(clippy::too_many_arguments)]
pub fn render_calendar_modal(
    ui: &mut UiContext,
    clock_text: &str,
    date_text: &str,
    view_year: &mut i32,
    view_month: &mut u8,
    accent: Color,
    actions: &mut Vec<UiAction>,
    prefix: &str,
) -> bool {
    let (today_y, today_m, today_d) = parse_iso_date(date_text);
    if *view_year < 1970 || *view_year > 2200 || !(1..=12).contains(view_month) {
        *view_year = today_y;
        *view_month = today_m;
    }

    let vy = *view_year;
    let vm = *view_month;
    let is_current_month = vy == today_y && vm == today_m;

    let clock_disp = if clock_text.is_empty() {
        "--:--"
    } else {
        clock_text
    };
    let today_wd = WEEKDAY_LONG[weekday_mon0(today_y, today_m, today_d)];
    let today_month_name = MONTH_NAMES[(today_m - 1) as usize];
    let full_date_disp = format!("{today_wd}, {today_month_name} {today_d}, {today_y}");
    let view_month_title = format!("{} {}", MONTH_NAMES[(vm - 1) as usize], vy);

    let first_wd = weekday_mon0(vy, vm, 1);
    let cur_days = days_in_month(vy, vm);
    let (prev_y, prev_m) = if vm == 1 { (vy - 1, 12) } else { (vy, vm - 1) };
    let prev_days = days_in_month(prev_y, prev_m);

    // 6x7 grid so modal height never jumps between months.
    let mut cells: [(u8, bool, bool); 42] = [(0, false, false); 42];
    for (idx, cell) in cells.iter_mut().enumerate() {
        if idx < first_wd {
            let day = prev_days - (first_wd - 1 - idx) as u8;
            *cell = (day, false, false);
        } else {
            let offset = (idx - first_wd) as u8;
            if offset < cur_days {
                let day = offset + 1;
                let is_today = is_current_month && day == today_d;
                *cell = (day, true, is_today);
            } else {
                let day = offset - cur_days + 1;
                *cell = (day, false, false);
            }
        }
    }

    let mut close = false;
    let mut nav_delta: i32 = 0;
    let mut jump_today = false;
    let card_w = if prefix == "qm" { 424.0 } else { 448.0 };

    ui.zstack(|ui| {
        if crate::theme::modal_scrim(
            ui,
            &format!("{prefix}_cal_scrim_fx"),
            &format!("{prefix}_cal_scrim_hit"),
        ) {
            close = true;
        }

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                    .col(|ui| {
                        // Hero clock + full date header
                        ui.row(|ui| {
                            ui.col(|ui| {
                                ui.txt(clock_disp)
                                    .sz(crate::theme::fs(28.0))
                                    .bold()
                                    .fg(TEXT_PRIMARY);
                                ui.txt(&full_date_disp)
                                    .sz(crate::theme::fs(12.0))
                                    .semibold()
                                    .fg(accent);
                            })
                            .gap(2.0)
                            .grow(1.0);

                            if ui
                                .tap_btn_with(&format!("{prefix}_cal_close"), |ui| {
                                    crate::icons::icon(ui, crate::icons::CLOSE, 14.0).fg(TEXT_MUTED);
                                })
                                .center()
                                .w(crate::theme::hit())
                                .h(crate::theme::hit())
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(7.0, 1.3)
                                .clicked()
                            {
                                close = true;
                            }
                        })
                        .align_center()
                        .w_frac(1.0)
                        .px(12.0)
                        .py(10.0)
                        .gap(10.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(9.0, 1.4);

                        // Month switcher bar
                        ui.row(|ui| {
                            if ui
                                .tap_btn_with(&format!("{prefix}_cal_prev"), |ui| {
                                    crate::icons::icon(ui, crate::icons::BACK, 16.0).fg(TEXT_PRIMARY);
                                })
                                .center()
                                .w(crate::theme::hit())
                                .h(crate::theme::hit())
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(7.0, 1.3)
                                .clicked()
                            {
                                nav_delta = -1;
                            }

                            ui.txt(&view_month_title)
                                .sz(crate::theme::fs(13.5))
                                .bold()
                                .align(TextAlign::Center)
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);

                            if !is_current_month {
                                let today_lbl = crate::i18n::t("clock.today");
                                if ui
                                    .tap_btn_with(&format!("{prefix}_cal_today"), |ui| {
                                        ui.txt(today_lbl.as_ref())
                                            .sz(crate::theme::fs(11.0))
                                            .semibold()
                                            .fg(accent);
                                    })
                                    .center()
                                    .min_h(crate::theme::hit())
                                    .px(10.0)
                                    .bg(crate::theme::tint_bg(accent, 34))
                                    .hover_bg(crate::theme::tint_bg(accent, 60))
                                    .bd(1.0, tint_alpha(accent, 140))
                                    .bevel_rounded(7.0, 1.3)
                                    .clicked()
                                {
                                    jump_today = true;
                                }
                            }

                            if ui
                                .tap_btn_with(&format!("{prefix}_cal_next"), |ui| {
                                    crate::icons::icon(ui, crate::icons::CHEVRON_RIGHT, 16.0)
                                        .fg(TEXT_PRIMARY);
                                })
                                .center()
                                .w(crate::theme::hit())
                                .h(crate::theme::hit())
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(7.0, 1.3)
                                .clicked()
                            {
                                nav_delta = 1;
                            }
                        })
                        .align_center()
                        .w_frac(1.0)
                        .gap(6.0);

                        // Calendar grid card
                        ui.col(|ui| {
                            // Weekday headers
                            ui.row(|ui| {
                                for (col_idx, wd) in WEEKDAY_SHORT.iter().enumerate() {
                                    let is_weekend = col_idx >= 5;
                                    ui.txt(wd)
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .align(TextAlign::Center)
                                        .fg(if is_weekend {
                                            tint_alpha(accent, 210)
                                        } else {
                                            TEXT_MUTED
                                        })
                                        .grow(1.0);
                                }
                            })
                            .w_frac(1.0)
                            .gap(4.0)
                            .pb(2.0);

                            // 6 week rows
                            for week in 0..6 {
                                ui.row(|ui| {
                                    for col_idx in 0..7 {
                                        let (day, in_month, is_today) = cells[week * 7 + col_idx];
                                        let is_weekend = col_idx >= 5;
                                        let day_str = day.to_string();
                                        let (bg, bd, bd_w, fg) = if is_today {
                                            (
                                                crate::theme::tint_bg(accent, 56),
                                                tint_alpha(accent, 215),
                                                1.5,
                                                TEXT_PRIMARY,
                                            )
                                        } else if in_month {
                                            (
                                                if is_weekend {
                                                    Color::rgba(36, 38, 44, 185)
                                                } else {
                                                    tile_idle_bg()
                                                },
                                                border_subtle(),
                                                1.0,
                                                TEXT_PRIMARY,
                                            )
                                        } else {
                                            (
                                                Color::rgba(18, 20, 24, 120),
                                                Color::rgba(148, 163, 184, 24),
                                                1.0,
                                                TEXT_DIM,
                                            )
                                        };
                                        ui.col(|ui| {
                                            let mut t = ui
                                                .txt(&day_str)
                                                .sz(crate::theme::fs(12.0))
                                                .align(TextAlign::Center)
                                                .fg(fg);
                                            if is_today {
                                                t = t.bold();
                                            } else if in_month {
                                                t = t.semibold();
                                            }
                                            let _ = t;
                                        })
                                        .center()
                                        .grow(1.0)
                                        .h(crate::theme::text_box(36.0))
                                        .bg(bg)
                                        .bd(bd_w, bd)
                                        .bevel_rounded(6.5, 1.2);
                                    }
                                })
                                .w_frac(1.0)
                                .gap(4.0);
                            }
                        })
                        .w_frac(1.0)
                        .p(8.0)
                        .gap(4.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(9.0, 1.4);
                    })
                    .w(card_w)
                    .p(16.0)
                    .gap(10.0)
                    .bg(Color::rgba(24, 24, 24, 250))
                    .bd(1.5, border_subtle())
                    .bevel_rounded(12.0, 2.0)
                    .shadow(22.0, Color::rgba(0, 0, 0, 200));
                let _ = card.hovered();
                ui.col(|_| {}).grow(1.0);
            })
            .w_frac(1.0);
            ui.col(|_| {}).grow(1.0);
        })
        .w_frac(1.0)
        .h_frac(1.0);
    })
    .w_frac(1.0)
    .h_frac(1.0);

    if nav_delta < 0 {
        push_click(actions);
        if *view_month == 1 {
            *view_year = (*view_year - 1).max(1970);
            *view_month = 12;
        } else {
            *view_month -= 1;
        }
    } else if nav_delta > 0 {
        push_click(actions);
        if *view_month == 12 {
            *view_year = (*view_year + 1).min(2200);
            *view_month = 1;
        } else {
            *view_month += 1;
        }
    } else if jump_today {
        push_click(actions);
        *view_year = today_y;
        *view_month = today_m;
    }

    if close {
        push_click(actions);
        false
    } else {
        true
    }
}

/// Icon, tone and label key for a CVR `UIMessageCategory` name.
pub fn notif_kind(category: &str) -> (&'static str, Color, &'static str) {
    match category {
        "Invite" => ("mail", Color::rgb(56, 189, 248), "notif.kind.invite"),
        "InviteRequests" => ("forward_to_inbox", Color::rgb(56, 189, 248), "notif.kind.invite_request"),
        "FriendRequests" => ("person_add", EMERALD, "notif.kind.friend"),
        "Votes" => ("how_to_vote", AMBER, "notif.kind.vote"),
        "Group" => ("groups", Color::rgb(167, 139, 250), "notif.kind.group"),
        "SystemNotif" => ("info", TEXT_MUTED, "notif.kind.system"),
        "Silenced" => ("notifications_off", TEXT_DIM, "notif.kind.silenced"),
        _ => ("notifications", TEXT_MUTED, "notif.kind.other"),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        days_in_month, effective_fine_tune_step, is_leap_year, parse_iso_date, step_slider_value,
        weekday_mon0,
    };

    #[test]
    fn calendar_math_handles_leap_years_and_weekdays() {
        assert!(is_leap_year(2024));
        assert!(is_leap_year(2000));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2026));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(parse_iso_date("2026-12-21"), (2026, 12, 21));
        // 2026-12-21 is Monday (0), 2024-02-29 is Thursday (3).
        assert_eq!(weekday_mon0(2026, 12, 21), 0);
        assert_eq!(weekday_mon0(2024, 2, 29), 3);
    }

    #[test]
    fn fine_tune_auto_detects_small_vs_large_ranges() {
        // Normalized / small ranges auto-scale by 0.01 in fixed mode.
        assert!((effective_fine_tune_step(1.0, 1.0, false) - 0.01).abs() < 1e-6);
        assert!((effective_fine_tune_step(1.0, 5.0, false) - 0.05).abs() < 1e-6);
        assert!((effective_fine_tune_step(2.0, 1.0, false) - 0.01).abs() < 1e-6);
        // Large ranges use the raw step.
        assert!((effective_fine_tune_step(100.0, 1.0, false) - 1.0).abs() < 1e-6);
        assert!((effective_fine_tune_step(70.0, 5.0, false) - 5.0).abs() < 1e-6);
        // Percent mode scales by % of span.
        assert!((effective_fine_tune_step(200.0, 5.0, true) - 10.0).abs() < 1e-5);
        assert!((effective_fine_tune_step(1.0, 5.0, true) - 0.05).abs() < 1e-6);
    }

    #[test]
    fn fine_tune_snaps_to_next_and_prev_step_multiples() {
        // Fractional value snaps cleanly to next/prev multiple of step.
        assert!((step_slider_value(1.22, 0.0, 100.0, 1.0, 0.0, 1) - 2.0).abs() < 1e-5);
        assert!((step_slider_value(1.22, 0.0, 100.0, 1.0, 0.0, -1) - 1.0).abs() < 1e-5);

        // Normalized 0..1 slider with auto-scaled 0.01 step.
        let s01 = effective_fine_tune_step(1.0, 1.0, false);
        assert!((step_slider_value(0.224, 0.0, 1.0, s01, 0.0, 1) - 0.23).abs() < 1e-5);
        assert!((step_slider_value(0.224, 0.0, 1.0, s01, 0.0, -1) - 0.22).abs() < 1e-5);

        // Exact multiples advance by a full step.
        assert!((step_slider_value(2.0, 0.0, 100.0, 1.0, 0.0, 1) - 3.0).abs() < 1e-5);
        assert!((step_slider_value(2.0, 0.0, 100.0, 1.0, 0.0, -1) - 1.0).abs() < 1e-5);

        // Step of 5 snaps to multiples of 5.
        assert!((step_slider_value(1.22, 0.0, 100.0, 5.0, 0.0, 1) - 5.0).abs() < 1e-5);
        assert!((step_slider_value(7.3, 0.0, 100.0, 5.0, 0.0, -1) - 5.0).abs() < 1e-5);
        assert!((step_slider_value(5.0, 0.0, 100.0, 5.0, 0.0, 1) - 10.0).abs() < 1e-5);

        // Negative values and range clamping.
        assert!((step_slider_value(-1.22, -10.0, 10.0, 1.0, 0.0, 1) - (-1.0)).abs() < 1e-5);
        assert!((step_slider_value(-1.22, -10.0, 10.0, 1.0, 0.0, -1) - (-2.0)).abs() < 1e-5);
        assert!((step_slider_value(99.5, 0.0, 100.0, 5.0, 0.0, 1) - 100.0).abs() < 1e-5);
        assert!((step_slider_value(0.2, 0.0, 100.0, 5.0, 0.0, -1) - 0.0).abs() < 1e-5);
    }
}
