use crate::card::definitions::CardId;
use crate::card::psct::EffectId;
use crate::game::PlayerId;
use crate::ecs::zones::Zone;
use crate::card::definitions::MonsterCardType;
use crate::card::definitions::SpellType;
use crate::card::definitions::TrapType;

/// ------------------------
/// Card identity
/// ------------------------

/// Reference to the card definition (immutable)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CardDefId(pub CardId);

/// Unique identifier for a specific instance in a duel
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InstanceId(pub u64);

/// Who currently controls the card
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controller(pub PlayerId);

/// Who originally owned the card
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner(pub PlayerId);

/// ------------------------
/// Card state in the world
/// ------------------------

/// Position (face-up/down, attack/defense)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position(pub crate::game::CardPosition);

/// Zone the card is currently in
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InZone(pub Zone);

/// Runtime modifiers for monster stats
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtkModifier(pub i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefModifier(pub i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelModifier(pub i8);

/// Optional: mark if monster is a tuner for Synchro checks
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IsTuner(pub bool);

/// ------------------------
/// Effects / temporary status
/// ------------------------

/// Marker for continuous effects active on a card
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContinuousEffect(pub EffectId);

/// Marker that an effect is currently waiting on the chain
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingEffect(pub EffectId);

/// ------------------------
/// Turn / per-player state (optional in ECS or as singleton components)
/// ------------------------

/// Tracks if a card has attacked this turn
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HasAttacked(pub bool);

/// Tracks if a card has been summoned this turn (for normal summon rules)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SummonedThisTurn(pub bool);

/// Marker for once-per-turn effects applied
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsedOnceThisTurn(pub EffectId);

