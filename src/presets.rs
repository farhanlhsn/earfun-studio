//! TW600 EQ presets and import/export format, transcribed from EarFun Audio 20.1.61 APK.

use crate::protocol::FREQUENCIES;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const PRESETS_JSON: &str = include_str!("../assets/eq-presets.json");

static PARSED_CATALOG: OnceLock<PresetCatalog> = OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CatalogSource {
    pub package: String,
    pub version: String,
    pub version_code: u32,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BuiltinPreset {
    pub key: String,
    pub name: String,
    pub group: String,
    pub levels: Vec<i32>,
    pub resource: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PresetCatalog {
    pub model: String,
    pub source: CatalogSource,
    pub presets: Vec<BuiltinPreset>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetOption {
    pub key: String,
    pub label: String,
    pub levels: Option<Vec<i32>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EqDocument {
    pub format: String,
    pub version: u32,
    pub model: String,
    pub name: String,
    pub frequencies: Vec<f64>,
    pub levels: Vec<i32>,
}

pub fn validate_levels(levels: &[i32]) -> Result<Vec<i32>, String> {
    if levels.len() != 10 || levels.iter().any(|&v| !(-10..=10).contains(&v)) {
        return Err(tr!(
            "Bản chỉnh cần 10 mức nguyên từ −10 đến +10 theo bảng gain TW600.",
            "A preset needs 10 whole levels from −10 to +10 (TW600 gain table)."
        )
        .to_string());
    }
    Ok(levels.to_vec())
}

fn is_forbidden_name_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'
                | '\u{2066}'..='\u{2069}'
                | '\u{FEFF}'
        )
}

/// Validate and normalize a user-facing EQ preset name (1..=100 chars, no control/bidi overrides).
pub fn sanitize_preset_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    let count = trimmed.chars().count();
    if count == 0 || count > 100 {
        return Err(tr!(
            "Tên bản chỉnh phải có từ 1 đến 100 ký tự.",
            "Preset name must be 1 to 100 characters."
        )
        .to_string());
    }
    if trimmed.chars().any(is_forbidden_name_char) {
        return Err(tr!(
            "Tên bản chỉnh không được chứa ký tự điều khiển.",
            "Preset name must not contain control characters."
        )
        .to_string());
    }
    Ok(trimmed.to_string())
}

pub fn catalog() -> &'static PresetCatalog {
    PARSED_CATALOG.get_or_init(|| {
        let cat: PresetCatalog = serde_json::from_str(PRESETS_JSON)
            .expect("Embedded eq-presets.json must be valid JSON");
        for p in &cat.presets {
            validate_levels(&p.levels).expect("Builtin preset levels must be valid");
        }
        cat
    })
}

pub fn builtins() -> Vec<BuiltinPreset> {
    catalog().presets.clone()
}

/// Display name for a built-in preset. The catalog names in `eq-presets.json` are data
/// (some are Vietnamese); only the label shown is translated.
pub fn display_name(name: &str) -> String {
    if !crate::i18n::is_en() {
        return name.to_string();
    }
    let translated = match name {
        "Tự nhiên" => "Natural",
        "Mặc định" => "Default",
        "Tăng cường giọng hát" => "Vocal boost",
        "Giảm giọng hát" => "Vocal reduce",
        "Ấm áp" => "Warm",
        "Cân bằng Âm lượng thấp" => "Low-volume balance",
        _ => {
            const PREFIXES: [(&str, &str); 4] = [
                ("Tăng âm trầm ", "Bass boost "),
                ("Giảm âm trầm ", "Bass reduce "),
                ("Tăng âm bổng ", "Treble boost "),
                ("Giảm âm bổng ", "Treble reduce "),
            ];
            for (vi, en) in PREFIXES {
                if let Some(rest) = name.strip_prefix(vi) {
                    return format!("{}{}", en, rest);
                }
            }
            name
        }
    };
    translated.to_string()
}

pub fn options(custom: &BTreeMap<String, Vec<i32>>) -> Vec<PresetOption> {
    let builtin_slice = &catalog().presets;
    let mut out = Vec::with_capacity(1 + builtin_slice.len() + custom.len());
    out.push(PresetOption {
        key: "draft".to_string(),
        label: tr!("Tùy chỉnh (bản nháp)", "Custom (draft)").to_string(),
        levels: None,
    });
    for p in builtin_slice {
        out.push(PresetOption {
            key: p.key.clone(),
            label: format!("{} · {}", p.group, display_name(&p.name)),
            levels: Some(p.levels.clone()),
        });
    }
    for (name, levels) in custom {
        out.push(PresetOption {
            key: format!("custom:{}", name),
            label: tr!("Cá nhân · {}", "Personal · {}", name),
            levels: Some(levels.clone()),
        });
    }
    out
}

pub fn encode(name: &str, levels: &[i32]) -> Result<EqDocument, String> {
    let trimmed = name.trim();
    let final_name = if trimmed.is_empty() {
        tr!("Bản chỉnh nhập", "Imported preset").to_string()
    } else {
        sanitize_preset_name(trimmed)?
    };
    Ok(EqDocument {
        format: "earfun-studio.eq".to_string(),
        version: 1,
        model: "TW600".to_string(),
        name: final_name,
        frequencies: FREQUENCIES.to_vec(),
        levels: validate_levels(levels)?,
    })
}

pub fn decode_value(val: &serde_json::Value) -> Result<(String, Vec<i32>), String> {
    let obj = val.as_object().ok_or_else(|| {
        tr!(
            "Không phải tệp EQ EarFun Studio phiên bản 1.",
            "Not an EarFun Studio EQ file (version 1)."
        )
        .to_string()
    })?;

    let format_ok = obj.get("format").and_then(|v| v.as_str()) == Some("earfun-studio.eq");
    let version_ok = obj
        .get("version")
        .map(|v| !v.is_boolean() && v.as_i64() == Some(1))
        .unwrap_or(false);
    if !format_ok || !version_ok {
        return Err(tr!(
            "Không phải tệp EQ EarFun Studio phiên bản 1.",
            "Not an EarFun Studio EQ file (version 1)."
        )
        .to_string());
    }

    let model_ok = obj.get("model").and_then(|v| v.as_str()) == Some("TW600");
    let freqs_ok = obj
        .get("frequencies")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.len() == FREQUENCIES.len()
                && arr.iter().zip(FREQUENCIES.iter()).all(|(a, &b)| {
                    !a.is_boolean() && a.as_f64().map(|x| (x - b).abs() < 1e-6).unwrap_or(false)
                })
        })
        .unwrap_or(false);

    if !model_ok || !freqs_ok {
        return Err(tr!(
            "Tệp EQ không đúng mẫu TW600 hoặc tần số 10 dải.",
            "EQ file does not match the TW600 model or 10-band frequencies."
        )
        .to_string());
    }

    let raw_name = obj.get("name").and_then(|v| v.as_str()).ok_or_else(|| {
        tr!(
            "Tên bản chỉnh phải có từ 1 đến 100 ký tự.",
            "Preset name must be 1 to 100 characters."
        )
        .to_string()
    })?;
    let name = sanitize_preset_name(raw_name)?;

    let raw_levels = obj
        .get("levels")
        .and_then(|v| v.as_array())
        .ok_or_else(|| {
            tr!(
                "Bản chỉnh cần 10 mức nguyên từ −10 đến +10 theo bảng gain TW600.",
                "A preset needs 10 whole levels from −10 to +10 (TW600 gain table)."
            )
            .to_string()
        })?;

    if raw_levels.len() != 10 {
        return Err(tr!(
            "Bản chỉnh cần 10 mức nguyên từ −10 đến +10 theo bảng gain TW600.",
            "A preset needs 10 whole levels from −10 to +10 (TW600 gain table)."
        )
        .to_string());
    }

    let mut levels = Vec::with_capacity(10);
    for item in raw_levels {
        if item.is_boolean() || !item.is_i64() {
            return Err(tr!(
                "Bản chỉnh cần 10 mức nguyên từ −10 đến +10 theo bảng gain TW600.",
                "A preset needs 10 whole levels from −10 to +10 (TW600 gain table)."
            )
            .to_string());
        }
        let n = item.as_i64().unwrap();
        if !(-10..=10).contains(&n) {
            return Err(tr!(
                "Bản chỉnh cần 10 mức nguyên từ −10 đến +10 theo bảng gain TW600.",
                "A preset needs 10 whole levels from −10 to +10 (TW600 gain table)."
            )
            .to_string());
        }
        levels.push(n as i32);
    }

    Ok((name, levels))
}
