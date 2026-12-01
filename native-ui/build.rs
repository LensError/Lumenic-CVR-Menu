use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=locales");

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let locales_dir = Path::new(&manifest_dir).join("locales");

    let mut entries: Vec<(String, String, String, bool, String)> = Vec::new();
    if let Ok(read_dir) = fs::read_dir(&locales_dir) {
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            println!("cargo:rerun-if-changed={}", path.display());

            let raw = fs::read_to_string(&path).unwrap_or_default();
            let val: serde_json::Value = serde_json::from_str(&raw).unwrap_or(serde_json::Value::Null);
            let meta = val.get("_meta").and_then(|m| m.as_object());

            let code = meta
                .and_then(|m| m.get("code"))
                .and_then(|v| v.as_str())
                .unwrap_or(stem)
                .to_owned();
            let native_name = meta
                .and_then(|m| m.get("native_name"))
                .and_then(|v| v.as_str())
                .unwrap_or(&code)
                .to_owned();
            let english_name = meta
                .and_then(|m| m.get("english_name"))
                .and_then(|v| v.as_str())
                .unwrap_or(&code)
                .to_owned();
            let native_validated = meta
                .and_then(|m| m.get("native_validated"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            let abs_path = path.to_string_lossy().replace('\\', "/");
            entries.push((code, native_name, english_name, native_validated, abs_path));
        }
    }

    // Sort with "en" first, then alphabetically by code.
    entries.sort_by(|a, b| {
        let a_en = a.0 == "en";
        let b_en = b.0 == "en";
        b_en.cmp(&a_en).then_with(|| a.0.cmp(&b.0))
    });

    let mut out = String::new();
    out.push_str("pub const BUILTIN_LOCALES: &[BuiltinLocaleMeta] = &[\n");
    for (code, native_name, english_name, native_validated, _) in &entries {
        out.push_str(&format!(
            "    BuiltinLocaleMeta {{ code: {:?}, native_name: {:?}, english_name: {:?}, native_validated: {} }},\n",
            code, native_name, english_name, native_validated
        ));
    }
    out.push_str("];\n\n");

    out.push_str("fn builtin_raw_json(code: &str) -> Option<&'static str> {\n");
    out.push_str("    match code {\n");
    for (code, _, _, _, abs_path) in &entries {
        out.push_str(&format!(
            "        {:?} => Some(include_str!({:?})),\n",
            code, abs_path
        ));
    }
    out.push_str("        _ => None,\n");
    out.push_str("    }\n");
    out.push_str("}\n");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest = Path::new(&out_dir).join("locales_gen.rs");
    fs::write(dest, out).expect("failed to write locales_gen.rs");
}
