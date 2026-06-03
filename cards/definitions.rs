use serde::Deserialize;

/// Type alias for a card’s unique database ID
pub type CardId = u32;

/// ------------------------
/// Monster type enum
/// ------------------------
#[derive(Debug, Deserialize, Clone)]
pub enum MonsterCardType {
    Normal,
    Effect(Option<MonsterEffectAbility>),
    Fusion,
    Ritual,
    Synchro,
    Xyz,
    Pendulum(PendulumMonsterType),
    Link,
}

#[derive(Debug, Deserialize, Clone)]
pub enum MonsterEffectAbility {
    Flip,
    Toon,
    Spirit,
    Union,
    Gemini,
}

#[derive(Debug, Deserialize, Clone)]
pub enum PendulumMonsterType {
    Normal,
    Effect(Option<MonsterEffectAbility>),
    Fusion,
    Ritual,
    Xyz
}

/// ------------------------
/// Spell and Trap types
/// ------------------------
#[derive(Debug, Deserialize, Clone)]
pub enum SpellType {
    Normal,
    QuickPlay,
    Continuous,
    Field,
    Equip,
}

#[derive(Debug, Deserialize, Clone)]
pub enum TrapType {
    Normal,
    Continuous,
    Counter,
}

/// ------------------------
/// Monster stats
/// ------------------------
#[derive(Debug, Deserialize, Clone)]
pub struct MonsterSpecs {
    pub attribute: String,
    pub level: u8,
    pub race: String,
    pub atk: u32,
    pub def: u32,
    pub is_tuner: bool,
    pub card_subtype: MonsterCardType,
}

/// ------------------------
/// Main Card struct
/// ------------------------
#[derive(Debug, Deserialize, Clone)]
pub struct Card {
    pub id: CardId,
    pub name: String,
    pub text: String,
    pub images: CardImages,
    pub specifics: CardTypeData,
    pub effects: Option<Vec<EffectId>>,
}

/// CardTypeData: Monster, Spell, Trap
#[derive(Debug, Deserialize, Clone)]
pub enum CardTypeData {
    Monster(MonsterSpecs),
    Spell(SpellType),
    Trap(TrapType),
}

/// Images (for UI / debugging)
#[derive(Debug, Deserialize, Clone)]
pub struct CardImages {
    pub full: String,
    pub small: String,
    pub art: String,
}
