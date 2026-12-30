//! Game-Agnostic Voice Reference Manifest (`data/voice_references/manifest.json`).
//!
//! Maps lowercase voice profile keys (e.g. `"male_commanding"`, `"female_commander"`)
//! to local reference audio clips (`.wav` / `.mp3` / `.ogg`) for zero-shot TTS cloning
//! backends such as OmniVoice and XTTS-v2.

use domain::{DomainError, DomainResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Entry for a single voice archetype reference audio clip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceReferenceEntry {
    pub voice_type: String,
    pub lang: String,
    pub path: String,
    pub source_file: String,
    pub audio_bytes: usize,
    pub format: String,
}

/// Bilingual manifest (`data/voice_references/manifest.json`) mapping lowercase `voice_type`
/// keys to local EN and RU reference clips.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VoiceReferenceManifest {
    pub en: BTreeMap<String, VoiceReferenceEntry>,
    pub ru: BTreeMap<String, VoiceReferenceEntry>,
}

impl VoiceReferenceManifest {
    pub fn load(path: &Path) -> DomainResult<Self> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| DomainError::TtsError(format!("read manifest {}: {e}", path.display())))?;
        serde_json::from_str(&raw)
            .map_err(|e| DomainError::TtsError(format!("parse manifest {}: {e}", path.display())))
    }

    pub fn save(&self, path: &Path) -> DomainResult<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                DomainError::TtsError(format!("create manifest dir {}: {e}", parent.display()))
            })?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| DomainError::TtsError(format!("serialize manifest: {e}")))?;
        std::fs::write(path, json)
            .map_err(|e| DomainError::TtsError(format!("write manifest {}: {e}", path.display())))
    }

    pub fn total_voices(&self) -> usize {
        self.en.len() + self.ru.len()
    }

    /// Resolves the best reference clip for `(voice_type, lang)`:
    /// 1. Exact `(voice_type, lang)` match.
    /// 2. Cross-lingual fallback (zero-shot TTS preserves timbre across languages).
    /// 3. Gender-based archetype fallback or first available entry.
    pub fn resolve<'a>(
        &'a self,
        voice_type: &str,
        lang: &str,
        is_female: bool,
    ) -> Option<&'a VoiceReferenceEntry> {
        let key = voice_type.trim().to_ascii_lowercase();
        let want_ru = lang.trim().to_ascii_lowercase().starts_with("ru");
        let (primary, secondary) = if want_ru {
            (&self.ru, &self.en)
        } else {
            (&self.en, &self.ru)
        };

        if !key.is_empty() {
            if let Some(e) = primary.get(&key) {
                return Some(e);
            }
            if let Some(e) = secondary.get(&key) {
                return Some(e);
            }
        }

        let fallbacks: &[&str] = if is_female {
            &["female_default", "female_commander", "female_citizen"]
        } else {
            &["male_default", "male_commanding", "male_guard", "male_citizen"]
        };
        for fb in fallbacks {
            if let Some(e) = primary.get(*fb) {
                return Some(e);
            }
            if let Some(e) = secondary.get(*fb) {
                return Some(e);
            }
        }
        primary.values().next().or_else(|| secondary.values().next())
    }
}

/// Finds `ffmpeg` binary (either bundled under `tools/ffmpeg/ffmpeg.exe` or on system `PATH`).
pub fn find_ffmpeg_binary(project_root: Option<&Path>) -> Option<PathBuf> {
    if let Some(root) = project_root {
        let bundled = root.join("tools").join("ffmpeg").join("ffmpeg.exe");
        if bundled.exists() {
            return Some(bundled);
        }
    }
    if Command::new("ffmpeg")
        .arg("-version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return Some(PathBuf::from("ffmpeg"));
    }
    None
}
