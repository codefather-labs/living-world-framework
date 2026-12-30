//! Pluggable game-specific consequence catalogs (`skyrim`, `stalker2`).
//!
//! All game flavor lives strictly in data catalogs; the core `ConsequenceDirector` engine
//! contains zero game-specific strings or assumptions.

use serde::{Deserialize, Serialize};

/// Reusable consequence template inside a game's `ConsequenceCatalog`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConsequenceTemplate {
    pub id: String,
    #[serde(default)]
    pub trigger_event_kinds: Vec<String>,
    #[serde(default)]
    pub trigger_categories: Vec<String>,
    pub aftermath_summary_template: String,
    pub local_memory_template: String,
    pub contract_sender_template: String,
    pub contract_title_template: String,
    pub contract_body_template: String,
    pub reward_currency: i32,
    pub item_base_archetype_id: String,
    pub item_custom_name_template: String,
    pub item_lore_template: String,
    pub item_power_multiplier: f32,
    pub item_value_bonus: i32,
    pub agent_reaction_template: String,
}

/// Game-specific collection of consequence templates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConsequenceCatalog {
    pub game_id: String,
    pub templates: Vec<ConsequenceTemplate>,
}

/// Returns the default `ConsequenceCatalog` for `game_id`.
/// Respects `LIVING_WORLD_LANGUAGE` (or legacy `SKYRIM_AI_LANGUAGE`) so localized sessions
/// receive matching language templates.
pub fn catalog_for_game(game_id: &str) -> ConsequenceCatalog {
    if game_id.eq_ignore_ascii_case("stalker2") {
        stalker2_director_catalog()
    } else if std::env::var("LIVING_WORLD_LANGUAGE")
        .or_else(|_| std::env::var("SKYRIM_AI_LANGUAGE"))
        .ok()
        .map(|v| v.trim().to_ascii_lowercase().starts_with("ru"))
        .unwrap_or(false)
    {
        generic_director_catalog_ru(game_id)
    } else {
        generic_director_catalog(game_id)
    }
}

/// Russian-localized game-agnostic consequence catalog.
pub fn generic_director_catalog_ru(game_id: &str) -> ConsequenceCatalog {
    ConsequenceCatalog {
        game_id: game_id.to_string(),
        templates: vec![
            ConsequenceTemplate {
                id: "legendary_blade_forged".into(),
                trigger_event_kinds: vec![
                    "legendary_forging".into(),
                    "masterwork_forged".into(),
                    "guild_trade".into(),
                    "market_boom".into(),
                ],
                trigger_categories: vec!["craft".into(), "economy".into()],
                aftermath_summary_template: "{actor} изготовил редкую вещь «{item}» в {location}; слух о ней уже привлёк тайных коллекционеров.".into(),
                local_memory_template: "{actor} гордится созданным предметом «{item}» в {location} и пристально его стережёт.".into(),
                contract_sender_template: "Тайный коллекционер".into(),
                contract_title_template: "Контракт: добыть «{item}»".into(),
                contract_body_template: "{player}! Дошли вести, что {actor} в {location} создал редкий предмет «{item}». Добудьте его любым способом — награда {reward} монет.".into(),
                reward_currency: 650,
                item_base_archetype_id: "artifact_masterwork_weapon".into(),
                item_custom_name_template: "Мастерский клинок ({actor})".into(),
                item_lore_template: "Редкая работа, созданная в {location} руками {actor}.".into(),
                item_power_multiplier: 1.65,
                item_value_bonus: 450,
                agent_reaction_template: "Обсудить редкий предмет «{item}», созданный в {location}, и остерегаться воров.".into(),
            },
            ConsequenceTemplate {
                id: "stolen_heirloom_bounty".into(),
                trigger_event_kinds: vec![
                    "treasury_heist".into(),
                    "theft_scandal".into(),
                    "mysterious_murder".into(),
                    "tavern_brawl".into(),
                    "honor_duel".into(),
                ],
                trigger_categories: vec!["crime".into(), "social".into()],
                aftermath_summary_template: "После беспорядков в {location} пропала реликвия «{item}», принадлежащая {actor}; объявлена награда за возврат.".into(),
                local_memory_template: "{actor} в ярости из-за событий в {location} и требует вернуть «{item}».".into(),
                contract_sender_template: "{actor} ({location})".into(),
                contract_title_template: "Срочно: вернуть «{item}»".into(),
                contract_body_template: "{player}! В {location} требуются умелые руки. Семейная реликвия «{item}» под угрозой после недавних беспорядков. За возврат — {reward} монет.".into(),
                reward_currency: 400,
                item_base_archetype_id: "artifact_heirloom_token".into(),
                item_custom_name_template: "Серебряный кортик ({actor})".into(),
                item_lore_template: "Изящная семейная реликвия, связанная с {actor} из {location}.".into(),
                item_power_multiplier: 1.45,
                item_value_bonus: 280,
                agent_reaction_template: "С тревогой и подозрением обсудить пропажу «{item}» в {location}.".into(),
            },
            ConsequenceTemplate {
                id: "ancient_relic_unearthed".into(),
                trigger_event_kinds: vec![
                    "arcane_breakthrough".into(),
                    "dark_resurrection".into(),
                    "caravan_ambush".into(),
                    "local_uprising".into(),
                ],
                trigger_categories: vec!["arcane".into(), "threat".into(), "politics".into()],
                aftermath_summary_template: "Близ {location} обнаружена древняя реликвия «{item}», привлёкшая внимание {actor} и охотников за редкостями.".into(),
                local_memory_template: "{actor} стал свидетелем находки «{item}» близ {location}.".into(),
                contract_sender_template: "Исследователь древностей".into(),
                contract_title_template: "Объявление экспедиции: {item}".into(),
                contract_body_template: "{player}! Из {location} сообщают, что {actor} обнаружил «{item}». Осмотрите находку раньше соперников — награда {reward} монет.".into(),
                reward_currency: 800,
                item_base_archetype_id: "artifact_ancient_relic".into(),
                item_custom_name_template: "Реликвия {location}".into(),
                item_lore_template: "Древний артефакт, найденный близ {location}.".into(),
                item_power_multiplier: 1.75,
                item_value_bonus: 600,
                agent_reaction_template: "Осторожно обсудить древнюю реликвию «{item}», найденную близ {location}.".into(),
            },
        ],
    }
}

/// Backward-compatible alias for `generic_director_catalog_ru`.
pub fn skyrim_director_catalog_ru() -> ConsequenceCatalog {
    generic_director_catalog_ru("default")
}

/// English game-agnostic consequence catalog (pluggable data — never hardcoded in `engine.rs`).
pub fn generic_director_catalog(game_id: &str) -> ConsequenceCatalog {
    ConsequenceCatalog {
        game_id: game_id.to_string(),
        templates: vec![
            ConsequenceTemplate {
                id: "legendary_blade_forged".into(),
                trigger_event_kinds: vec![
                    "legendary_forging".into(),
                    "masterwork_forged".into(),
                    "guild_trade".into(),
                    "market_boom".into(),
                ],
                trigger_categories: vec!["craft".into(), "economy".into()],
                aftermath_summary_template: "{actor} crafted a masterwork item '{item}' in {location}; word of its quality already has collectors bidding in secret.".into(),
                local_memory_template: "{actor} is fiercely proud of crafting '{item}' in {location} and guards it closely.".into(),
                contract_sender_template: "Anonymous Collector".into(),
                contract_title_template: "Contract: Acquire {item}".into(),
                contract_body_template: "{player}, word reached me that {actor} in {location} just crafted a one-of-a-kind piece called '{item}'. Bring it to me by any means — stealth or coin — and {reward} gold are yours.".into(),
                reward_currency: 650,
                item_base_archetype_id: "artifact_masterwork_weapon".into(),
                item_custom_name_template: "{actor}'s Masterwork Blade".into(),
                item_lore_template: "A masterwork piece crafted in {location} by {actor}.".into(),
                item_power_multiplier: 1.65,
                item_value_bonus: 450,
                agent_reaction_template: "Discuss the masterwork '{item}' crafted in {location} and guard against collectors.".into(),
            },
            ConsequenceTemplate {
                id: "stolen_heirloom_bounty".into(),
                trigger_event_kinds: vec![
                    "treasury_heist".into(),
                    "theft_scandal".into(),
                    "mysterious_murder".into(),
                    "tavern_brawl".into(),
                    "honor_duel".into(),
                ],
                trigger_categories: vec!["crime".into(), "social".into()],
                aftermath_summary_template: "Following trouble in {location}, {actor}'s prized '{item}' went missing and a discreet recovery bounty was dispatched.".into(),
                local_memory_template: "{actor} is furious about the trouble in {location} and wants '{item}' recovered.".into(),
                contract_sender_template: "{actor} of {location}".into(),
                contract_title_template: "Urgent: Recover {item}".into(),
                contract_body_template: "{player}, I need a capable hand in {location}. My heirloom '{item}' is at risk after recent trouble. Retrieve it and I will pay {reward} gold.".into(),
                reward_currency: 400,
                item_base_archetype_id: "artifact_heirloom_token".into(),
                item_custom_name_template: "{actor}'s Silver-Etched Dirk".into(),
                item_lore_template: "A finely balanced family heirloom tied to {actor} of {location}.".into(),
                item_power_multiplier: 1.45,
                item_value_bonus: 280,
                agent_reaction_template: "React to the stolen heirloom '{item}' in {location} with suspicion and urgency.".into(),
            },
            ConsequenceTemplate {
                id: "ancient_relic_unearthed".into(),
                trigger_event_kinds: vec![
                    "arcane_breakthrough".into(),
                    "dark_resurrection".into(),
                    "caravan_ambush".into(),
                    "local_uprising".into(),
                ],
                trigger_categories: vec!["arcane".into(), "threat".into(), "politics".into()],
                aftermath_summary_template: "An ancient relic '{item}' surfaced near {location}, drawing the attention of {actor} and rival hunters.".into(),
                local_memory_template: "{actor} witnessed the discovery of '{item}' near {location}.".into(),
                contract_sender_template: "Relic Researcher".into(),
                contract_title_template: "Expedition Notice: {item}".into(),
                contract_body_template: "{player}, reports from {location} say {actor} uncovered '{item}'. Inspect it before rival hunters claim it — {reward} gold await.".into(),
                reward_currency: 800,
                item_base_archetype_id: "artifact_ancient_relic".into(),
                item_custom_name_template: "Relic of {location}".into(),
                item_lore_template: "An ancient artifact unearthed near {location} during {actor}'s watch.".into(),
                item_power_multiplier: 1.75,
                item_value_bonus: 600,
                agent_reaction_template: "Speak cautiously about the ancient relic '{item}' unearthed near {location}.".into(),
            },
        ],
    }
}

/// Backward-compatible alias for `generic_director_catalog`.
pub fn skyrim_director_catalog() -> ConsequenceCatalog {
    generic_director_catalog("default")
}

/// Deterministic 12-item game-agnostic artifact/weapon/relic pool so fallback contracts
/// across different settlements and arcs never repeat the same item name.
/// Returns `(item_name_template, semantic_base_archetype_id, item_lore_template)`.
pub fn pick_diverse_item_spec(
    template_id: &str,
    seed_key: &str,
    is_ru: bool,
) -> (&'static str, &'static str, &'static str) {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in template_id.bytes().chain(b"|".iter().copied()).chain(seed_key.bytes()) {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }

    const RU_POOL: &[(&str, &str, &str)] = &[
        ("Клинок «Северный Ветер» ({actor})", "artifact_masterwork_sword", "Закалённый в {location} клинок работы {actor}, овеянный слухами."),
        ("Секира «Гнев Стража» ({location})", "artifact_heavy_axe", "Тяжёлая боевая секира с гравировкой, выкованная в {location}."),
        ("Серебряный кортик ({actor})", "artifact_heirloom_dagger", "Изящный семейный кортик, принадлежащий {actor} из {location}."),
        ("Древняя печать {location}", "artifact_ancient_seal", "Древний артефакт, найденный близ {location}."),
        ("Амулет Бледной Луны", "artifact_silver_amulet", "Редкий серебряный амулет с тонкой гравировкой из {location}."),
        ("Гримуар Забытых Знаков", "artifact_codex", "Древняя рукопись с тайными формулами, всплывшая в {location}."),
        ("Перстень Дома {location}", "artifact_signet_ring", "Фамильный перстень-печатка, исчезнувший после событий в {location}."),
        ("Укреплённый щит Стража", "artifact_warded_shield", "Укреплённый щит с защитными знаками, связанный с {actor}."),
        ("Клинок «Закат Границы»", "artifact_greatsword", "Боевой меч с золотой насечкой, за которым охотятся коллекционеры."),
        ("Серебряный ритуальный кинжал", "artifact_ritual_dagger", "Тонкий ритуальный кинжал, обнаруженный недалеко от {location}."),
        ("Древняя реликвия ({location})", "artifact_ancient_relic", "Позолоченная реликвия, найденная близ {location}."),
        ("Хрустальный фиал Мастера", "artifact_crystal_phial", "Редкий сосуд, пропавший у {actor} в {location}."),
    ];

    const EN_POOL: &[(&str, &str, &str)] = &[
        ("Blade of the North Wind ({actor})", "artifact_masterwork_sword", "A masterwork blade quenched in {location} by {actor}."),
        ("Warden's Wrath Axe ({location})", "artifact_heavy_axe", "An engraved battleaxe forged in {location}."),
        ("{actor}'s Silver-Etched Dirk", "artifact_heirloom_dagger", "A finely balanced family dirk tied to {actor} of {location}."),
        ("Ancient Seal of {location}", "artifact_ancient_seal", "An ancient artifact unearthed near {location}."),
        ("Amulet of the Pale Moon", "artifact_silver_amulet", "A rare engraved silver amulet surfaced in {location}."),
        ("Codex of Forgotten Signs", "artifact_codex", "An arcane manuscript uncovered near {location}."),
        ("Signet Ring of {location}", "artifact_signet_ring", "A noble signet ring missing after trouble in {location}."),
        ("Warded Sentinel Shield", "artifact_warded_shield", "A warded shield linked to {actor} in {location}."),
        ("Frontier Dusk Greatsword", "artifact_greatsword", "A gilded greatsword sought by rival collectors."),
        ("Silver Ritual Dagger", "artifact_ritual_dagger", "A ceremonial dagger discovered outside {location}."),
        ("Ancient Relic of {location}", "artifact_ancient_relic", "An ancient relic unearthed near {location}."),
        ("Artificer's Crystal Phial", "artifact_crystal_phial", "A rare crystal phial gone missing from {actor} in {location}."),
    ];

    let pool = if is_ru { RU_POOL } else { EN_POOL };
    pool[(hash as usize) % pool.len()]
}

/// S.T.A.L.K.E.R. 2 Zone consequence catalog — zero Skyrim terms.
pub fn stalker2_director_catalog() -> ConsequenceCatalog {
    ConsequenceCatalog {
        game_id: "stalker2".into(),
        templates: vec![ConsequenceTemplate {
            id: "zone_artifact_surfaced".into(),
            trigger_event_kinds: vec![
                "anomaly_surge".into(),
                "emission_aftermath".into(),
                "artifact_discovery".into(),
            ],
            trigger_categories: vec!["anomaly".into(), "zone".into(), "faction".into()],
            aftermath_summary_template: "After a fresh emission near {location}, {actor} tracked a rare anomalous artifact '{item}'.".into(),
            local_memory_template: "{actor} picked up strong detector readings for '{item}' near {location}.".into(),
            contract_sender_template: "Sidorovich (PDA Broadcast)".into(),
            contract_title_template: "PDA Contract: Retrieve {item}".into(),
            contract_body_template: "{player}, {actor} near {location} logged readings of '{item}'. Haul it back before rival squads reach the anomaly field — {reward} coupons.".into(),
            reward_currency: 12000,
            item_base_archetype_id: "stalker2_artifact_compass_base".into(),
            item_custom_name_template: "{location} Soul-Shard".into(),
            item_lore_template: "A humming gravitational artifact condensed by a Zone emission near {location}.".into(),
            item_power_multiplier: 1.55,
            item_value_bonus: 8000,
            agent_reaction_template: "Warn nearby stalkers about the anomalous surge around '{item}' near {location}.".into(),
        }],
    }
}
