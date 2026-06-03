use hecs::World;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;

// idea: is_nomi() - method that checks if it is a normal effect monster and has a normal-summon-set restriction.

/// ----------------------------------------------------------------------------
/// Card Effect data structures
/// ----------------------------------------------------------------------------
enum SpellSpeed {
    SpellSpeed1 = 1,
    SpellSpeed2 = 2,
    SpellSpeed3 = 3, // Only Counter Traps have this
}

struct Effect {
    // Metadata for the effect itself
    effect_name: String, // Optional: useful for debugging/displaying specific effects ("Gale ATK Halving effect")
    effect_timing: EffectTimingType,
    can_be_activated_from: Vec<EffectLocation>, // e.g., [Field, Graveyard]
    
    // PSCT Structure
    activation_conditions: Vec<Condition>, // Everything before the ":"
    activation_cost_actions: Vec<CostAction>, // Everything between the ":" and ";"
    outcome_result: Vec<Outcome>, // Everything after the ";"
    
    // Rulings modifiers (Durations, Lingering Effects, etc.)
    spell_speed: SpellSpeed,
    is_optional: bool, // "You can" vs. "You must"

}    

enum EffectTimingType {
    Trigger,     // e.g., "When a monster is Normal Summoned:", "If X happens:"
    Ignition,    // e.g., "During your Main Phase: You can...", usually once per turn
    Quick,       // e.g., "During either player's Main Phase: You can...", has Spell Speed 2
    Continuous,  // A static field effect that is always on (e.g., Skill Drain)
    Unclassified, // Effects that don't fall into the above (e.g., some lingering effects)
}

enum EffectLocation {
    Hand,
    Field,
    Graveyard,
    Banish_Zone,
    Deck,
    Extra_Deck, // For some specific Xyz/Links that interact from the ED
    Spell_Trap_Zone, 
    Pendulum_Zone, // For Pendulum effects
}

/// ----------------------------------------------------------------------------
/// Summoning type data structures
/// ----------------------------------------------------------------------------
enum SummonMethodType {
    Normal_Summon_Set,
    // Covers all activations that use a Chain.
    // This includes Spells/Traps/Monster effects with : or ;
    // e.g., Monster Reborn
    Special_Summon_Generic_Effect,
    // Built-in effect not starting a chain
    // Covers built-in summons with no : or ;
    // e.g., Cyber Dragon
    Special_Summon_Inherent_Condition,
    Fusion_Summon,
    Ritual_Summon,
    Synchro_Summon,
    Xyz_Summon,
    Link_Summon
}

SummonMethod {
    summon_type: SummonMethodType,
    costs: Vec<Cost>,
    conditions: Vec<Condition>
}

/// ----------------------------------------------------------------------------
/// Card type specific data structures
/// ----------------------------------------------------------------------------

/// Effect monsters can sometimes have Abilities, additional properties that
/// engage with and govern its printed effect text
enum MonsterEffectAbility {
    Flip,
    Toon,
    Spirit,
    Union,
    Gemini,
}

/// This is nominal, i.e. what color is the card
enum MonsterCardType {
    Normal,
    Effect(Optional<MonsterEffectAbility>),
    Fusion,
    Ritual,
    Synchro,
    Xyz,
    Pendulum(PendulumMonsterType),
    Link
}

/// Define specific properties for Monsters
struct MonsterSpecs {
    attribute: String,
    level: u8,
    race: String,
    atk: u32,
    def: u32,
    is_tuner: bool,
    card_subtype: MonsterCardType,
    summon_methods: Vec<SummonMethod>,
}

/// Types of Spell Card designations
enum SpellType {
    Normal,
    QuickPlay,
    Continuous,
    Field,
    Equip
}

/// Types of Trap Card designations
enum TrapType {
    Normal,
    Continuous,
    Counter
}

// Use an enum to hold the specific data for each card type
enum CardTypeData {
    Monster(MonsterSummonType, MonsterSpecs),
    Spell(SpellType),
    Trap(TrapType),
}

/// The main `Card` struct combines common data with the type-specific enum
struct Card {
    id: u32,
    name: String,
    specifics: CardTypeData,
    text: String,
    effects: Optional<Vec<Effect>>,
    images: {
        full: String,
        small: String,
        art: String
    }
}

type CardId = u32;

struct CardDatabase {
    cards: HashMap<CardId, Card>,
}

/// ----------------------------------------------------------------------------
/// Board State data structures
/// ----------------------------------------------------------------------------

// Represents which player controls this state (used for linking things together)
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum PlayerId {
    Player1,
    Player2,
}


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum CardPosition {
    FaceUpAttack,
    FaceDownDefense,
    FaceUpDefense,
    // Note: FaceDownAttack doesn't exist in modern Yugioh rules for monsters
    FaceDownSpellTrap,
    FaceUpSpellTrap,
    FaceUpFieldSpell,
}

type InstanceId = u64;

// A runtime representation of a card instance on the field
// It links back to the static Card ID from your database
struct CardInstance {
    instance_id: InstanceId, // Unique ID for this specific physical card in the duel
    card_id: u32,     // ID from your `Card` database
    position: CardPosition, // Attack/Defense, Face-up/Face-down
    controller: PlayerId,   // Who currently controls it
    // Original owner, useful for certain edge cases (e.g., control ends)
    owner: PlayerId,        

    // Runtime modifiers (e.g., from Equip Spells, Field Spells)
    runtime_name_override: String,
    runtime_atk_override: i32,
    runtime_def_override: i32,
    runtime_level_override: i8,
    runtime_attr_override: String,
    runtime_race_override: String,
    is_tuner_override: bool,
    runtime_ability_override: MonsterEffectAbility
}

struct InstancePool {
    instances: HashMap<InstanceId, CardInstance>,
}


struct PlayerState {
    id: PlayerId,
    life_points: u32,
    deck: Vec<InstanceId>,
    hand: Vec<InstanceId>,
    graveyard: Vec<InstanceId>,
    banished: Vec<InstanceId>,
    
    // Track common one-time-per-turn effects
    normal_summons_this_turn: u8,
    can_conduct_battle_phase: bool,

    // Add any continuous status effects applied to the player (e.g., can't draw cards)
    status_effects: Vec<PlayerStatusEffect>, 
}



struct BoardState {
    turn_counter: u32,
    current_phase: GamePhase,
    priority_player: PlayerId, // Who currently has the right to act first in a phase

    player1: PlayerState,
    player2: PlayerState,
    
    // The field layout uses `Option<CardInstance>` for occupied/empty zones.
    // We use vectors of Options to model the fixed zone counts (5 spots).
    
    p1_monster_zones: Vec<Option<CardInstance>>,
    p1_spell_trap_zones: Vec<Option<CardInstance>>,
    p1_field_spell_zone: Option<CardInstance>,

    p2_monster_zones: Vec<Option<CardInstance>>,
    p2_spell_trap_zones: Vec<Option<CardInstance>>,
    p2_field_spell_zone: Option<CardInstance>,
}

#[derive(Debug, PartialEq, Eq)]
enum GamePhase {
    DrawPhase,
    StandbyPhase,
    MainPhase1, 
    BattlePhase, // If BP is skipped, MP2 is also skipped.
    MainPhase2,
    EndPhase,
}


/// ----------------------------------------------------------------------------
/// Mechanical Functions
/// ----------------------------------------------------------------------------

// Define a simple error type
#[derive(Debug)]
struct EmptyDeckError;

fn draw_card(player: &mut PlayerState, instances: &InstancePool) -> Result<(), EmptyDeckError> {
    match player.deck.pop() {
        Some(instance_id) => {
            player.hand.push(instance_id);
            Ok(())
        }
        None => {
            Err(EmptyDeckError)
        }
    }
}

fn normal_summon(
    instance_id: InstanceId,
    player: &mut PlayerState,
    board: &mut BoardState,
    instances: &mut InstancePool,
    card_db: &CardDatabase,
) {
    let instance = instances.instances.get_mut(&instance_id).unwrap();
    let card = &card_db.cards[&instance.card_id];

    // Validate card is a monster
    let monster_specs = match &card.specifics {
        CardTypeData::Monster(_, specs) => specs,
        _ => panic!("Tried to summon non-monster"),
    };

    // Check summon rules
    if player.normal_summons_this_turn >= 1 {
        panic!("Already used normal summon");
    }

    // Place in a monster zone, update instance
    instance.position = CardPosition::FaceUpAttack;
    instance.controller = player.id;

    player.normal_summons_this_turn += 1;
}


fn complete_turn(player: &mut PlayerState, instances: &InstancePool) -> Result<(), TurnError> {
    // If draw_card returns Err, the function returns immediately.
    // If Ok(()), execution continues to the next line.
    draw_card(player, instances)?; 

    play_card_phase(player, instances)?;

    end_turn_cleanup(player, instances)?;

    // Only if all steps succeed do we return Ok(())
    Ok(()) 
}

