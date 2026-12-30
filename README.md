<p align="center">
  <img src="assets/banner.jpg" alt="Living World AI — Multi-Game Agentic NPC & Voice Framework" width="100%" />
</p>

<h1 align="center">Living World AI Framework</h1>

<p align="center">
  <b>100% Game-Agnostic Agentic NPC, Epistemic Knowledge Graph, Action Graph DAG &amp; Authentic Voice Framework</b><br/>
  Drop-in Hexagonal AI Core for Unreal Engine 5, REDengine, Creation Engine, Unity, Godot, Roblox, and custom C++/Rust/JS games.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Core-Rust%20Workspace%20(13%20Crates)-dea584?style=flat-square&logo=rust" alt="Rust Workspace" />
  <img src="https://img.shields.io/badge/Game%20SDK-C%2B%2B20%20Header--Only-00599c?style=flat-square&logo=cplusplus" alt="C++20 SDK" />
  <img src="https://img.shields.io/badge/Contracts-36%20Events%20%7C%2050%20Commands-38bdf8?style=flat-square" alt="Contracts" />
  <img src="https://img.shields.io/badge/Voice-OmniVoice%20%7C%20Realtime%20%7C%20XTTS-10b981?style=flat-square" alt="Voice Stack" />
  <img src="https://img.shields.io/badge/Architecture-Hexagonal%20(P--1)-f59e0b?style=flat-square" alt="Hexagonal" />
</p>

---

## Why Living World AI?

Most "AI NPC" integrations are stateless chat wrappers bolted onto a single game. **Living World AI** is a complete, engine-agnostic simulation and orchestration runtime where NPCs **only know what they truly perceive or hear through rumors**, remember across save-file branches, coordinate multi-step physical actions with other NPCs, and speak in authentic cloned voices with sub-second latency.

### Core Capabilities

- **Epistemic Knowledge Graph (`INV-1` — Zero Omniscience):** SQLite + FTS5 + Save-Branching Commit DAG with per-NPC, per-Location, and per-Faction ACLs. Reloading an older save rewinds world memory deterministically (`INV-2`).
- **Durable Multi-Agent Action Graph (`ActionGraphPlan`):** NPCs plan and execute sequential physical action graphs (`walk_to_actor`, `walk_to_position`, `pickup_item`, `transfer_item`, `open_npc_inventory`, `create_artifact`, `recruit_companion`, `talk_to_npc`) with SQLite checkpoints and closed-loop engine acknowledgements (`INV-3`).
- **Tiered Epistemic Acquaintance & Rumor Propagation:** Strangers stay strangers until introduced; aliases propagate realistically by hearing radius, settlement tier, and road hops (`DailyHopPropagator`).
- **Dual-Speed LLM Routing:** Ultra-low-latency streaming voice/dialogue lane (`openai-realtime-stream`, `gpt-5.4-nano`, `gpt-4o-mini`) paired with a deeper background reasoning lane (`gpt-5.4-mini` or local `Ollama`) for memory extraction, worldview synthesis, and consequence orchestration.
- **Authentic Local & Cloud Voice Stack:** Zero-shot local voice cloning via **OmniVoice CUDA** (`:8789`, 1.94 GB VRAM, ~834 ms/line, `speed=1.28`), **OpenAI Realtime Streaming**, **XTTS-v2**, and optional **RVC v2** (`RVC_ENABLED=0` by default).
- **Anti-Slop Radiant Life:** Cell-wide `AmbientTopicLedger` (15-minute event deduplication + 8-line anti-slop ring buffer) and data-driven `PersonaPack` + `WorldGlossary` loading — zero hardcoded game IP.
- **Live Observability Dashboard & Mobile Companion:** Built-in web dashboard (`:17421`) with interactive Knowledge Graph, World Map overlay (`WORLD_MAP_SVG_PATH`), Action Graph visualizer, Prompt Studio, and an Android companion app (`05-mobile-companion/`).

---

## Architecture Overview

```mermaid
flowchart LR
    subgraph Game["Game Client (Any Engine)"]
        SDK["C++20 SDK / Luau / C# / JS\nPerception · Actions · 3D Audio"]
    end

    subgraph Core["02-ai-core (Rust Sidecar · :17420 WS / :17421 HTTP)"]
        WS["WS Transport & Router\n36 GameEvents ↔ 50 GameCommands"]
        DOM["Hexagonal Domain Core\nPASM · ActionGraph · Acquaintance · Rumors"]
        KG["SQLite Knowledge Graph\nSave-DAG · FTS5 · ACLs"]
        SIM["WorldSim & Consequence Director\nSignal-Driven Scenarios"]
        DASH["Web Dashboard & SSE\nMap · Graph · Prompt Studio"]
    end

    subgraph AI["LLM & Voice Nodes"]
        LLM["Dual-Speed LLM\nRealtime Stream · OpenAI · Ollama"]
        VOICE["04-voice-nodes\nOmniVoice :8789 · XTTS :17425 · RVC :17426"]
    end

    SDK <-->|"JSON Envelope (WS / HTTP)"| WS
    WS <--> DOM
    DOM <--> KG
    DOM <--> SIM
    DOM <--> LLM
    DOM <--> VOICE
    Core --> DASH
```

---

## Repository Layout

| Layer | Path | Description |
| :--- | :--- | :--- |
| **Contracts** | [`01-contracts/`](01-contracts/) | Canonical JSON Schemas (`envelope`, `game_event`, `game_command`, `world_pack`, `persona_pack`, `artifact_catalog`), [`invariants.md`](01-contracts/invariants.md), and [`http_and_debug_api.md`](01-contracts/http_and_debug_api.md). |
| **AI Core** | [`02-ai-core/`](02-ai-core/) | Standalone Rust Cargo workspace (13 crates): `domain`, `world-sim`, `consequence-engine`, `adapter-kg-sqlite`, `adapter-llm`, `adapter-tts`, `adapter-asr`, `adapter-mcp-world`, `adapter-transport-ws`, `adapter-dashboard-web`, `adapter-sim-headless`, `sidecar`, `living-world-launcher`. |
| **Game SDK** | [`03-game-adapter-sdk/`](03-game-adapter-sdk/) | Header-only C++20 interfaces (`IGameBridgeClient`, `IPerceptionPoller`, `IActionExecutor`, `INpcWatchManager`, `ISpatialAudioPlayer`, `ISaveLoadHook`, `IUiMenuMonitor`, `IArtifactRuntimeTracker`), UE5/REDengine stubs, and `headless-game-sim.mjs`. |
| **Voice Nodes** | [`04-voice-nodes/`](04-voice-nodes/) | Portable Docker + Python voice microservices: OmniVoice (`:8789`), XTTS-v2 (`:17425`), optional RVC v2 (`:17426`), and AMP batch RVC trainer. |
| **Companion** | [`05-mobile-companion/`](05-mobile-companion/) | Android companion app (`com.livingworld.companion`) with SSE live feed, Knowledge Graph WebView, PTT STT, and foreground TTS worker. |
| **Reference World** | [`worlds/example_world/`](worlds/example_world/) | Neutral reference pack (`world_pack.json`, `persona_pack.json`, `glossary.json`) loaded by default when `WORLD_PACK_PATH` is unset. |
| **Docs & Guides** | [`docs/`](docs/) | [`UNIVERSAL_GAME_INTEGRATION_BLUEPRINT.md`](docs/UNIVERSAL_GAME_INTEGRATION_BLUEPRINT.md), [`VOICE_SELF_TRAINING_GUIDE.md`](docs/VOICE_SELF_TRAINING_GUIDE.md), [`ARCHITECTURE.md`](ARCHITECTURE.md), and full subsystem specs. |

---

## Quick Start

### 1. Build & Verify the Rust AI Core

```bash
# Compile all 13 workspace crates
cargo check --manifest-path 02-ai-core/Cargo.toml --workspace

# Run core domain & consequence-engine tests
cargo test --manifest-path 02-ai-core/Cargo.toml -p domain --lib
cargo test --manifest-path 02-ai-core/Cargo.toml -p consequence-engine --lib
```

### 2. Configure & Launch the Sidecar

```bash
# Copy environment template and configure your LLM/voice provider
cp .env.example .env

# Run sidecar against the built-in neutral reference world (worlds/example_world/)
cargo run --manifest-path 02-ai-core/Cargo.toml --bin sidecar
```

- **Game WebSocket Endpoint:** `ws://127.0.0.1:17420/ws/game`
- **Live Dashboard & API:** `http://127.0.0.1:17421/`
- **Custom World Pack:** set `WORLD_PACK_PATH=worlds/<your_game>/world_pack.json` (auto-loads sibling `persona_pack.json` and `glossary.json`) and optional `WORLD_MAP_SVG_PATH`.

### 3. Start Local Authentic Voice Cloning (Optional)

```bash
cd 04-voice-nodes
docker compose up -d omnivoice
```

See [`docs/VOICE_SELF_TRAINING_GUIDE.md`](docs/VOICE_SELF_TRAINING_GUIDE.md) and [`docs/UNIVERSAL_GAME_INTEGRATION_BLUEPRINT.md`](docs/UNIVERSAL_GAME_INTEGRATION_BLUEPRINT.md) for full integration instructions.

---

## Architectural Invariants

1. **`P-1` — Strict Hexagonal Boundaries:** `domain` has zero game-engine, HTTP, SQLite, or game-IP dependencies. All game lore lives in external JSON packs.
2. **`INV-1` — Epistemic Isolation:** No NPC may ever read or speak about events outside its witnessed perception, direct conversation, or road-propagated rumor ACLs.
3. **`INV-2` — Save-DAG Determinism:** Every world mutation appends to a Git-like commit graph; loading an earlier save checks out its exact historical commit cleanly.
4. **`INV-3` — Closed-Loop Ground Truth:** Action Graph steps and inventory transfers are verified against live engine acknowledgements before advancing.
