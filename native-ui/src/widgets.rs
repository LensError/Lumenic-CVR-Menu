use lumenic::{Color, ImageFit, Rect, TextAlign, TextureId, UiContext};

use crate::state::{UiAction, UserGroupItem};
use crate::theme::{
    border_subtle, card_inner_bg, glow_intensity, push_click, tile_idle_bg, tile_idle_hover,
    tint_alpha, AMBER, BG_GLOW_FRAG, EMERALD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, TILE_DISABLED_BG,
};

pub struct SliderResult {
    pub changed: bool,
    pub hovered: bool,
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
                    .sz(crate::theme::fs(10.5))
                    .medium()
                    .fg(if enabled { accent } else { TEXT_DIM });
            }
        })
        .align_center()
        .gap(6.0);

        let mut resp = ui
            .slider("__track", value, range)
            .compact()
            .fill(accent)
            .no_bg()
            .borderless()
            .no_focus_ring()
            .track_h(14.0)
            .track_bg(tile_idle_bg())
            .track_bd(1.0, border_subtle())
            .enabled(enabled)
            .w_frac(1.0);
        changed = resp.changed();
        hovered = resp.hovered();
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
            bg: tint_alpha(active_color, 54),
            hover_bg: tint_alpha(active_color, 78),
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

/// Computes the 6-float uniform buffer for the cursor-follow hex-grid background shader.
pub fn compute_bg_glow_uniforms(
    ui: &UiContext,
    root_rect_opt: Option<[f32; 4]>,
    accent: Color,
) -> [f32; 6] {
    let [vw, vh] = ui.viewport_size();
    let root_rect = match root_rect_opt {
        Some([x, y, w, h]) if w > 1.0 && h > 1.0 => Rect::new(x, y, w, h),
        _ => Rect::new(0.0, 0.0, vw.max(1.0), vh.max(1.0)),
    };
    let (ptr_u, ptr_v, ptr_active) = if let Some([px, py]) = ui.pointer_pos() {
        let u = (px - root_rect.x) / root_rect.w.max(1.0);
        let v = (py - root_rect.y) / root_rect.h.max(1.0);
        let inside = (-0.25..=1.25).contains(&u) && (-0.25..=1.25).contains(&v);
        (
            u.clamp(0.0, 1.0),
            v.clamp(0.0, 1.0),
            if inside { 1.0 } else { 0.0 },
        )
    } else {
        (0.5, 0.5, 0.0)
    };
    let ac = accent.to_normalized_f32();
    let glow_active = ptr_active * glow_intensity();
    [ptr_u, ptr_v, glow_active, ac[0], ac[1], ac[2]]
}

/// Renders the passthrough background hex-glow shader viewport.
pub fn render_bg_glow(ui: &mut UiContext, id: &str, shader_key: u64, uniforms: [f32; 6]) {
    if crate::theme::glow_intensity() <= 0.001 {
        return;
    }
    ui.viewport(id, move |c2d, _s3d| {
        c2d.shader(shader_key, BG_GLOW_FRAG, &uniforms);
    })
    .w_frac(1.0)
    .h_frac(1.0)
    .no_bg()
    .borderless()
    .r(0.0)
    .passthrough();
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
            .bd(border_w, tint_alpha(border_col, 175));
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
    .bg(tint_alpha(border_col, 28))
    .bd(border_w, tint_alpha(border_col, 155))
    .hexagon_pointy()
    .r(3.0);
}

/// Maps an instance privacy label to its accent pill color.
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
pub fn info_stat_row(ui: &mut UiContext, label: &str, value: &str, value_col: Color, px_pad: f32) {
    ui.row(|ui| {
        ui.txt(label)
            .sz(crate::theme::fs(11.5))
            .fg(TEXT_MUTED)
            .grow(1.0);
        ui.txt(value)
            .sz(crate::theme::fs(11.5))
            .semibold()
            .align(TextAlign::Right)
            .fg(value_col);
    })
    .align_center()
    .px(px_pad)
    .py(6.0)
    .bg(card_inner_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(5.0, 1.3);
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
    let priv_rows: [&[(&str, &str)]; 2] = [
        &[
            ("Public", "Public"),
            ("FriendsOfFriends", "Friends+"),
            ("Friends", "Friends"),
            ("EveryoneCanInvite", "Invite+"),
            ("OwnerMustInvite", "Invite"),
        ],
        &[
            ("Group", "Group"),
            ("GroupPlus", "Group+"),
            ("GroupPublic", "Group Public"),
        ],
    ];
    let mut defaults_changed = false;
    let priv_py = if compact_buttons { 5.0 } else { 6.0 };
    for row_items in priv_rows {
        ui.row(|ui| {
            for &(val, lbl) in row_items {
                let active = privacy.as_str() == val;
                if ui
                    .btn_with(&format!("{id_prefix}_priv_{val}"), |ui| {
                        ui.txt(lbl)
                            .sz(crate::theme::fs(10.0))
                            .semibold()
                            .align(TextAlign::Center)
                            .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                            .grow(1.0);
                    })
                    .grow(1.0)
                    .py(priv_py)
                    .bg(if active {
                        tint_alpha(accent, 48)
                    } else {
                        tile_idle_bg()
                    })
                    .hover_bg(tile_idle_hover())
                    .bd(
                        1.0,
                        if active {
                            tint_alpha(accent, 190)
                        } else {
                            border_subtle()
                        },
                    )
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

    let is_group_privacy = matches!(privacy.as_str(), "Group" | "GroupPlus" | "GroupPublic");
    if is_group_privacy {
        if !my_groups.is_empty() && !my_groups.iter().any(|g| g.id == *group_id) {
            *group_id = my_groups[0].id.clone();
        }
        if my_groups.is_empty() {
            ui.txt("You are not in any groups.")
                .sz(crate::theme::fs(10.5))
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
                        .btn_with(&format!("{id_prefix}_g_{}", g.id), |ui| {
                            ui.txt(&lbl)
                                .sz(crate::theme::fs(10.0))
                                .semibold()
                                .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED });
                        })
                        .px(9.0)
                        .py(5.0)
                        .bg(if active {
                            tint_alpha(EMERALD, 48)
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

    ui.txt("Region")
        .sz(crate::theme::fs(10.5))
        .semibold()
        .fg(TEXT_MUTED);
    ui.row(|ui| {
        for (val, lbl) in [("Eu", "EU"), ("Us", "US"), ("As", "Asia")] {
            let active = region.as_str() == val;
            if ui
                .btn_with(&format!("{id_prefix}_reg_{val}"), |ui| {
                    ui.txt(lbl)
                        .sz(crate::theme::fs(10.5))
                        .semibold()
                        .align(TextAlign::Center)
                        .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                        .grow(1.0);
                })
                .grow(1.0)
                .py(if compact_buttons { 5.5 } else { 6.5 })
                .bg(if active {
                    tint_alpha(accent, 48)
                } else {
                    tile_idle_bg()
                })
                .hover_bg(tile_idle_hover())
                .bd(
                    1.0,
                    if active {
                        tint_alpha(accent, 190)
                    } else {
                        border_subtle()
                    },
                )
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

    if !error_text.is_empty() {
        ui.txt(error_text)
            .sz(crate::theme::fs(10.5))
            .fg(AMBER)
            .wrap();
    }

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
                .btn_with(&format!("{id_prefix}_{btn_suffix}"), |ui| {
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
                    tint_alpha(AMBER, 45)
                } else {
                    tint_alpha(col, 50)
                })
                .hover_bg(if disabled {
                    tint_alpha(AMBER, 45)
                } else {
                    tint_alpha(col, 84)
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
            .bg(tint_alpha(color, tint_alpha_u8))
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
        .btn_with(id, |ui| {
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
                    .sz(crate::theme::fs(10.5))
                    .semibold()
                    .fg(if copied { TEXT_PRIMARY } else { TEXT_MUTED });
            })
            .align_center()
            .gap(4.0);
        })
        .px(9.0)
        .py(5.0)
        .bg(if copied {
            tint_alpha(EMERALD, 45)
        } else {
            tile_idle_bg()
        })
        .hover_bg(if copied {
            tint_alpha(EMERALD, 65)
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
        .btn_with(id, |ui| {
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
            .btn_with(btn_id, |ui| {
                crate::icons::icon(ui, "keyboard_arrow_up", 18.0).fg(accent);
            })
            .pos(r.x + r.w - btn_sz - 10.0, r.y + r.h - btn_sz - 10.0)
            .w(btn_sz)
            .h(btn_sz)
            .p(0.0)
            .center()
            .bg(tint_alpha(accent, 64))
            .hover_bg(tint_alpha(accent, 100))
            .bd(1.0, tint_alpha(accent, 195))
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
                .btn_with(btn_id, |ui| {
                    ui.txt(btn_lbl)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY);
                })
                .px(14.0)
                .py(6.0)
                .bg(tint_alpha(accent, 45))
                .hover_bg(tint_alpha(accent, 78))
                .bd(1.0, tint_alpha(accent, 175))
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
