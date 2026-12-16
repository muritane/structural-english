//! A deliberately narrow clause grammar grounded in elementary English.
use crate::{lexical::Lexeme, lexicon::{lookup, WordClass}, terminated_word_indices};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClauseKind {
    ModalDeclarative,
    ModalInterrogative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    SubjectPronoun,
    ModalAuxiliary,
    BaseVerb,
}

/// Indices are in the complete lexeme sequence, including whitespace.
#[derive(Debug, PartialEq, Eq)]
pub struct Clause {
    pub kind: ClauseKind,
    pub roles: [(usize, Role); 3],
}

fn subject_form(text: &str) -> bool {
    lookup(text).is_some_and(|entry| entry.subject_pronoun)
}

fn modal_form(text: &str) -> bool {
    lookup(text).is_some_and(|entry| entry.classes.contains(&WordClass::ModalAuxiliary))
}

fn base_form(text: &str) -> bool {
    lookup(text).is_some_and(|entry| entry.base_verb)
}

/// Recognize a complete pronoun-modal-base-verb clause or its inversion.
/// Input must already satisfy the terminated word-sequence production.
/// The grammar checks no capitalization, truth, modality sense or discourse.
pub fn recognize_modal_clause(tokens: &[Lexeme<'_>]) -> Option<Clause> {
    let (indices, terminator) = terminated_word_indices(tokens)?;
    let [a, b, c] = indices.as_slice() else { return None; };
    let (first, second, third) = (tokens[*a].text, tokens[*b].text, tokens[*c].text);
    if !base_form(third) {
        return None;
    }
    let (kind, first_role, second_role) = match terminator {
        '.' if subject_form(first) && modal_form(second) =>
            (ClauseKind::ModalDeclarative, Role::SubjectPronoun, Role::ModalAuxiliary),
        '?' if modal_form(first) && subject_form(second) =>
            (ClauseKind::ModalInterrogative, Role::ModalAuxiliary, Role::SubjectPronoun),
        _ => return None,
    };
    Some(Clause {
        kind,
        roles: [(*a, first_role), (*b, second_role), (*c, Role::BaseVerb)],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexical::lex;

    #[test]
    fn british_council_question_forms() {
        let statement = recognize_modal_clause(&lex("I can help.")).unwrap();
        let question = recognize_modal_clause(&lex("Can I help?")).unwrap();
        assert_eq!(statement.kind, ClauseKind::ModalDeclarative);
        assert_eq!(question.kind, ClauseKind::ModalInterrogative);
        assert_eq!(statement.roles[0], (0, Role::SubjectPronoun));
        assert_eq!(question.roles[1], (2, Role::SubjectPronoun));
    }

    #[test]
    fn reuses_classes_not_one_sentence() {
        for text in ["We must go.", "Should she wait?", "They will work."] {
            assert!(recognize_modal_clause(&lex(text)).is_some());
        }
        for text in ["I can fish.", "Can I 42?", "I can helps.", "I can help?",
                     "The can.", "I can help you.", "Help I can?"] {
            assert!(recognize_modal_clause(&lex(text)).is_none(), "{text:?}");
        }
    }
}
