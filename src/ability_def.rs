#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AbilityBehavior(pub u32);

impl AbilityBehavior {
    pub const HIDDEN: Self = Self(1 << 0);
    pub const PASSIVE: Self = Self(1 << 1);
    pub const NO_TARGET: Self = Self(1 << 2);
    pub const UNIT_TARGET: Self = Self(1 << 3);
    pub const POINT: Self = Self(1 << 4);
    pub const AOE: Self = Self(1 << 5);
    pub const NOT_LEARNABLE: Self = Self(1 << 6);
    pub const CHANNELLED: Self = Self(1 << 7);
    pub const DIRECTIONAL: Self = Self(1 << 8);
    pub const IMMEDIATE: Self = Self(1 << 9);
    pub const AUTOCAST: Self = Self(1 << 10);
    pub const AURA: Self = Self(1 << 11);
    pub const TOGGLE: Self = Self(1 << 12);

    pub const fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TargetTeam {
    None,
    Friendly,
    Enemy,
    Both,
    Custom,
}

impl TargetTeam {
    pub const fn as_kv(self) -> &'static str {
        match self {
            Self::None => "DOTA_UNIT_TARGET_TEAM_NONE",
            Self::Friendly => "DOTA_UNIT_TARGET_TEAM_FRIENDLY",
            Self::Enemy => "DOTA_UNIT_TARGET_TEAM_ENEMY",
            Self::Both => "DOTA_UNIT_TARGET_TEAM_BOTH",
            Self::Custom => "DOTA_UNIT_TARGET_TEAM_CUSTOM",
        }
    }

    pub const fn as_i32(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Friendly => 1,
            Self::Enemy => 2,
            Self::Both => 3,
            Self::Custom => 4,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TargetType {
    None,
    Hero,
    Basic,
    HeroAndBasic,
    Building,
    All,
}

impl TargetType {
    pub const fn as_kv(self) -> &'static str {
        match self {
            Self::None => "DOTA_UNIT_TARGET_NONE",
            Self::Hero => "DOTA_UNIT_TARGET_HERO",
            Self::Basic => "DOTA_UNIT_TARGET_BASIC",
            Self::HeroAndBasic => "DOTA_UNIT_TARGET_HERO | DOTA_UNIT_TARGET_BASIC",
            Self::Building => "DOTA_UNIT_TARGET_BUILDING",
            Self::All => "DOTA_UNIT_TARGET_ALL",
        }
    }

    pub const fn as_i32(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Hero => 1,
            Self::Basic => 18,
            Self::HeroAndBasic => 19,
            Self::Building => 4,
            Self::All => 55,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DamageType {
    None,
    Physical,
    Magical,
    Pure,
}

impl DamageType {
    pub const fn as_kv(self) -> &'static str {
        match self {
            Self::None => "DAMAGE_TYPE_NONE",
            Self::Physical => "DAMAGE_TYPE_PHYSICAL",
            Self::Magical => "DAMAGE_TYPE_MAGICAL",
            Self::Pure => "DAMAGE_TYPE_PURE",
        }
    }

    pub const fn as_i32(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Physical => 1,
            Self::Magical => 2,
            Self::Pure => 4,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SpellImmunity {
    None,
    EnemiesYes,
    EnemiesNo,
    AlliesYes,
    AlliesNo,
}

impl SpellImmunity {
    pub const fn as_kv(self) -> &'static str {
        match self {
            Self::None => "SPELL_IMMUNITY_NONE",
            Self::EnemiesYes => "SPELL_IMMUNITY_ENEMIES_YES",
            Self::EnemiesNo => "SPELL_IMMUNITY_ENEMIES_NO",
            Self::AlliesYes => "SPELL_IMMUNITY_ALLIES_YES",
            Self::AlliesNo => "SPELL_IMMUNITY_ALLIES_NO",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FieldType {
    Float,
    Integer,
}

impl FieldType {
    pub const fn as_kv(self) -> &'static str {
        match self {
            Self::Float => "FIELD_FLOAT",
            Self::Integer => "FIELD_INTEGER",
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct AbilitySpecial {
    pub key: &'static str,
    pub field_type: FieldType,
    pub values: &'static str,
    pub en_label: &'static str,
    pub ru_label: &'static str,
}

#[derive(Copy, Clone, Debug)]
pub struct AbilityLocale {
    pub en_name: &'static str,
    pub en_desc: &'static str,
    pub en_summary: &'static str,
    pub ru_name: &'static str,
    pub ru_desc: &'static str,
    pub ru_summary: &'static str,
}

#[derive(Copy, Clone, Debug)]
pub struct AbilityDef {
    pub name: &'static str,
    pub texture: &'static str,
    pub behavior: AbilityBehavior,
    pub target_team: TargetTeam,
    pub target_type: TargetType,
    pub damage_type: DamageType,
    pub spell_immunity: SpellImmunity,
    pub cast_range: &'static str,
    pub cooldown: &'static str,
    pub mana_cost: &'static str,
    pub cast_point: &'static str,
    pub specials: &'static [AbilitySpecial],
    pub locale: AbilityLocale,
}
