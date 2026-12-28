use lumenic::TextEditState;

use crate::state::{AppState, ExtTextInputSlot, UiAction};

/// Routes a submitted ChilloutVR virtual keyboard value to the target Rust `TextEditState`
/// and emits any follow-up actions (search submit, profile save, extension submit).
pub fn commit_virtual_keyboard(
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    field_id: &str,
    text: &str,
) {
    match field_id {
        "mm_search_input" => {
            state.main_menu.search_input = TextEditState::with_text(text);
            let trimmed = text.trim();
            let filters_page = crate::main_menu::page_filter_active(state);
            if !trimmed.is_empty() && !filters_page {
                if state.main_menu.active_tab != "search" {
                    crate::main_menu::push_nav_history(state);
                }
                state.main_menu.active_tab = String::from("search");
                state.main_menu.search_scope_tab = String::from("search");
                state.main_menu.search_everywhere = false;
                state.main_menu.search_filter_kind = String::from("all");
                crate::main_menu::close_all_detail_overlays(actions);
                actions.push(UiAction::ContentGlobalSearch {
                    query: String::from(trimmed),
                });
            }
        }
        "mm_share_filter" => {
            state.main_menu.share_filter_input = TextEditState::with_text(text);
        }
        "mm_cat_create_input" => {
            state.main_menu.cb_create_cat_input = TextEditState::with_text(text);
        }
        "mm_cat_pick_filter" => {
            state.main_menu.cb_cat_picker_filter = TextEditState::with_text(text);
        }
        "mm_uix_cat_search" => {
            state.main_menu.uix_search_input = TextEditState::with_text(text);
        }
        other if other.starts_with("mm_uix_n_") || other.starts_with("mm_uix_t_") => {
            if let Some(full_key) = other.strip_prefix("mm_uix_n_") {
                if let Some((category, entry)) = full_key.split_once("::") {
                    if let Some((buf, _)) = state.main_menu.uix_text_inputs.get_mut(full_key) {
                        buf.set_text(text);
                    }
                    if let Ok(value) = text.trim().parse::<f64>() {
                        if value.is_finite() {
                            actions.push(UiAction::UixSetNumber {
                                category: category.to_owned(),
                                entry: entry.to_owned(),
                                value,
                                save: true,
                            });
                        }
                    }
                }
            } else if let Some(full_key) = other.strip_prefix("mm_uix_t_") {
                if let Some((category, entry)) = full_key.split_once("::") {
                    if let Some((buf, _)) = state.main_menu.uix_text_inputs.get_mut(full_key) {
                        buf.set_text(text);
                    }
                    actions.push(UiAction::UixSetString {
                        category: category.to_owned(),
                        entry: entry.to_owned(),
                        value: text.to_owned(),
                    });
                }
            }
        }
        "mm_grp_name_input" => {
            state.main_menu.group_name_input = TextEditState::with_text(text);
        }
        "mm_grp_desc_input" => {
            state.main_menu.group_desc_input = TextEditState::with_text(text);
        }
        "mm_gd_member_search" => {
            state.main_menu.group_member_search = TextEditState::with_text(text);
        }
        "mm_grp_inv_filter" => {
            state.main_menu.group_invite_filter = TextEditState::with_text(text);
        }
        "mm_prof_pronouns" => {
            let clipped: String = text.trim().chars().take(32).collect();
            state.main_menu.profile_pronouns_input = TextEditState::with_text(&clipped);
        }
        "mm_prof_bio" => {
            let clipped: String = text.trim().chars().take(512).collect();
            state.main_menu.profile_bio_input = TextEditState::with_text(&clipped);
        }
        "mm_ud_note_input" => {
            let clipped: String = text.trim().chars().take(512).collect();
            state.main_menu.user_note_input = TextEditState::with_text(&clipped);
        }
        "mm_aas_new_profile" => {
            let trimmed: String = text.trim().chars().take(12).collect();
            if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("default") {
                actions.push(UiAction::AvatarSaveProfile { profile: trimmed });
            }
            state.main_menu.aas_new_profile_input = TextEditState::new();
        }
        other if other.starts_with("mm_aas_num_") => {
            if let Some(param) = other.strip_prefix("mm_aas_num_") {
                if let Some((buf, last_host)) = state.main_menu.avatar_inputs.get_mut(param) {
                    buf.set_text(text);
                    if let Ok(value) = text.trim().parse::<f32>() {
                        if value.is_finite() {
                            *last_host = value;
                            actions.push(UiAction::AvatarSetParam {
                                param: param.to_owned(),
                                value,
                            });
                        }
                    }
                } else if let Ok(value) = text.trim().parse::<f32>() {
                    if value.is_finite() {
                        state
                            .main_menu
                            .avatar_inputs
                            .insert(param.to_owned(), (TextEditState::with_text(text), value));
                        actions.push(UiAction::AvatarSetParam {
                            param: param.to_owned(),
                            value,
                        });
                    }
                }
            }
        }
        other if other.starts_with("ext|") => {
            // Format: ext|<surface>|<ext_id>|<target_id>|<node_id>
            // Uses '|' instead of ':' because hub ext_ids contain ':' (e.g. "hub:lumenic.mods").
            let parts: Vec<&str> = other.splitn(5, '|').collect();
            if parts.len() == 5 {
                let widget_id = format!("ext_{}_{}_{}_{}", parts[1], parts[2], parts[3], parts[4]);
                state
                    .ext_text_inputs
                    .insert(widget_id, ExtTextInputSlot::new(text));
                actions.push(UiAction::ExtEvent {
                    ext_id: parts[2].to_owned(),
                    target_id: parts[3].to_owned(),
                    node_id: parts[4].to_owned(),
                    kind: String::from("submit"),
                    string_val: text.to_owned(),
                    float_val: 0.0,
                    bool_val: false,
                });
            }
        }
        _ => {}
    }
}
