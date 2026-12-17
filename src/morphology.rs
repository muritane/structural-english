//! Typed features; actual inventories are loaded from the language model.
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Person { First, Second, Third }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Number { Singular, Plural }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Case { Subject, Object }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ReferenceRule {
    Speaker, SpeakerGroup, Addressee, ContextDependent, ContextDependentOrNonreferential,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PronounFeatures {
    pub person: Person,
    pub numbers: Vec<Number>,
    pub cases: Vec<Case>,
    pub reference: ReferenceRule,
}
