


# mission statement

A YuGiOh simulator with:
* full PSCT compliance and effect chain resolution
* the performance benefits of an entity component system architecture
* modular interface allowing for any kind of custom card pool, ruling, etc.
* play-by-play state capture with replays ability
* strong data analysis of deck performance and individual card value 


src/
│
├── main.rs
│
├── card/ (immutable card data (rules text))
│   ├── mod.rs - Re-exports card-related types
│   ├── definitions.rs - A static card database schema
│   ├── effects.rs - the data representation of effects
│   ├── psct.rs - the PSCT AST (Abstract Syntax Tree)
│
├── ecs/ - runtime state (facts only)
│   ├── mod.rs - Re-exports ECS modules.
│   ├── components.rs - ECS components attached to entities.
│   ├── zones.rs - Zone-related types.
│   ├── intents.rs - Player or game actions, expressed as data.
│
├── game/ (orchestration & turn flow)
│   ├── mod.rs - Re-exports game logic.
│   ├── init.rs - World setup and deck spawning.
│   ├── context.rs - The glue between ECS and rules.
│   ├── loop.rs - Turn/phase progression.
│
├── systems/ (simple state mutations)
│   ├── mod.rs
│   ├── draw.rs - Moves a card from Deck → Hand.
│   ├── summon.rs - Handles Normal Summon, Special Summon placement.
│   ├── move_card.rs - Generic zone-to-zone movement.
│
├── effect_engine/ (PSCT execution)
│   ├── mod.rs 
│   ├── activate.rs - Entry point for activating an effect
│   ├── chain.rs - Chain links, spell speed ordering.
│   ├── interpreter.rs - PSCT → ECS mutations.
│
├── util/
│   ├── mod.rs
│   ├── ids.rs - Type-safe IDs (CardId, Entity wrappers).
│   ├── debug.rs - Pretty-print world state (hugely helpful).
│
└── tests/
    └── basic_duel.rs - integration tests
