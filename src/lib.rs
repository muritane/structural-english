//! Structural recognition builds on explicit lexical productions.
//! Neither lexical recognition nor syntactic recognition establishes meaning.

pub mod lexical;
use lexical::{lex, LexemeKind};

/// A limited syntactic form, not a definition of every English sentence.
/// One or more lexical words, separated by horizontal space, followed by
/// one of '.', '?' or '!'. Optional horizontal padding before the first
/// word and before the terminator is admitted. No trailing input is admitted.
#[derive(Debug, PartialEq, Eq)]
pub struct SimpleSentence<'a> {
    pub source: &'a str,
    pub words: Vec<&'a str>,
    pub terminator: char,
}

/// Recognize the complete input against the documented sentence form.
/// Abbreviations, decimals, quotations, multi-sentence text, line breaks,
/// contractions and other forms are outside this initial production.
pub fn recognize_simple_sentence(source: &str) -> Option<SimpleSentence<'_>> {
    let tokens = lex(source);
    let (last, body) = tokens.split_last()?;
    if last.kind != LexemeKind::Punctuation {
        return None;
    }
    let terminator = match last.text {
        "." => '.',
        "?" => '?',
        "!" => '!',
        _ => return None,
    };
    let mut words = Vec::new();
    let mut separated = true;
    for token in body {
        match token.kind {
            LexemeKind::HorizontalSpace => separated = true,
            LexemeKind::Word if separated => {
                words.push(token.text);
                separated = false;
            }
            _ => return None,
        }
    }
    if words.is_empty() {
        return None;
    }
    Some(SimpleSentence { source, words, terminator })
}

/// A match of the surface pattern `X can Y.`.
#[derive(Debug, PartialEq, Eq)]
pub struct CanConstruction<'a> {
    pub source: &'a str,
    pub before_can: &'a str,
    pub after_can: &'a str,
}

/// Recognize the currently admitted subset of `X can Y.`.
///
/// X and Y are nonempty ASCII alphabetic words. The delimiter is a literal
/// lowercase "can", separated by one or more spaces or tabs. Horizontal
/// padding before the first word and before the period is permitted.
/// The period must be the final character. Other inputs are unsupported,
/// not necessarily ungrammatical English.
///
/// The original input and both slots are retained without normalization.
///
/// ```
/// use structural_english::recognize_can;
///
/// let result = recognize_can("Dogs can bark.").unwrap();
/// assert_eq!(result.before_can, "Dogs");
/// assert_eq!(result.after_can, "bark");
/// assert_eq!(result.source, "Dogs can bark.");
/// ```
pub fn recognize_can(source: &str) -> Option<CanConstruction<'_>> {
    let sentence = recognize_simple_sentence(source)?;
    if sentence.terminator != '.' {
        return None;
    }
    match sentence.words.as_slice() {
        [before_can, "can", after_can] => Some(CanConstruction {
            source,
            before_can: *before_can,
            after_can: *after_can,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_initial_sentence_production() {
        for (text, expected) in [("Dog.", '.'), ("Dogs can bark?", '?'), ("Go!", '!')] {
            let sentence = recognize_simple_sentence(text).unwrap();
            assert_eq!(sentence.terminator, expected);
            assert_eq!(sentence.source, text);
        }
        let sentence = recognize_simple_sentence(" Dogs  can bark .").unwrap();
        assert_eq!(sentence.words, vec!["Dogs", "can", "bark"]);
        for text in [".", "", "Dog", "Dog..", "Dog. Cat.", "Dogs, cats.",
                     "Can't.", "Dog42.", "Dog. ", "Dog\ncan bark.", "“Dog.”"] {
            assert!(recognize_simple_sentence(text).is_none(), "{text:?}");
        }
    }

    #[test]
    fn recognizes_existing_discussion_example() {
        let parsed = recognize_can("Dogs can bark.").unwrap();
        assert_eq!(parsed.before_can, "Dogs");
        assert_eq!(parsed.after_can, "bark");
    }

    #[test]
    fn same_construction_different_slots() {
        let parsed = recognize_can("Cats can meow.").unwrap();
        assert_eq!(parsed.before_can, "Cats");
        assert_eq!(parsed.after_can, "meow");
    }

    #[test]
    fn admitted_spacing_does_not_change_slots() {
        let source = " Dogs\tcan  bark .";
        let parsed = recognize_can(source).unwrap();
        assert_eq!(parsed.before_can, "Dogs");
        assert_eq!(parsed.after_can, "bark");
        assert_eq!(parsed.source, source);
    }

    #[test]
    fn does_not_guess_at_unsupported_forms() {
        for text in [
            "",
            "Dogs can bark",
            "Can dogs bark?",
            "Dogs bark can.",
            "A dog can bark.",
            "Dogs cannot bark.",
            "Dogs can bark loudly.",
            "Dogs can\nbark.",
            "Dogs can bark. Cats can meow.",
            "Dogs can :).",
        ] {
            assert!(recognize_can(text).is_none(), "{text:?}");
        }
    }

    #[test]
    fn does_not_validate_meaning_or_truth() {
        let parsed = recognize_can("Stones can bark.").unwrap();
        assert_eq!(parsed.before_can, "Stones");
    }
}
