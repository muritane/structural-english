//! A source-preserving concrete syntax tree with optional grammatical roles.
//! Candidate boundaries are deliberately limited, not a general sentence splitter.

use crate::grammar::{matching_clauses, Role};
use crate::lexical::{classify, lex, CharacterKind, Lexeme, LexemeKind};
use crate::terminated_word_indices;
use crate::lexicon::WordClass;
use crate::model::Model;
use crate::morphology::PronounFeatures;
use std::io::{self, Write};
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Text,
    Unresolved,
    TerminatedWordSequence,
    Production,
    Subject,
    Object,
    Class(WordClass),
    PersonalPronoun,
    ModalAuxiliary,
    BaseVerb,
    Lexeme(LexemeKind),
    Character(CharacterKind),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeKind,
    pub span: Range<usize>,
    pub children: Vec<Node>,
    /// Possible word classes in the inventory; not contextual assignments.
    pub candidates: Vec<WordClass>,
    pub pronoun: Option<PronounFeatures>,
    /// A unique production name, or all competing production names on an unresolved node.
    pub rule_candidates: Vec<String>,
}

impl Node {
    fn new(kind: NodeKind, span: Range<usize>, children: Vec<Node>) -> Self {
        Self { kind, span, children, candidates: vec![], pronoun: None, rule_candidates: vec![] }
    }

    fn wrap(self, kind: NodeKind) -> Self {
        let span = self.span.clone();
        Self::new(kind, span, vec![self])
    }

    pub fn text<'a>(&self, source: &'a str) -> &'a str {
        &source[self.span.clone()]
    }
}

fn lexical_node(token: &Lexeme<'_>, model: &Model) -> Node {
    let children = token.text.char_indices().map(|(offset, c)| {
        let start = token.start + offset;
        Node::new(NodeKind::Character(classify(c)), start..start + c.len_utf8(), vec![])
    }).collect();
    let mut node = Node::new(NodeKind::Lexeme(token.kind), token.start..token.end(), children);
    if token.kind == LexemeKind::Word {
        if let Some(entry) = model.lookup(token.text) {
            node.candidates = entry.classes.clone();
            node.pronoun = entry.pronoun.clone();
        }
    }
    node
}

fn segment(tokens: &[Lexeme<'_>], model: &Model) -> Node {
    let span = tokens[0].start..tokens[tokens.len() - 1].end();
    let mut children: Vec<_> = tokens.iter().map(|token| lexical_node(token, model)).collect();
    if terminated_word_indices(tokens).is_none() {
        return Node::new(NodeKind::Unresolved, span, children);
    }
    let mut clauses = matching_clauses(tokens, model);
    if clauses.len() == 1 {
        let clause = clauses.pop().unwrap();
        for (index, role) in clause.roles {
            // Replace the lexical node with a wrapper, retaining the original.
            let node = std::mem::replace(&mut children[index],
                Node::new(NodeKind::Unresolved, 0..0, vec![]));
            children[index] = match role {
                Role::SubjectPronoun => node.wrap(NodeKind::PersonalPronoun).wrap(NodeKind::Subject),
                Role::ModalAuxiliary => node.wrap(NodeKind::ModalAuxiliary),
                Role::BaseVerb => node.wrap(NodeKind::BaseVerb),
                Role::ObjectPronoun => node.wrap(NodeKind::PersonalPronoun).wrap(NodeKind::Object),
                other => node.wrap(NodeKind::Class(other.class())),
            };
        }
        let mut production = Node::new(NodeKind::Production, span.clone(), children);
        production.rule_candidates.push(clause.name);
        children = vec![production];
    } else {
        let mut unresolved = Node::new(NodeKind::Unresolved, span.clone(), children);
        unresolved.rule_candidates = clauses.into_iter().map(|clause| clause.name).collect();
        children = vec![unresolved];
    }
    Node::new(NodeKind::TerminatedWordSequence, span, children)
}

fn whitespace(token: &Lexeme<'_>) -> bool {
    matches!(token.kind, LexemeKind::HorizontalSpace | LexemeKind::LineBreak)
}

/// Decompose any UTF-8 input without dropping source bytes.
/// A candidate ends at '.', '?' or '!' followed by whitespace or EOF.
/// These are provisional surface boundaries, not guaranteed sentences.
/// Whitespace between candidates is preserved at the Text level.
pub fn analyze(source: &str) -> Node {
    analyze_with(source, Model::bundled())
}

/// Analyze with an explicitly loaded model; the returned tree owns its metadata.
pub fn analyze_with(source: &str, model: &Model) -> Node {
    let tokens = lex(source);
    let mut children = Vec::new();
    let mut start = 0;
    while start < tokens.len() {
        if whitespace(&tokens[start]) {
            children.push(lexical_node(&tokens[start], model));
            start += 1;
            continue;
        }
        let mut end = start;
        while end < tokens.len() {
            let token = &tokens[end];
            end += 1;
            if token.kind == LexemeKind::Punctuation
                && matches!(token.text, "." | "?" | "!")
                && (end == tokens.len() || whitespace(&tokens[end]))
            {
                break;
            }
        }
        children.push(segment(&tokens[start..end], model));
        start = end;
    }
    Node::new(NodeKind::Text, 0..source.len(), children)
}

pub fn label(node: &Node) -> String {
    match node.kind {
        NodeKind::Production => node.rule_candidates.first().cloned().unwrap_or_else(|| "Production".into()),
        NodeKind::Class(k) => format!("{k:?}"),
        NodeKind::Lexeme(k) => format!("{k:?}"),
        NodeKind::Character(k) => format!("{k:?}"),
        kind => format!("{kind:?}"),
    }
}

fn render(node: &Node, source: &str, out: &mut impl Write, prefix: &str,
          last: bool, root: bool) -> io::Result<()> {
    let connector = if root { "" } else if last { "└── " } else { "├── " };
    let name = label(node);
    write!(out, "{prefix}{connector}{name} [{}..{}]", node.span.start, node.span.end)?;
    if !root {
        let text = node.text(source);
        let mut chars = text.chars();
        let preview: String = chars.by_ref().take(48).collect();
        write!(out, " {preview:?}")?;
        if chars.next().is_some() { write!(out, "…")?; }
    }
    if node.kind == NodeKind::Lexeme(LexemeKind::Word) {
        if node.candidates.is_empty() {
            write!(out, " [classes: unlisted]")?;
        } else {
            write!(out, " [candidates: {:?}]", node.candidates)?;
        }
    }
    if node.kind == NodeKind::Unresolved && !node.rule_candidates.is_empty() {
        write!(out, " [competing productions: {:?}]", node.rule_candidates)?;
    }
    writeln!(out)?;
    let next_prefix = if root { String::new() } else {
        format!("{prefix}{}", if last { "    " } else { "│   " })
    };
    for (i, child) in node.children.iter().enumerate() {
        render(child, source, out, &next_prefix, i + 1 == node.children.len(), false)?;
    }
    Ok(())
}

/// Render a tree with byte ranges and escaped source excerpts.
pub fn write_tree(root: &Node, source: &str, out: &mut impl Write) -> io::Result<()> {
    render(root, source, out, "", true, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn find<'a>(node: &'a Node, kind: NodeKind) -> Option<&'a Node> {
        if node.kind == kind { Some(node) }
        else { node.children.iter().find_map(|child| find(child, kind)) }
    }

    fn check_partition(node: &Node, source: &str) {
        assert!(source.is_char_boundary(node.span.start));
        assert!(source.is_char_boundary(node.span.end));
        if !node.children.is_empty() {
            let mut next = node.span.start;
            for child in &node.children {
                assert_eq!(child.span.start, next);
                check_partition(child, source);
                next = child.span.end;
            }
            assert_eq!(next, node.span.end);
        }
    }

    #[test]
    fn subject_word_and_letter_share_a_source_span() {
        let source = "I can help.";
        let root = analyze(source);
        let subject = find(&root, NodeKind::Subject).unwrap();
        assert_eq!(subject.text(source), "I");
        assert_eq!(subject.children[0].kind, NodeKind::PersonalPronoun);
        let word = &subject.children[0].children[0];
        assert_eq!(word.kind, NodeKind::Lexeme(LexemeKind::Word));
        assert_eq!(word.children[0].kind, NodeKind::Character(CharacterKind::UppercaseLetter));
        assert_eq!(word.span, subject.span);
        check_partition(&root, source);
    }

    #[test]
    fn multiple_candidates_and_unknown_text_are_retained() {
        let source = "I can help.\nCan I help?\nI'm here. 🙂";
        let root = analyze(source);
        assert_eq!(root.children.iter().filter(|n| n.children.first().is_some_and(|c| c.kind == NodeKind::Production)).count(), 2);
        assert_eq!(find(&root, NodeKind::Production).unwrap().rule_candidates, vec!["ModalDeclarative".to_string()]);
        assert!(find(&root, NodeKind::Unresolved).is_some());
        check_partition(&root, source);
        let mut bytes = vec![];
        write_tree(&root, source, &mut bytes).unwrap();
        let view = String::from_utf8(bytes).unwrap();
        assert!(view.contains("Subject"));
        assert!(view.contains("Unresolved"));
    }

    #[test]
    fn lexical_candidates_survive_unresolved_clause() {
        let source = "I for sure can help.";
        let root = analyze(source);
        assert!(find(&root, NodeKind::Unresolved).is_some());
        assert!(find(&root, NodeKind::Subject).is_none());
        let mut bytes = vec![];
        write_tree(&root, source, &mut bytes).unwrap();
        let view = String::from_utf8(bytes).unwrap();
        assert!(view.contains("\"I\" [candidates: [PersonalPronoun]]"));
        assert!(view.contains("\"can\" [candidates: [ModalAuxiliary, Noun, Verb]]"));
        assert!(view.contains("\"help\" [candidates: [Noun, Verb]]"));
        check_partition(&root, source);
    }

    #[test]
    fn unlisted_word_is_not_discarded() {
        let source = "I cann help.";
        let root = analyze(source);
        let mut bytes = vec![];
        write_tree(&root, source, &mut bytes).unwrap();
        let view = String::from_utf8(bytes).unwrap();
        assert!(view.contains("\"cann\" [classes: unlisted]"));
        check_partition(&root, source);
    }

    #[test]
    fn loaded_models_annotate_tree_without_global_mutation() {
        let config = format!("{}\n[[words]]\nforms = 'fish'\nclasses = ['Noun', 'Verb']\nbase_verb = true\n", crate::model::BUNDLED);
        let model = Model::from_toml(&config).unwrap();
        let source = "I can fish.";
        let default = analyze(source);
        let extended = analyze_with(source, &model);
        assert!(find(&default, NodeKind::Unresolved).is_some());
        assert!(find(&extended, NodeKind::Production).is_some());
        check_partition(&extended, source);
    }

    #[test]
    fn competing_rules_do_not_assign_roles() {
        let config = format!("{}\n[[rules]]\nname = 'Alternative'\nterminator = '.'\nslots = ['SubjectPronoun', 'ModalAuxiliary', 'BaseVerb']\n", crate::model::BUNDLED);
        let model = Model::from_toml(&config).unwrap();
        let root = analyze_with("I can help.", &model);
        let unresolved = find(&root, NodeKind::Unresolved).unwrap();
        assert_eq!(unresolved.rule_candidates.len(), 2);
        assert!(find(&root, NodeKind::Subject).is_none());
    }

    #[test]
    fn empty_input_and_non_sentence_are_preserved() {
        let root = analyze("");
        assert_eq!(root.span, 0..0);
        assert!(root.children.is_empty());
        let root = analyze("é🙂");
        assert_eq!(root.children[0].kind, NodeKind::Unresolved);
        check_partition(&root, "é🙂");
    }
}
