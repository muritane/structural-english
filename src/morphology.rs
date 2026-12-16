//! Grammatical features of the currently supported personal pronoun forms.
//! These are form-level possibilities, not assertions about real referents.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Person { First, Second, Third }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number { Singular, Plural }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case { Subject, Object }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceRule {
    Speaker,
    SpeakerGroup,
    Addressee,
    ContextDependent,
    ContextDependentOrNonreferential,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PronounFeatures {
    pub person: Person,
    pub numbers: &'static [Number],
    pub cases: &'static [Case],
    pub reference: ReferenceRule,
}

use Case::{Object, Subject};
use Number::{Plural, Singular};
use Person::{First, Second, Third};
use ReferenceRule::*;

const fn features(person: Person, numbers: &'static [Number], cases: &'static [Case],
                  reference: ReferenceRule) -> PronounFeatures {
    PronounFeatures { person, numbers, cases, reference }
}

/// Personal-pronoun readings only. Other readings of the same word form
/// (such as determiner "her") remain in the lexical inventory.
pub fn personal_pronoun(form: &str) -> Option<PronounFeatures> {
    Some(match form.to_ascii_lowercase().as_str() {
        "i" => features(First, &[Singular], &[Subject], Speaker),
        "me" => features(First, &[Singular], &[Object], Speaker),
        "we" => features(First, &[Plural], &[Subject], SpeakerGroup),
        "us" => features(First, &[Plural], &[Object], SpeakerGroup),
        "you" => features(Second, &[Singular, Plural], &[Subject, Object], Addressee),
        "he" | "she" => features(Third, &[Singular], &[Subject], ContextDependent),
        "him" | "her" => features(Third, &[Singular], &[Object], ContextDependent),
        "it" => features(Third, &[Singular], &[Subject, Object], ContextDependentOrNonreferential),
        "they" => features(Third, &[Singular, Plural], &[Subject], ContextDependent),
        "them" => features(Third, &[Singular, Plural], &[Object], ContextDependent),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::{ENTRIES, WordClass};

    #[test]
    fn features_cover_inventory_and_agree_with_subject_flag() {
        for entry in ENTRIES {
            let features = personal_pronoun(entry.form);
            assert_eq!(features.is_some(), entry.classes.contains(&WordClass::PersonalPronoun));
            if let Some(f) = features {
                assert_eq!(f.cases.contains(&Subject), entry.subject_pronoun);
            }
        }
    }

    #[test]
    fn first_person_and_ambiguous_forms() {
        let i = personal_pronoun("I").unwrap();
        assert_eq!(i.person, First);
        assert_eq!(i.numbers, &[Singular]);
        assert_eq!(i.reference, Speaker);
        let you = personal_pronoun("you").unwrap();
        assert_eq!(you.numbers, &[Singular, Plural]);
        assert_eq!(you.cases, &[Subject, Object]);
        assert_eq!(personal_pronoun("they").unwrap().numbers, &[Singular, Plural]);
        assert_eq!(personal_pronoun("it").unwrap().reference, ContextDependentOrNonreferential);
        assert!(personal_pronoun("help").is_none());
    }
}
