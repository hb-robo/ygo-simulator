GAME START
↓
Initialize:
  - Create 2 decks (40 cards each, random from LOB pool)
  - Shuffle decks
  - Draw 5 cards each
  - Determine first player
  - Create entities for all cards in ECS
↓
┌─────────────────────────────────────────────────┐
│ TURN LOOP                                        │
│                                                  │
│ 1. DRAW PHASE                                   │
│    - Draw 1 card                                │
│    - Trigger draw-phase effects                 │
│                                                  │
│ 2. STANDBY PHASE                                │
│    - Resolve standby effects                    │
│    - Decrement duration counters                │
│                                                  │
│ 3. MAIN PHASE 1                                 │
│    ┌──────────────────────────────────────┐    │
│    │ AI Action Loop:                       │    │
│    │   Query valid actions:                │    │
│    │   - Normal summon monster             │    │
│    │   - Set monster                       │    │
│    │   - Activate spell/trap               │    │
│    │   - Change monster position           │    │
│    │   - End phase                         │    │
│    │                                        │    │
│    │   AI selects action                   │    │
│    │   ActionSystem validates              │    │
│    │   Execute action:                     │    │
│    │     - Mutate ECS components           │    │
│    │     - May trigger effects → chain     │    │
│    │                                        │    │
│    │   If chain not empty:                 │    │
│    │     Resolve chain (LIFO)              │    │
│    │                                        │    │
│    │   Repeat until AI chooses "end phase" │    │
│    └──────────────────────────────────────┘    │
│                                                  │
│ 4. BATTLE PHASE                                 │
│    ┌──────────────────────────────────────┐    │
│    │ Attack Loop:                          │    │
│    │   Query attackable monsters           │    │
│    │   AI selects attacker + target        │    │
│    │   BattleSystem:                       │    │
│    │     - Calculate damage                │    │
│    │     - Apply LP changes                │    │
│    │     - Handle destruction              │    │
│    │     - Trigger battle effects → chain  │    │
│    │   Resolve chain                       │    │
│    │   Repeat until no more attacks        │    │
│    └──────────────────────────────────────┘    │
│                                                  │
│ 5. MAIN PHASE 2                                 │
│    - Same as Main Phase 1                      │
│                                                  │
│ 6. END PHASE                                    │
│    - Resolve end-phase effects                  │
│    - Return control of borrowed cards           │
│    - Decrement turn counters                    │
│    - STATE CAPTURE: Snapshot to disk            │
│                                                  │
│ 7. CHECK WIN CONDITIONS                         │
│    - LP ≤ 0?                                    │
│    - Deck out?                                  │
│    - Turn limit reached?                        │
│    If not: Switch player, goto DRAW PHASE      │
└─────────────────────────────────────────────────┘
↓
GAME END
- Write final state
- Return GameResult
