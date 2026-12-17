//! Match configured sequences of reusable typed constraints.
use crate::{lexical::Lexeme, lexicon::{Entry, WordClass}, model::Model,
            morphology::Case, terminated_word_indices};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Role {
    SubjectPronoun, ObjectPronoun, ModalAuxiliary, BaseVerb,
    Noun, Adjective, Adverb, Determiner, Preposition, Conjunction, Particle,
}

impl Role {
    pub fn class(self) -> WordClass {
        match self {
            Self::SubjectPronoun | Self::ObjectPronoun => WordClass::PersonalPronoun,
            Self::BaseVerb => WordClass::Verb,
            Self::ModalAuxiliary => WordClass::ModalAuxiliary,
            Self::Noun => WordClass::Noun,
            Self::Adjective => WordClass::Adjective,
            Self::Adverb => WordClass::Adverb,
            Self::Determiner => WordClass::Determiner,
            Self::Preposition => WordClass::Preposition,
            Self::Conjunction => WordClass::Conjunction,
            Self::Particle => WordClass::Particle,
        }
    }

    pub fn matches(self, entry: &Entry) -> bool {
        if !entry.classes.contains(&self.class()) { return false; }
        match self {
            Self::SubjectPronoun => entry.pronoun.as_ref().is_some_and(|p| p.cases.contains(&Case::Subject)),
            Self::ObjectPronoun => entry.pronoun.as_ref().is_some_and(|p| p.cases.contains(&Case::Object)),
            Self::BaseVerb => entry.base_verb,
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub name: String,
    pub terminator: char,
    pub slots: Vec<Role>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Clause {
    pub name: String,
    pub roles: Vec<(usize, Role)>,
}

/// Return all matching productions, rather than choosing an ambiguous one.
pub fn matching_clauses(tokens: &[Lexeme<'_>], model: &Model) -> Vec<Clause> {
    let Some((indices, terminator)) = terminated_word_indices(tokens) else { return vec![]; };
    model.rules().iter().filter_map(|rule| {
        if rule.terminator != terminator || rule.slots.len() != indices.len() { return None; }
        let roles: Vec<_> = indices.iter().copied().zip(rule.slots.iter().copied()).collect();
        if roles.iter().all(|(i, role)| model.lookup(tokens[*i].text).is_some_and(|entry| role.matches(entry))) {
            Some(Clause { name: rule.name.clone(), roles })
        } else { None }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lexical::lex, model::BUNDLED};

    #[test]
    fn original_grammar_is_preserved() {
        let model = Model::bundled();
        for (text, rule) in [("I can help.", "ModalDeclarative"), ("Can I help?", "ModalInterrogative"),
                             ("We must go.", "ModalDeclarative"), ("Should she wait?", "ModalInterrogative")] {
            let matches = matching_clauses(&lex(text), model);
            assert_eq!(matches.len(), 1);
            assert_eq!(matches[0].name, rule);
        }
        for text in ["I cann help.", "I you can help.", "I for sure can help.", "I can fish.", "I can helps."] {
            assert!(matching_clauses(&lex(text), model).is_empty());
        }
    }

    #[test]
    fn runtime_extension_without_rust_changes() {
        let data = format!("{BUNDLED}\n[[words]]\nforms = 'fish'\nclasses = ['Noun', 'Verb']\nbase_verb = true\n\n[[rules]]\nname = 'ModalWithObject'\nterminator = '.'\nslots = ['SubjectPronoun', 'ModalAuxiliary', 'BaseVerb', 'ObjectPronoun']\n");
        let model = Model::from_toml(&data).unwrap();
        assert_eq!(matching_clauses(&lex("I can fish."), &model).len(), 1);
        assert_eq!(matching_clauses(&lex("I can help you."), &model)[0].name, "ModalWithObject");
        assert!(matching_clauses(&lex("I can help he."), &model).is_empty());
    }

    #[test]
    fn overlapping_rules_are_visible() {
        let data = format!("{BUNDLED}\n[[rules]]\nname = 'Alternative'\nterminator = '.'\nslots = ['SubjectPronoun', 'ModalAuxiliary', 'BaseVerb']\n");
        let model = Model::from_toml(&data).unwrap();
        assert_eq!(matching_clauses(&lex("I can help."), &model).len(), 2);
    }
}
