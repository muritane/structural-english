//! Structural recognition builds on explicit lexical productions.
//! Neither lexical recognition nor syntactic recognition establishes meaning.

pub mod lexical;
use lexical::{lex, LexemeKind};

/// A surface production only, not a grammatical sentence analysis.
/// One or more lexical words, separated by horizontal space, followed by
/// one of '.', '?' or '!'. Optional horizontal padding before the first
/// word and before the terminator is admitted. No trailing input is admitted.
#[derive(Debug, PartialEq, Eq)]
pub struct TerminatedWordSequence<'a> {
    pub source: &'a str,
    pub words: Vec<&'a str>,
    pub terminator: char,
}

/// Recognize the complete input against the documented sentence form.
/// Abbreviations, decimals, quotations, multi-sentence text, line breaks,
/// contractions and other forms are outside this initial production.
pub fn recognize_terminated_words(source: &str) -> Option<TerminatedWordSequence<'_>> {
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
    Some(TerminatedWordSequence { source, words, terminator })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_sequence_from_a1_a2_question_forms() {
        // British Council, Question forms: affirmative/question pair.
        let statement = recognize_terminated_words("I can help.").unwrap();
        let question = recognize_terminated_words("Can I help?").unwrap();
        assert_eq!(statement.words, vec!["I", "can", "help"]);
        assert_eq!(statement.terminator, '.');
        assert_eq!(question.words, vec!["Can", "I", "help"]);
        assert_eq!(question.terminator, '?');
    }

    #[test]
    fn surface_acceptance_is_not_grammatical_acceptance() {
        // Deliberately malformed order, derived from the same words.
        assert!(recognize_terminated_words("Help I can?").is_some());
    }

    #[test]
    fn unsupported_surface_forms() {
        // First example: British Council, Present simple: 'to be'.
        for text in ["I'm a student.", ".", "", "Word", "Word..",
                     "Word. Word.", "One, two.", "Word42.",
                     "Word. ", "One\ntwo.", "“Word.”"] {
            assert!(recognize_terminated_words(text).is_none(), "{text:?}");
        }
    }
}
