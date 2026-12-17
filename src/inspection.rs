//! Inspect independent layers of knowledge about each source word occurrence.
use crate::lexical::{classify, LexemeKind};
use crate::lexicon::WordClass;
use crate::tree::{Node, NodeKind};
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResolvedRole { Subject, Object, ModalAuxiliary, BaseVerb, Class(WordClass) }

fn word(node: &Node, source: &str, role: Option<ResolvedRole>,
        out: &mut impl Write) -> io::Result<()> {
    let text = node.text(source);
    writeln!(out, "{text:?} [{}..{}]", node.span.start, node.span.end)?;
    let mut fields: Vec<(&str, String)> = Vec::new();
    let characters = text.chars().map(|c| format!("{c:?}: {:?}", classify(c)))
        .collect::<Vec<_>>().join(", ");
    fields.push(("Characters", characters));
    fields.push(("Lexical form", "Word".into()));
    fields.push(("Word class candidates", if node.candidates.is_empty() {
        "Unlisted".into()
    } else { format!("{:?}", node.candidates) }));
    let class = match role {
        Some(ResolvedRole::Subject | ResolvedRole::Object) => "PersonalPronoun".into(),
        Some(ResolvedRole::ModalAuxiliary) => "ModalAuxiliary".into(),
        Some(ResolvedRole::BaseVerb) => "Verb".into(),
        Some(ResolvedRole::Class(class)) => format!("{class:?}"),
        None => "Unresolved".into(),
    };
    fields.push(("Resolved word class", class));
    if let Some(features) = &node.pronoun {
        let confirmed = matches!(role, Some(ResolvedRole::Subject | ResolvedRole::Object));
        fields.push(("Pronoun reading", if confirmed { "Resolved" } else { "Candidate" }.into()));
        fields.push(("Grammatical person", format!("{:?}", features.person)));
        fields.push(("Grammatical number candidates", format!("{:?}", features.numbers)));
        fields.push(("Grammatical case candidates", format!("{:?}", features.cases)));
        if confirmed {
            fields.push(("Resolved grammatical case", if role == Some(ResolvedRole::Subject) { "Subject" } else { "Object" }.into()));
        }
        fields.push(("Reference rule", format!("{:?}", features.reference)));
    }
    fields.push(("Grammatical role", match role {
        Some(ResolvedRole::Subject) => "Subject",
        Some(ResolvedRole::Object) => "Object",
        Some(ResolvedRole::ModalAuxiliary) => "ModalAuxiliary",
        Some(ResolvedRole::BaseVerb) => "BaseVerb",
        // Matching a class slot is not proof of a syntactic function.
        Some(ResolvedRole::Class(_)) | None => "Unresolved",
    }.into()));
    fields.push(("Actual referent", if node.pronoun.is_some() {
        "Unresolved (no discourse context supplied)"
    } else { "Not assessed" }.into()));
    for (index, (label, value)) in fields.iter().enumerate() {
        let connector = if index + 1 == fields.len() { "└──" } else { "├──" };
        writeln!(out, "{connector} {label}: {value}")?;
    }
    Ok(())
}

fn visit(node: &Node, source: &str, role: Option<ResolvedRole>,
         out: &mut impl Write) -> io::Result<()> {
    let role = match node.kind {
        NodeKind::Subject => Some(ResolvedRole::Subject),
        NodeKind::Object => Some(ResolvedRole::Object),
        NodeKind::Class(class) => Some(ResolvedRole::Class(class)),
        NodeKind::ModalAuxiliary => Some(ResolvedRole::ModalAuxiliary),
        NodeKind::BaseVerb => Some(ResolvedRole::BaseVerb),
        _ => role,
    };
    if node.kind == NodeKind::Lexeme(LexemeKind::Word) {
        word(node, source, role, out)?;
        writeln!(out)?;
    } else {
        for child in &node.children {
            visit(child, source, role, out)?;
        }
    }
    Ok(())
}

/// Render one debug record per word occurrence, using the existing tree.
/// No grammatical role is guessed for unresolved regions.
pub fn write_inspection(root: &Node, source: &str, out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "Word inspection (UTF-8 byte ranges; candidates are not resolved roles)")?;
    visit(root, source, None, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::analyze;

    fn view(text: &str) -> String {
        let mut bytes = vec![];
        write_inspection(&analyze(text), text, &mut bytes).unwrap();
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn resolved_pronoun_preserves_unresolved_referent() {
        let result = view("I can help.");
        assert!(result.contains("Characters: 'I': UppercaseLetter"));
        assert!(result.contains("Grammatical person: First"));
        assert!(result.contains("Grammatical number candidates: [Singular]"));
        assert!(result.contains("Grammatical role: Subject"));
        assert!(result.contains("Reference rule: Speaker"));
        assert!(result.contains("Actual referent: Unresolved"));
        assert!(result.contains("Word class candidates: [ModalAuxiliary, Noun, Verb]"));
        assert!(result.contains("Resolved word class: ModalAuxiliary"));
    }

    #[test]
    fn unresolved_clause_preserves_candidates_without_assigning_roles() {
        let result = view("I for sure can help.");
        assert!(result.contains("Pronoun reading: Candidate"));
        assert!(result.contains("Grammatical person: First"));
        assert!(!result.contains("Grammatical role: Subject"));
        assert!(result.contains("Resolved word class: Unresolved"));
    }

    #[test]
    fn ambiguous_forms_and_unlisted_words_remain_visible() {
        let result = view("Can you help? her cann");
        assert!(result.contains("Grammatical number candidates: [Singular, Plural]"));
        assert!(result.contains("Grammatical case candidates: [Subject, Object]"));
        assert!(result.contains("Resolved grammatical case: Subject"));
        assert!(result.contains("Word class candidates: [PersonalPronoun, Determiner]"));
        assert!(result.contains("Word class candidates: Unlisted"));
    }
}
