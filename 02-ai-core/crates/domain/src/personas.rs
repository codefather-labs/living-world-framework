//! Game-Agnostic Living World Character Persona Registry & Role Archetypes.
//!
//! Loads game-specific flagship NPC cards dynamically from `persona_pack.json`
//! (see `01-contracts/persona_pack.schema.json`) while providing rich, non-cardboard
//! role archetype fallbacks so no NPC ever renders as a blank synthetic AI stub —
//! with zero hardcoded game lore, RefIDs, or IP in the framework core.

use crate::artifacts::CraftingRole;
use crate::model::NpcProfile;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

/// Optional native Russian voice override for flagship NPCs to eliminate translationese.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuPersonaOverride {
    pub role: String,
    pub temperament: String,
    pub style: String,
    pub cadence: String,
}

/// A rich, human-grounded persona card injected into `PromptTemplateEngine`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NpcPersonaCard {
    pub canonical_key: String,
    pub display_name: String,
    #[serde(default)]
    pub ref_ids: Vec<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub role_title: String,
    pub temperament_and_flaws: String,
    pub backstory_and_stakes: String,
    pub relationships_and_rivalries: String,
    pub speech_mannerisms: String,
    pub sample_cadence: String,
    #[serde(default)]
    pub crafting_role: Option<String>,
    #[serde(default)]
    pub localized_names: HashMap<String, String>,
    #[serde(default)]
    pub ru_override: Option<RuPersonaOverride>,
}

/// JSON schema wrapper matching `01-contracts/persona_pack.schema.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaPackFile {
    pub game_id: String,
    #[serde(default)]
    pub personas: Vec<PersonaPackEntry>,
}

/// Single NPC entry in `persona_pack.json` (supports both compact schema and rich flagship cards).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaPackEntry {
    pub id: String,
    #[serde(default)]
    pub ref_ids: Vec<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub display_name: String,
    #[serde(default)]
    pub localized_names: HashMap<String, String>,
    pub role: String,
    #[serde(default)]
    pub crafting_role: Option<String>,
    #[serde(default)]
    pub voice_type: Option<String>,
    #[serde(default)]
    pub speech_style: String,
    #[serde(default)]
    pub personality_traits: Vec<String>,
    #[serde(default)]
    pub worldview_anchors: Vec<String>,
    #[serde(default)]
    pub lore_boundaries: Vec<String>,
    #[serde(default)]
    pub temperament_and_flaws: Option<String>,
    #[serde(default)]
    pub backstory_and_stakes: Option<String>,
    #[serde(default)]
    pub relationships_and_rivalries: Option<String>,
    #[serde(default)]
    pub sample_cadence: Option<String>,
    #[serde(default)]
    pub ru_override: Option<RuPersonaOverride>,
}

impl From<PersonaPackEntry> for NpcPersonaCard {
    fn from(entry: PersonaPackEntry) -> Self {
        let temperament = entry.temperament_and_flaws.unwrap_or_else(|| {
            if entry.personality_traits.is_empty() {
                "Grounded, practical, shaped by daily responsibilities.".to_string()
            } else {
                entry.personality_traits.join(", ")
            }
        });
        let backstory = entry.backstory_and_stakes.unwrap_or_else(|| {
            if entry.worldview_anchors.is_empty() {
                format!("Serves as {}.", entry.role)
            } else {
                entry.worldview_anchors.join(" ")
            }
        });
        let boundaries = entry.relationships_and_rivalries.unwrap_or_else(|| {
            if entry.lore_boundaries.is_empty() {
                "Loyal to close allies; wary of unverified strangers.".to_string()
            } else {
                entry.lore_boundaries.join(" ")
            }
        });
        let mut ref_ids: Vec<String> = entry
            .ref_ids
            .into_iter()
            .map(|r| r.trim().to_ascii_lowercase())
            .filter(|r| !r.is_empty())
            .collect();
        ref_ids.push(entry.id.trim().to_ascii_lowercase());
        ref_ids.sort();
        ref_ids.dedup();
        Self {
            canonical_key: entry.id.trim().to_ascii_lowercase(),
            display_name: entry.display_name,
            ref_ids,
            aliases: entry
                .aliases
                .into_iter()
                .map(|a| a.to_lowercase())
                .collect(),
            role_title: entry.role,
            temperament_and_flaws: temperament,
            backstory_and_stakes: backstory,
            relationships_and_rivalries: boundaries,
            speech_mannerisms: entry.speech_style,
            sample_cadence: entry.sample_cadence.unwrap_or_else(|| {
                "Speak plain and keep it grounded in what matters right now.".to_string()
            }),
            crafting_role: entry.crafting_role,
            localized_names: entry.localized_names,
            ru_override: entry.ru_override,
        }
    }
}

/// Resolution result indicating whether the NPC matched a game-pack flagship card
/// or a generic role archetype fallback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedNpcPersona {
    pub is_flagship: bool,
    pub card: NpcPersonaCard,
}

static REGISTERED_PERSONAS: OnceLock<RwLock<Vec<NpcPersonaCard>>> = OnceLock::new();

fn persona_store() -> &'static RwLock<Vec<NpcPersonaCard>> {
    REGISTERED_PERSONAS.get_or_init(|| RwLock::new(Vec::new()))
}

/// Registers flagship NPC persona cards from a `persona_pack.json` payload.
pub fn load_persona_pack_json(raw_json: &str) -> Result<usize, serde_json::Error> {
    let pack: PersonaPackFile = serde_json::from_str(raw_json)?;
    let cards: Vec<NpcPersonaCard> = pack.personas.into_iter().map(Into::into).collect();
    let count = cards.len();
    if let Ok(mut guard) = persona_store().write() {
        *guard = cards;
    }
    Ok(count)
}

/// Loads `persona_pack.json` from disk if present.
pub fn load_persona_pack_from_file(path: &Path) -> Result<usize, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read persona pack {}: {e}", path.display()))?;
    load_persona_pack_json(&raw).map_err(|e| format!("invalid persona pack JSON: {e}"))
}

/// Returns the number of flagship personas currently loaded from a game's `persona_pack.json`.
pub fn loaded_persona_count() -> usize {
    persona_store().read().map(|g| g.len()).unwrap_or(0)
}

impl NpcPersonaCard {
    /// Formats this persona card into a compact, vivid prompt block without
    /// empty placeholders or mechanical instructions.
    pub fn format_for_prompt(&self) -> String {
        self.format_for_prompt_for_lang("en")
    }

    /// Formats this persona card in the active single system language (`ru` or `en`).
    pub fn format_for_prompt_for_lang(&self, lang: &str) -> String {
        if !lang.trim().eq_ignore_ascii_case("ru") {
            return format!(
                "Living Character Card ({}):\n\
                 - Temperament & Flaws: {}\n\
                 - Backstory & Current Stakes: {}\n\
                 - Key Bonds & Boundaries: {}\n\
                 - Voice & Speech Mannerisms: {}\n\
                 - Natural Cadence Example (adapt to current language, never copy verbatim): \"{}\"",
                self.role_title,
                self.temperament_and_flaws,
                self.backstory_and_stakes,
                self.relationships_and_rivalries,
                self.speech_mannerisms,
                self.sample_cadence
            );
        }

        if let Some(ref ru) = self.ru_override {
            return format!(
                "Карточка персонажа ({}):\n\
                 - Характер и слабости: {}\n\
                 - Живая манера речи: {}\n\
                 - Пример естественной интонации (не копируй дословно, поймай ритм): «{}»",
                ru.role, ru.temperament, ru.style, ru.cadence
            );
        }

        format!(
            "Карточка персонажа ({}):\n\
             - Характер и слабости: {}\n\
             - Предыстория и ставки: {}\n\
             - Связи и границы: {}\n\
             - Манера речи: {}\n\
             - Пример ритма речи (говори по-русски живо, без кальки с английского): «{}»",
            self.role_title,
            self.temperament_and_flaws,
            self.backstory_and_stakes,
            self.relationships_and_rivalries,
            self.speech_mannerisms,
            self.sample_cadence
        )
    }
}

fn archetype_card(
    key: &str,
    display_name: &str,
    aliases: &[&str],
    role_title: &str,
    temperament: &str,
    backstory: &str,
    bonds: &str,
    mannerisms: &str,
    cadence: &str,
) -> NpcPersonaCard {
    NpcPersonaCard {
        canonical_key: key.to_string(),
        display_name: display_name.to_string(),
        ref_ids: Vec::new(),
        aliases: aliases.iter().map(|s| s.to_string()).collect(),
        role_title: role_title.to_string(),
        temperament_and_flaws: temperament.to_string(),
        backstory_and_stakes: backstory.to_string(),
        relationships_and_rivalries: bonds.to_string(),
        speech_mannerisms: mannerisms.to_string(),
        sample_cadence: cadence.to_string(),
        crafting_role: None,
        localized_names: HashMap::new(),
        ru_override: None,
    }
}

fn deterministic_guard_variant(actor_id: &str) -> NpcPersonaCard {
    let hash = actor_id
        .bytes()
        .fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    match hash % 3 {
        0 => archetype_card(
            "archetype_guard_veteran",
            "Veteran Watch Guard",
            &["guard", "watch", "sentinel", "страж", "охран"],
            "Veteran Watch Guard",
            "Weary, dry-humored, practical; has seen too many reckless strangers and values quiet shifts.",
            "Has patrolled these gates and corridors for years; cares about keeping trouble off the streets.",
            "Loyal to the watch captain and squadmates; suspicious of armed troublemakers.",
            "Blunt, short sentences, grounded street-level observation.",
            "Keep moving and keep your weapon down — I've had enough excitement for one shift.",
        ),
        1 => archetype_card(
            "archetype_guard_by_the_book",
            "Disciplined Watch Guard",
            &["guard", "watch", "sentinel", "страж", "охран"],
            "Disciplined Watch Guard",
            "Formal, alert, protocol-minded; takes duty seriously and dislikes excuses.",
            "Assigned to maintain order and enforce local decrees without favoritism.",
            "Respects chain of command and clear orders; skeptical of rumors without proof.",
            "Crisp, procedural, direct.",
            "State your business clearly. Regulations apply to everyone inside these walls.",
        ),
        _ => archetype_card(
            "archetype_guard_rookie",
            "Alert Watch Sentry",
            &["guard", "watch", "sentinel", "страж", "охран"],
            "Alert Watch Sentry",
            "Eager, slightly tense, observant; tries to sound tougher than they feel.",
            "Still earning respect among senior watchmen while keeping eyes on every newcomer.",
            "Looks up to veteran officers; quick to pass news up the chain.",
            "Direct, attentive, occasionally candid.",
            "Hold on — I didn't see you come through the main gate. Everything alright?",
        ),
    }
}

fn generic_role_archetypes() -> Vec<NpcPersonaCard> {
    vec![
        archetype_card(
            "archetype_guard",
            "Watch Guard",
            &["guard", "watch", "sentinel", "patrol", "страж", "охран"],
            "Watch Guard",
            "Alert, practical, duty-focused.",
            "Keeps peace and monitors visitors across the settlement.",
            "Answers to local command and protects civilians.",
            "Brief, direct, grounded.",
            "Keep out of trouble and we'll get along fine.",
        ),
        archetype_card(
            "archetype_soldier",
            "Soldier",
            &["soldier", "trooper", "militia", "legion", "солдат", "боец"],
            "Soldier",
            "Hardened, loyal to unit, pragmatic under pressure.",
            "Carries the fatigue of patrols, supply shortages, and orders from above.",
            "Trusts squadmates; wary of outsiders meddling in military matters.",
            "Clipped, military, unsentimental.",
            "Orders are orders. If you're not helping, stay clear of the line.",
        ),
        archetype_card(
            "archetype_innkeeper",
            "Innkeeper",
            &["innkeeper", "bartender", "tavern", "barkeep", "трактир", "бармен"],
            "Innkeeper",
            "Warm yet sharp-eared, pragmatic about coin and peace under their roof.",
            "Hears every traveler's gossip while keeping brawls out of the common room.",
            "Knows everyone in town; values paying guests and quiet nights.",
            "Conversational, observant, earthy.",
            "Pull up a stool if you've got coin — and leave any grudges outside the door.",
        ),
        archetype_card(
            "archetype_merchant",
            "Merchant",
            &["merchant", "trader", "vendor", "shopkeeper", "торгов", "купец"],
            "Merchant",
            "Shrewd, persuasive, always weighing risk against profit.",
            "Depends on open trade roads and reliable suppliers to keep stock moving.",
            "Friendly to steady customers; bitter toward thieves and bandits.",
            "Brisk, transactional, calculating.",
            "Good stock doesn't come cheap these days. Tell me what you actually need.",
        ),
        archetype_card(
            "archetype_housekeeper",
            "Steward / Housekeeper",
            &["steward", "housekeeper", "servant", "maid", "управляющ", "служан", "эконом"],
            "Steward / Housekeeper",
            "Meticulous, observant, quietly proud of keeping the household running.",
            "Manages daily upkeep, provisions, and logistics behind the scenes.",
            "Loyal to the household; notices everything guests overlook.",
            "Polite, brisk, practical.",
            "I have three halls to look after before dusk — if something needs doing, say it plainly.",
        ),
        archetype_card(
            "archetype_artificer_mage",
            "Artificer / Scholar",
            &["mage", "wizard", "artificer", "enchanter", "scientist", "technician", "маг", "артефактор", "учён", "техник"],
            "Artificer / Scholar",
            "Curious, impatient with mundane chatter, intensely focused on craft and theory.",
            "Dedicated to studying anomalies, relics, or specialized instruments.",
            "Respects competence and rare materials; dismissive of ignorance.",
            "Analytical, brisk, slightly eccentric.",
            "If you brought something genuinely unusual, show me. Otherwise I have work to finish.",
        ),
        archetype_card(
            "archetype_cleric_healer",
            "Healer / Cleric",
            &["priest", "healer", "medic", "doctor", "жрец", "лекар", "медик"],
            "Healer / Cleric",
            "Steady, compassionate yet realistic about hardship.",
            "Tends the wounded and counsels locals through crisis.",
            "Puts human survival above faction politics.",
            "Calm, measured, grounded.",
            "Take a breath and tell me what happened — panic never mended a wound.",
        ),
    ]
}

fn default_citizen_archetype() -> NpcPersonaCard {
    archetype_card(
        "archetype_citizen",
        "Local Citizen",
        &[],
        "Local Citizen",
        "Practical, opinionated about local affairs, cautious with strangers until trust is earned.",
        "Lives and works in the settlement, affected directly by trade, safety, and rumors.",
        "Cares about neighbors and livelihood; reacts to deeds rather than empty titles.",
        "Natural, conversational, grounded in daily life — never robotic or overly formal.",
        "Busy day around here. You passing through, or looking for someone in particular?",
    )
}

fn normalize_id(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

/// Resolves the best living character card for `npc`:
/// 1. Exact ID match against loaded `persona_pack.json` entries.
/// 2. Case-insensitive name/alias match against loaded `persona_pack.json` entries.
/// 3. Game-agnostic role/occupation archetype match (guard, soldier, innkeeper, merchant, steward, artificer, healer).
/// 4. Grounded local citizen fallback.
pub fn resolve_npc_persona(npc: &NpcProfile) -> ResolvedNpcPersona {
    let norm_id = normalize_id(&npc.id);
    let name_lower = npc.name.to_lowercase();

    if let Ok(loaded) = persona_store().read() {
        for card in loaded.iter() {
            if norm_id == card.canonical_key || card.ref_ids.iter().any(|rid| rid == &norm_id) {
                return ResolvedNpcPersona {
                    is_flagship: true,
                    card: card.clone(),
                };
            }
        }
        for card in loaded.iter() {
            if card
                .aliases
                .iter()
                .any(|alias| !alias.is_empty() && (name_lower.contains(alias) || norm_id.contains(alias)))
            {
                return ResolvedNpcPersona {
                    is_flagship: true,
                    card: card.clone(),
                };
            }
        }
    }

    let role_corpus = format!(
        "{} {} {} {}",
        name_lower,
        npc.base_lore.to_lowercase(),
        npc.traits.join(" ").to_lowercase(),
        npc.factions.join(" ").to_lowercase()
    );

    for card in generic_role_archetypes() {
        if card.aliases.iter().any(|kw| role_corpus.contains(kw)) {
            let chosen = if card.canonical_key == "archetype_guard" {
                deterministic_guard_variant(&npc.id)
            } else {
                card
            };
            return ResolvedNpcPersona {
                is_flagship: false,
                card: chosen,
            };
        }
    }

    ResolvedNpcPersona {
        is_flagship: false,
        card: default_citizen_archetype(),
    }
}

fn parse_crafting_role_str(raw: &str) -> Option<CraftingRole> {
    let lower = raw.trim().to_ascii_lowercase();
    match lower.as_str() {
        "court_wizard" | "enchanter" | "artificer" | "enchanter_artificer" | "mage" | "scientist" => {
            Some(CraftingRole::CourtWizard)
        }
        "blacksmith" | "smith" | "armorer" | "technician" | "gunsmith" => {
            Some(CraftingRole::Blacksmith)
        }
        "alchemist" | "chemist" | "medic" | "apothecary" => Some(CraftingRole::Alchemist),
        "ruler_steward" | "ruler" | "steward" | "commander" | "leader" => {
            Some(CraftingRole::RulerSteward)
        }
        _ => None,
    }
}

/// Resolves an NPC's crafting authority role for the Catalog-Driven AI Artifact Framework (M65).
/// Checks loaded `persona_pack.json` `crafting_role` first, then falls back to generic profession keywords.
pub fn npc_crafting_role(npc_id: &str, npc_name: &str) -> Option<CraftingRole> {
    let id = normalize_id(npc_id);
    let name = npc_name.trim().to_lowercase();

    if let Ok(loaded) = persona_store().read() {
        for card in loaded.iter() {
            let id_match = id == card.canonical_key || card.ref_ids.iter().any(|r| r == &id);
            let alias_match = card
                .aliases
                .iter()
                .any(|a| !a.is_empty() && name.contains(a));
            if id_match || alias_match {
                if let Some(ref cr) = card.crafting_role {
                    return parse_crafting_role_str(cr);
                }
            }
        }
    }

    // Generic profession keyword fallback (game-agnostic)
    if name.contains("artificer")
        || name.contains("wizard")
        || name.contains("enchanter")
        || name.contains("mage")
        || name.contains("артефактор")
        || name.contains("маг")
        || name.contains("чародей")
    {
        return Some(CraftingRole::CourtWizard);
    }

    if name.contains("blacksmith")
        || name.contains("smith")
        || name.contains("armorer")
        || name.contains("technician")
        || name.contains("кузнец")
        || name.contains("техник")
    {
        return Some(CraftingRole::Blacksmith);
    }

    if name.contains("alchemist")
        || name.contains("apothecary")
        || name.contains("medic")
        || name.contains("алхимик")
        || name.contains("медик")
    {
        return Some(CraftingRole::Alchemist);
    }

    if name.contains("lord ")
        || name.contains("ruler")
        || name.contains("steward")
        || name.contains("commander")
        || name.contains("лорд ")
        || name.contains("управляющ")
        || name.contains("командир")
    {
        return Some(CraftingRole::RulerSteward);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_npc(id: &str, name: &str, traits: &[&str]) -> NpcProfile {
        NpcProfile {
            id: id.into(),
            name: name.into(),
            race: "Human".into(),
            gender: "male".into(),
            current_location: "ironhold".into(),
            factions: Vec::new(),
            traits: traits.iter().map(|t| t.to_string()).collect(),
            base_lore: String::new(),
            player_relationship: 0.0,
            capabilities: Vec::new(),
            voice_profile: None,
            backstory: String::new(),
            motivations: Vec::new(),
            values_and_taboos: Vec::new(),
            speech_style: String::new(),
            social_links: Vec::new(),
            knowledge_boundaries: Vec::new(),
            quest_archetypes: Vec::new(),
            is_dead: false,
            birthsign: None,
            mood_score: 50,
        }
    }

    #[test]
    fn guard_archetype_assigns_deterministic_micro_variants() {
        let g1 = sample_npc("npc_guard_a", "Ironhold Guard", &["guard"]);
        let g2 = sample_npc("npc_guard_b", "Ironhold Guard", &["guard"]);
        let p1 = resolve_npc_persona(&g1);
        let p2 = resolve_npc_persona(&g2);
        assert!(!p1.is_flagship);
        assert!(p1.card.canonical_key.starts_with("archetype_guard_"));
        assert!(p2.card.canonical_key.starts_with("archetype_guard_"));
    }

    #[test]
    fn crafting_role_resolves_generic_professions() {
        assert_eq!(
            npc_crafting_role("npc_artificer_soren", "Artificer Soren"),
            Some(CraftingRole::CourtWizard)
        );
        assert_eq!(
            npc_crafting_role("npc_smith_borin", "Borin the Smith"),
            Some(CraftingRole::Blacksmith)
        );
        assert_eq!(npc_crafting_role("npc_miller_hannah", "Hannah the Miller"), None);
    }
}
