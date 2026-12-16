//! Versioned grammatical inventory, independent of sentence recognition.
//! Entries are positive evidence of supported possibilities, not exhaustive
//! dictionary entries. Missing entries do not imply incorrect English.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordClass {
    PersonalPronoun,
    ModalAuxiliary,
    Noun,
    Verb,
    Adjective,
    Adverb,
    Determiner,
    Preposition,
    Conjunction,
    Particle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub form: &'static str,
    pub classes: &'static [WordClass],
    pub subject_pronoun: bool,
    pub base_verb: bool,
}

use WordClass::*;

const fn entry(form: &'static str, classes: &'static [WordClass],
               subject_pronoun: bool, base_verb: bool) -> Entry {
    Entry { form, classes, subject_pronoun, base_verb }
}

/// A small explicitly maintained starter inventory. Not a complete dictionary.
/// Flags represent admitted morphological forms, not roles of occurrences.
pub static ENTRIES: &[Entry] = &[
    entry("I", &[PersonalPronoun], true, false),
    entry("you", &[PersonalPronoun], true, false),
    entry("he", &[PersonalPronoun], true, false),
    entry("she", &[PersonalPronoun], true, false),
    entry("it", &[PersonalPronoun], true, false),
    entry("we", &[PersonalPronoun], true, false),
    entry("they", &[PersonalPronoun], true, false),
    entry("me", &[PersonalPronoun], false, false),
    entry("him", &[PersonalPronoun], false, false),
    entry("her", &[PersonalPronoun, Determiner], false, false),
    entry("us", &[PersonalPronoun], false, false),
    entry("them", &[PersonalPronoun], false, false),
    entry("can", &[ModalAuxiliary, Noun, Verb], false, true),
    entry("could", &[ModalAuxiliary], false, false),
    entry("may", &[ModalAuxiliary], false, false),
    entry("might", &[ModalAuxiliary, Noun], false, false),
    entry("must", &[ModalAuxiliary, Noun], false, false),
    entry("shall", &[ModalAuxiliary], false, false),
    entry("should", &[ModalAuxiliary], false, false),
    entry("will", &[ModalAuxiliary, Noun, Verb], false, true),
    entry("would", &[ModalAuxiliary], false, false),
    entry("help", &[Noun, Verb], false, true),
    entry("swim", &[Noun, Verb], false, true),
    entry("go", &[Noun, Verb], false, true),
    entry("come", &[Verb], false, true),
    entry("wait", &[Noun, Verb], false, true),
    entry("work", &[Noun, Verb], false, true),
    entry("sleep", &[Noun, Verb], false, true),
    entry("speak", &[Verb], false, true),
    entry("read", &[Noun, Verb], false, true),
    entry("write", &[Verb], false, true),
    entry("run", &[Noun, Verb], false, true),
    entry("helps", &[Verb], false, false),
    entry("for", &[Preposition, Conjunction], false, false),
    entry("sure", &[Adjective, Adverb], false, false),
    entry("the", &[Determiner], false, false),
    entry("a", &[Determiner], false, false),
    entry("an", &[Determiner], false, false),
    entry("and", &[Conjunction], false, false),
    entry("or", &[Conjunction], false, false),
    entry("not", &[Particle, Adverb], false, false),
    entry("book", &[Noun, Verb], false, true),
    entry("student", &[Noun], false, false),
];

/// ASCII-case-insensitive lookup, without changing source spelling.
pub fn lookup(form: &str) -> Option<&'static Entry> {
    ENTRIES.iter().find(|entry| entry.form.eq_ignore_ascii_case(form))
}

pub fn candidates(form: &str) -> &'static [WordClass] {
    lookup(form).map_or(&[], |entry| entry.classes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambiguous_forms_keep_all_supported_classes() {
        assert_eq!(candidates("can"), &[ModalAuxiliary, Noun, Verb]);
        assert_eq!(candidates("help"), &[Noun, Verb]);
        assert_eq!(candidates("I"), &[PersonalPronoun]);
        assert_eq!(candidates("her"), &[PersonalPronoun, Determiner]);
        assert!(candidates("cann").is_empty());
    }

    #[test]
    fn inventories_are_consistent() {
        for (i, entry) in ENTRIES.iter().enumerate() {
            assert!(!entry.classes.is_empty());
            assert_eq!(lookup(entry.form), Some(entry));
            assert!(!ENTRIES[..i].iter().any(|e| e.form.eq_ignore_ascii_case(entry.form)));
            assert!(!entry.subject_pronoun || entry.classes.contains(&PersonalPronoun));
            assert!(!entry.base_verb || entry.classes.contains(&Verb));
        }
    }

    #[test]
    fn class_and_form_are_distinct() {
        assert!(lookup("I").unwrap().subject_pronoun);
        assert!(!lookup("me").unwrap().subject_pronoun);
        assert!(lookup("help").unwrap().base_verb);
        assert!(!lookup("helps").unwrap().base_verb);
        assert_eq!(candidates("CAN"), candidates("can"));
    }
}
