┌─────────────────────────────────────────────────────────────────────────────┐
│                           SIMULATION HARNESS                                 │
│  - Spawns N game instances                                                  │
│  - Manages parallelization (thread pool)                                    │
│  - Aggregates results                                                       │
└────────────────┬────────────────────────────────────────────────────────────┘
                 │
                 ├──> Game Instance 1 (thread 1)
                 ├──> Game Instance 2 (thread 2)
                 └──> Game Instance N (thread N)
                 
┌─────────────────────────────────────────────────────────────────────────────┐
│                          GAME INSTANCE                                       │
│                                                                              │
│  ┌────────────────────────────────────────────────────────────────────┐    │
│  │                        GAME STATE                                   │    │
│  │                                                                     │    │
│  │  ┌──────────────────┐        ┌──────────────────┐                │    │
│  │  │   ECS WORLD      │        │  GAME METADATA   │                │    │
│  │  │   (EnTT)         │        │  - Turn counter   │                │    │
│  │  │                  │        │  - Phase          │                │    │
│  │  │  Components:     │        │  - Priority player│                │    │
│  │  │  - Card          │        │  - Game result    │                │    │
│  │  │  - Stats         │        └──────────────────┘                │    │
│  │  │  - Position      │                                             │    │
│  │  │  - Zone          │        ┌──────────────────┐                │    │
│  │  │  - Effects       │        │  EFFECT CHAIN    │                │    │
│  │  │  - Tags          │        │  (LIFO Stack)    │                │    │
│  │  └──────────────────┘        │                  │                │    │
│  │                               │  [Effect 3] ←top │                │    │
│  │                               │  [Effect 2]      │                │    │
│  │                               │  [Effect 1]      │                │    │
│  │                               └──────────────────┘                │    │
│  └────────────────────────────────────────────────────────────────────┘    │
│                                                                              │
│  ┌────────────────────────────────────────────────────────────────────┐    │
│  │                        GAME SYSTEMS                                 │    │
│  │                                                                     │    │
│  │  ┌──────────────────────────────────────────────────────────────┐ │    │
│  │  │  TURN SYSTEM                                                  │ │    │
│  │  │  - Manages phase progression (Draw→Standby→Main1→Battle→     │ │    │
│  │  │    Main2→End)                                                 │ │    │
│  │  │  - Triggers phase-based effects                               │ │    │
│  │  │  - Checks win conditions                                      │ │    │
│  │  └──────────────────────────────────────────────────────────────┘ │    │
│  │                                                                     │    │
│  │  ┌──────────────────────────────────────────────────────────────┐ │    │
│  │  │  ACTION SYSTEM                                                │ │    │
│  │  │  - Validates player actions (legal moves)                     │ │    │
│  │  │  - Normal summon / set                                        │ │    │
│  │  │  - Activate spell/trap                                        │ │    │
│  │  │  - Declare attack                                             │ │    │
│  │  │  - Change position                                            │ │    │
│  │  └──────────────────────────────────────────────────────────────┘ │    │
│  │                                                                     │    │
│  │  ┌──────────────────────────────────────────────────────────────┐ │    │
│  │  │  BATTLE SYSTEM                                                │ │    │
│  │  │  - Attack declaration → damage calculation                    │ │    │
│  │  │  - Handles battle destruction                                 │ │    │
│  │  │  - Triggers battle-related effects                            │ │    │
│  │  └──────────────────────────────────────────────────────────────┘ │    │
│  │                                                                     │    │
│  │  ┌──────────────────────────────────────────────────────────────┐ │    │
│  │  │  EFFECT SYSTEM                                                │ │    │
│  │  │  ┌────────────────┐  ┌─────────────────┐  ┌───────────────┐ │ │    │
│  │  │  │ Trigger Detector│  │ Effect Builder  │  │ Effect Resolver│ │ │    │
│  │  │  │                │  │                 │  │               │ │ │    │
│  │  │  │ Watches for:   │  │ - Gets targeting│  │ - Pops chain  │ │ │    │
│  │  │  │ - Summons      │→ │   from AI       │→ │ - Executes    │ │ │    │
│  │  │  │ - Flips        │  │ - Builds effect │  │   primitives  │ │ │    │
│  │  │  │ - Destroys     │  │   on chain      │  │ - Mutates ECS │ │ │    │
│  │  │  │ - Activations  │  │                 │  │               │ │ │    │
│  │  │  └────────────────┘  └─────────────────┘  └───────────────┘ │ │    │
│  │  │                                                                │ │    │
│  │  │  Uses: EffectInterpreter + EffectDefinitions from CardDB     │ │    │
│  │  └──────────────────────────────────────────────────────────────┘ │    │
│  │                                                                     │    │
│  │  ┌──────────────────────────────────────────────────────────────┐ │    │
│  │  │  AI DECISION SYSTEM                                           │ │    │
│  │  │  - Query valid actions from current game state                │ │    │
│  │  │  - Select action based on policy (random / heuristic / ML)    │ │    │
│  │  │  - Provide targeting choices when effects activate            │ │    │
│  │  └──────────────────────────────────────────────────────────────┘ │    │
│  │                                                                     │    │
│  │  ┌──────────────────────────────────────────────────────────────┐ │    │
│  │  │  STATE CAPTURE SYSTEM                                         │ │    │
│  │  │  - Snapshots game state each turn                             │ │    │
│  │  │  - Serializes to binary format                                │ │    │
│  │  │  - Writes to disk                                             │ │    │
│  │  └──────────────────────────────────────────────────────────────┘ │    │
│  └────────────────────────────────────────────────────────────────────┘    │
│                                                                              │
│  Game Loop:                                                                 │
│  1. Turn System: Advance phase                                              │
│  2. AI System: Choose action                                                │
│  3. Action System: Validate & execute                                       │
│  4. Effect System: Detect triggers → build chain → resolve                  │
│  5. State Capture: Snapshot                                                 │
│  6. Repeat until game end                                                   │
└─────────────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────────────┐
│                         SUPPORTING SYSTEMS                                   │
│                                                                              │
│  ┌──────────────────────────────────────────────────────────────────┐      │
│  │  CARD DATABASE (Loaded at startup)                               │      │
│  │  - cards.json → CardData structs                                 │      │
│  │  - EffectParser converts JSON → EffectDefinitions                │      │
│  │  - Global singleton, read-only during simulation                 │      │
│  └──────────────────────────────────────────────────────────────────┘      │
│                                                                              │
│  ┌──────────────────────────────────────────────────────────────────┐      │
│  │  EFFECT INTERPRETER (Stateless)                                  │      │
│  │  - execute(EffectDefinition, ECS World, AI)                      │      │
│  │  - Implements all primitives                                     │      │
│  │  - Can be called from any thread                                 │      │
│  └──────────────────────────────────────────────────────────────────┘      │
└─────────────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────────────┐
│                          DATA PIPELINE                                       │
│                                                                              │
│  Simulation → Binary snapshots (.bin files)                                 │
│      ↓                                                                       │
│  Python/Pandas ingestion                                                    │
│      ↓                                                                       │
│  Analysis:                                                                   │
│  - Card win rates                                                           │
│  - Card ELO calculation                                                     │
│  - Board state correlations                                                 │
│  - Action value estimation                                                  │
│      ↓                                                                       │
│  Visualization / ML Training                                                │
└─────────────────────────────────────────────────────────────────────────────┘