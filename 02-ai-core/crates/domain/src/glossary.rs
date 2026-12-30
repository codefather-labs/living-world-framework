//! Data-driven World Localization Glossary and Small-Model Phonetic Typo Normalizer.
//!
//! Keeps the domain core 100% game-agnostic (P-1): location names, world/currency
//! names, and phonetic normalization pairs are loaded from the active game's
//! `glossary.json` (e.g. `worlds/<game>/glossary.json`) with zero hardcoded game lore.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

/// Result of applying deterministic glossary normalization to a localized string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlossaryNormalizationResult {
    pub text: String,
    pub replacements: usize,
}

/// Single localized location entry in `glossary.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlossaryLocationEntry {
    pub id: String,
    pub en: String,
    #[serde(default)]
    pub ru: Option<String>,
    #[serde(default)]
    pub localized: HashMap<String, String>,
}

/// Data-driven world glossary loaded from `glossary.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorldGlossary {
    #[serde(default)]
    pub game_id: String,
    #[serde(default)]
    pub world_name: HashMap<String, String>,
    #[serde(default)]
    pub currency_name: HashMap<String, String>,
    #[serde(default)]
    pub locations: Vec<GlossaryLocationEntry>,
    #[serde(default)]
    pub normalization_rules: HashMap<String, Vec<(String, String)>>,
}

static ACTIVE_GLOSSARY: OnceLock<RwLock<WorldGlossary>> = OnceLock::new();

fn glossary_store() -> &'static RwLock<WorldGlossary> {
    ACTIVE_GLOSSARY.get_or_init(|| RwLock::new(WorldGlossary::default()))
}

/// Loads a game's `glossary.json` payload into the active runtime glossary.
pub fn load_glossary_json(raw_json: &str) -> Result<usize, serde_json::Error> {
    let glossary: WorldGlossary = serde_json::from_str(raw_json)?;
    let count = glossary.locations.len();
    if let Ok(mut guard) = glossary_store().write() {
        *guard = glossary;
    }
    Ok(count)
}

/// Loads `glossary.json` from disk if present.
pub fn load_glossary_from_file(path: &Path) -> Result<usize, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read glossary {}: {e}", path.display()))?;
    load_glossary_json(&raw).map_err(|e| format!("invalid glossary JSON: {e}"))
}

/// Returns the active world's display name for `lang_code`, falling back to `default_name`.
pub fn active_world_name(lang_code: &str, default_name: &str) -> String {
    let code = lang_code.trim().to_ascii_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or("en");
    if let Ok(guard) = glossary_store().read() {
        if let Some(name) = guard.world_name.get(short).or_else(|| guard.world_name.get("en")) {
            if !name.trim().is_empty() {
                return name.clone();
            }
        }
    }
    default_name.to_string()
}

/// Returns the active world's currency name for `lang_code`, falling back to `"gold"` / `"монет"`.
pub fn active_currency_name(lang_code: &str) -> String {
    let code = lang_code.trim().to_ascii_lowercase();
    let short = code.split(['-', '_']).next().unwrap_or("en");
    if let Ok(guard) = glossary_store().read() {
        if let Some(cur) = guard
            .currency_name
            .get(short)
            .or_else(|| guard.currency_name.get("en"))
        {
            if !cur.trim().is_empty() {
                return cur.clone();
            }
        }
    }
    if short == "ru" {
        "монет".to_string()
    } else {
        "gold".to_string()
    }
}

/// Returns the canonical localized display name for a location ID or English name
/// using the active game's loaded `WorldGlossary`.
pub fn canonical_location_name(location_id_or_name: &str, lang_code: &str) -> String {
    let trimmed = location_id_or_name.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let normalized_id = trimmed.to_ascii_lowercase().replace([' ', '-'], "_");
    let short = lang_code
        .trim()
        .to_ascii_lowercase()
        .split(['-', '_'])
        .next()
        .unwrap_or("en")
        .to_string();

    if let Ok(guard) = glossary_store().read() {
        for entry in &guard.locations {
            let ru_match = entry
                .ru
                .as_deref()
                .map(|r| trimmed.eq_ignore_ascii_case(r))
                .unwrap_or(false);
            if normalized_id == entry.id || trimmed.eq_ignore_ascii_case(&entry.en) || ru_match {
                if short == "ru" {
                    if let Some(ref ru) = entry.ru {
                        return ru.clone();
                    }
                }
                if let Some(loc) = entry.localized.get(&short) {
                    return loc.clone();
                }
                return entry.en.clone();
            }
        }
    }

    normalize_localized_text(trimmed, lang_code).text
}

/// Returns a concise, high-signal glossary snippet built from the active `WorldGlossary`
/// to inject into localized LLM prompts. Returns an empty string for English or empty glossaries.
pub fn prompt_glossary_snippet(lang_code: &str) -> String {
    let short = lang_code
        .trim()
        .to_ascii_lowercase()
        .split(['-', '_'])
        .next()
        .unwrap_or("en")
        .to_string();
    if short == "en" {
        return String::new();
    }
    let Ok(guard) = glossary_store().read() else {
        return String::new();
    };
    let mut pairs: Vec<String> = Vec::new();
    for entry in &guard.locations {
        let target = if short == "ru" {
            entry.ru.as_deref().or_else(|| entry.localized.get("ru").map(String::as_str))
        } else {
            entry.localized.get(&short).map(String::as_str)
        };
        if let Some(loc) = target {
            if !loc.is_empty() && loc != entry.en {
                pairs.push(format!("{}={}", entry.en, loc));
            }
        }
    }
    if pairs.is_empty() {
        return String::new();
    }
    format!(
        "Canonical world glossary (use EXACT localized spellings, never invent phonetic transliterations): {}.",
        pairs.join(", ")
    )
}

/// Deterministically normalizes known small-model phonetic typos and raw English proper nouns
/// in localized output text using the active `WorldGlossary`.
pub fn normalize_localized_text(text: &str, lang_code: &str) -> GlossaryNormalizationResult {
    let short = lang_code
        .trim()
        .to_ascii_lowercase()
        .split(['-', '_'])
        .next()
        .unwrap_or("en")
        .to_string();
    if text.is_empty() {
        return GlossaryNormalizationResult {
            text: String::new(),
            replacements: 0,
        };
    }
    let Ok(guard) = glossary_store().read() else {
        return GlossaryNormalizationResult {
            text: text.to_string(),
            replacements: 0,
        };
    };
    let Some(rules) = guard.normalization_rules.get(&short) else {
        return GlossaryNormalizationResult {
            text: text.to_string(),
            replacements: 0,
        };
    };
    let mut out = text.to_string();
    let mut replacements = 0usize;
    for (bad, good) in rules {
        if !bad.is_empty() && out.contains(bad.as_str()) {
            let count = out.matches(bad.as_str()).count();
            out = out.replace(bad.as_str(), good.as_str());
            replacements += count;
        }
    }
    GlossaryNormalizationResult {
        text: out,
        replacements,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_driven_glossary_loads_and_normalizes_locations() {
        let json = r#"{
            "game_id": "example_world",
            "world_name": {"en": "Aethelgard", "ru": "Этельгард"},
            "currency_name": {"en": "crowns", "ru": "крон"},
            "locations": [
                {"id": "ironhold", "en": "Ironhold", "ru": "Айронхолд"}
            ],
            "normalization_rules": {
                "ru": [["Ironhold", "Айронхолд"]]
            }
        }"#;
        assert_eq!(load_glossary_json(json).unwrap(), 1);
        assert_eq!(canonical_location_name("ironhold", "ru"), "Айронхолд");
        assert_eq!(canonical_location_name("ironhold", "en"), "Ironhold");
        let norm = normalize_localized_text("Новости из Ironhold", "ru");
        assert_eq!(norm.text, "Новости из Айронхолд");
        assert_eq!(norm.replacements, 1);
        assert!(prompt_glossary_snippet("ru").contains("Ironhold=Айронхолд"));
        assert!(prompt_glossary_snippet("en").is_empty());
    }
}
