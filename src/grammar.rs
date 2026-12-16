//! A deliberately narrow clause grammar grounded in elementary English.
use crate::lexical::{Lexeme, LexemeKind};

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

fn contains(forms: &[&str], text: &str) -> bool {
    forms.iter().any(|form| form.eq_ignore_ascii_case(text))
}

pub const SUBJECT_PRONOUNS: &[&str] = &["I", "you", "he", "she", "it", "we", "they"];
pub const MODALS: &[&str] = &[
    "can", "could", "may", "might", "must", "shall", "should", "will", "would",
];
// Initial finite base-form vocabulary, not a general English dictionary.
pub const BASE_VERBS: &[&str] = &[
    "help", "swim", "go", "come", "wait", "work", "sleep", "speak", "read", "write", "run",
];

/// Recognize a complete pronoun-modal-base-verb clause or its inversion.
/// Input must already satisfy the terminated word-sequence production.
/// The grammar checks no capitalization, truth, modality sense or discourse.
pub fn recognize_modal_clause(tokens: &[Lexeme<'_>]) -> Option<Clause> {
    let (last, body) = tokens.split_last()?;
    let mut words = Vec::new();
    let mut separated = true;
    for (index, token) in body.iter().enumerate() {
        match token.kind {
            LexemeKind::HorizontalSpace => separated = true,
            LexemeKind::Word if separated => {
                words.push((index, token.text));
                separated = false;
            }
            _ => return None,
        }
    }
    let [(a, first), (b, second), (c, third)] = words.as_slice() else {
        return None;
    };
    if last.kind != LexemeKind::Punctuation || !contains(BASE_VERBS, third) {
        return None;
    }
    let (kind, first_role, second_role) = match last.text {
        "." if contains(SUBJECT_PRONOUNS, first) && contains(MODALS, second) =>
            (ClauseKind::ModalDeclarative, Role::SubjectPronoun, Role::ModalAuxiliary),
        "?" if contains(MODALS, first) && contains(SUBJECT_PRONOUNS, second) =>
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
