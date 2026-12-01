use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// Metadata for a built-in locale embedded at compile time from `locales/*.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuiltinLocaleMeta {
    pub code: &'static str,
    pub native_name: &'static str,
    pub english_name: &'static str,
    pub native_validated: bool,
}

include!(concat!(env!("OUT_DIR"), "/locales_gen.rs"));

static BUILTIN_CACHE: OnceLock<RwLock<HashMap<String, &'static HashMap<String, String>>>> =
    OnceLock::new();

#[derive(Default)]
struct LocaleRuntime {
    active_code: String,
    override_code: String,
    override_map: HashMap<String, String>,
}

thread_local! {
    static LOCALE_RT: RefCell<LocaleRuntime> = RefCell::new(LocaleRuntime {
        active_code: String::from("en"),
        override_code: String::new(),
        override_map: HashMap::new(),
    });
}

fn parse_flat_json(raw: &str) -> Result<HashMap<String, String>, String> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid locale JSON: {e}"))?;
    let Some(obj) = val.as_object() else {
        return Err(String::from("locale JSON root must be an object"));
    };
    let mut map = HashMap::with_capacity(obj.len());
    for (k, v) in obj {
        if k.starts_with('_') {
            continue;
        }
        if let Some(s) = v.as_str() {
            map.insert(k.clone(), s.to_owned());
        }
    }
    Ok(map)
}

fn en_map() -> &'static HashMap<String, String> {
    builtin_map("en").expect("en.json must be present in locales/")
}

pub fn builtin_map(code: &str) -> Option<&'static HashMap<String, String>> {
    let cache = BUILTIN_CACHE.get_or_init(|| RwLock::new(HashMap::new()));
    if let Ok(guard) = cache.read() {
        if let Some(&map) = guard.get(code) {
            return Some(map);
        }
    }
    let raw = builtin_raw_json(code)?;
    let parsed = Box::leak(Box::new(parse_flat_json(raw).unwrap_or_default()));
    if let Ok(mut guard) = cache.write() {
        let entry = guard.entry(code.to_owned()).or_insert(parsed);
        return Some(*entry);
    }
    Some(parsed)
}

pub fn normalize_locale_code(code: &str) -> &str {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        "en"
    } else {
        trimmed
    }
}

/// Sets the active locale code for the current thread (call at the start of each render entry point).
pub fn set_active_locale(code: &str) {
    let norm = normalize_locale_code(code);
    LOCALE_RT.with(|rt| {
        let mut r = rt.borrow_mut();
        if r.active_code != norm {
            r.active_code.clear();
            r.active_code.push_str(norm);
        }
    });
}

pub fn active_locale_code() -> String {
    LOCALE_RT.with(|rt| rt.borrow().active_code.clone())
}

/// Installs or clears an external runtime override table for `code` (loaded from UserData/LumenicMenu/locales/{code}.json).
pub fn set_locale_override_json(code: &str, json: Option<&str>) -> Result<(), String> {
    let norm = normalize_locale_code(code);
    let parsed = match json {
        Some(raw) if !raw.trim().is_empty() => parse_flat_json(raw)?,
        _ => HashMap::new(),
    };
    LOCALE_RT.with(|rt| {
        let mut r = rt.borrow_mut();
        r.override_code.clear();
        if !parsed.is_empty() {
            r.override_code.push_str(norm);
        }
        r.override_map = parsed;
    });
    Ok(())
}

/// Looks up a localized string with fallback chain:
/// 1. External override map for active locale
/// 2. Built-in map for active locale
/// 3. Built-in `en` map
/// 4. Raw key string
pub fn t(key: &str) -> Cow<'static, str> {
    let external = LOCALE_RT.with(|rt| {
        let r = rt.borrow();
        if !r.override_map.is_empty() && r.override_code == r.active_code {
            if let Some(v) = r.override_map.get(key) {
                return Some((String::new(), Some(v.clone())));
            }
        }
        Some((r.active_code.clone(), None))
    });

    let active_code = match external {
        Some((_, Some(ov))) => return Cow::Owned(ov),
        Some((code, None)) => code,
        None => String::from("en"),
    };

    if active_code != "en" {
        if let Some(map) = builtin_map(&active_code) {
            if let Some(v) = map.get(key) {
                return Cow::Borrowed(v.as_str());
            }
        }
    }

    if let Some(v) = en_map().get(key) {
        return Cow::Borrowed(v.as_str());
    }

    Cow::Owned(key.to_owned())
}

/// Looks up a localized string and substitutes `{name}` placeholders.
pub fn tf(key: &str, vars: &[(&str, &str)]) -> String {
    let mut out = t(key).into_owned();
    for (name, val) in vars {
        let needle = format!("{{{name}}}");
        if out.contains(&needle) {
            out = out.replace(&needle, val);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn extract_placeholders(s: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '{' {
                let mut name = String::new();
                while let Some(&nc) = chars.peek() {
                    chars.next();
                    if nc == '}' {
                        if !name.is_empty() {
                            out.insert(name);
                        }
                        break;
                    }
                    name.push(nc);
                }
            }
        }
        out
    }

    #[test]
    fn builtin_locales_parse_and_match_en_keys_and_placeholders() {
        let en = builtin_map("en").expect("en locale must exist");
        assert!(!en.is_empty(), "en locale must not be empty");

        for meta in BUILTIN_LOCALES {
            if meta.code == "en" {
                continue;
            }
            let map = builtin_map(meta.code)
                .unwrap_or_else(|| panic!("missing builtin map for {}", meta.code));
            for (key, en_val) in en {
                let loc_val = map
                    .get(key)
                    .unwrap_or_else(|| panic!("locale '{}' missing key '{}'", meta.code, key));
                assert!(
                    !loc_val.trim().is_empty(),
                    "locale '{}' has empty value for key '{}'",
                    meta.code,
                    key
                );
                let en_ph = extract_placeholders(en_val);
                let loc_ph = extract_placeholders(loc_val);
                assert_eq!(
                    en_ph, loc_ph,
                    "placeholder mismatch in locale '{}' for key '{}'",
                    meta.code, key
                );
            }
            for key in map.keys() {
                assert!(
                    en.contains_key(key),
                    "locale '{}' has extra unknown key '{}'",
                    meta.code,
                    key
                );
            }
        }
    }

    #[test]
    fn fallback_chain_and_override_work() {
        set_active_locale("fi");
        assert_eq!(t("dock.home").as_ref(), "Koti");

        set_locale_override_json("fi", Some(r#"{"dock.home": "Etusivu"}"#))
            .expect("valid override json");
        assert_eq!(t("dock.home").as_ref(), "Etusivu");
        assert_eq!(t("dock.worlds").as_ref(), "Maailmat");

        // Switching to another locale ignores the `fi` override.
        set_active_locale("en");
        assert_eq!(t("dock.home").as_ref(), "Home");

        // Unknown custom locale falls back to `en`, then raw key.
        set_active_locale("de");
        assert_eq!(t("dock.home").as_ref(), "Home");
        assert_eq!(t("nonexistent.key").as_ref(), "nonexistent.key");

        // Clean up thread-local override.
        set_locale_override_json("en", None).unwrap();
        set_active_locale("en");
    }

    #[test]
    fn tf_substitutes_placeholders() {
        set_active_locale("en");
        assert_eq!(
            tf("settings.lumenic.hud_layout", &[("mode", "VR")]),
            "HUD Layout (VR)"
        );
    }
}
