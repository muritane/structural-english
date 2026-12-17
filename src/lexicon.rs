//! Shared types for word-class candidates, not a hardcoded inventory.
use crate::morphology::PronounFeatures;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum WordClass {
    PersonalPronoun, ModalAuxiliary, Noun, Verb, Adjective, Adverb,
    Determiner, Preposition, Conjunction, Particle,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Entry {
    pub classes: Vec<WordClass>,
    pub pronoun: Option<PronounFeatures>,
    pub base_verb: bool,
}
