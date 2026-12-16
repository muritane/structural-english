//! Explicit lexical rules for the initial written-English subset.
//! UTF-8 decoding is supplied by Rust's str/char, not reimplemented here.

/// Classes of Unicode scalar values under the current lexical rules.
/// These are operational definitions, not an exhaustive taxonomy of English.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterKind {
    UppercaseLetter,
    LowercaseLetter,
    Digit,
    HorizontalSpace,
    LineBreak,
    Punctuation,
    Other,
}

/// Classify exactly one Unicode scalar value.
/// All letter and digit ranges are ASCII in this checkpoint.
pub fn classify(c: char) -> CharacterKind {
    use CharacterKind::*;
    match c {
        'A'..='Z' => UppercaseLetter,
        'a'..='z' => LowercaseLetter,
        '0'..='9' => Digit,
        ' ' | '\t' => HorizontalSpace,
        '\r' | '\n' => LineBreak,
        '.' | ',' | ':' | ';' | '!' | '?' | '\'' | '"' | '(' | ')' | '[' | ']'
        | '-' | '–' | '—' | '…' | '‘' | '’' | '“' | '”' => Punctuation,
        _ => Other,
    }
}

/// Lexical productions, not semantic categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LexemeKind {
    Word,
    Digits,
    HorizontalSpace,
    LineBreak,
    Punctuation,
    Other,
}

/// A borrowed, unnormalized slice of the source at a UTF-8 byte offset.
#[derive(Debug, PartialEq, Eq)]
pub struct Lexeme<'a> {
    pub kind: LexemeKind,
    pub text: &'a str,
    pub start: usize,
}

impl Lexeme<'_> {
    pub fn end(&self) -> usize {
        self.start + self.text.len()
    }
}

fn lexeme_kind(c: char) -> LexemeKind {
    match classify(c) {
        CharacterKind::UppercaseLetter | CharacterKind::LowercaseLetter => LexemeKind::Word,
        CharacterKind::Digit => LexemeKind::Digits,
        CharacterKind::HorizontalSpace => LexemeKind::HorizontalSpace,
        CharacterKind::LineBreak => LexemeKind::LineBreak,
        CharacterKind::Punctuation => LexemeKind::Punctuation,
        CharacterKind::Other => LexemeKind::Other,
    }
}

/// Words, digits and horizontal whitespace are maximal runs of their
/// respective character classes. All other lexemes contain one scalar.
/// No characters are skipped, normalized or interpreted.
pub fn lex(source: &str) -> Vec<Lexeme<'_>> {
    let mut tokens: Vec<Lexeme<'_>> = Vec::new();
    for (start, c) in source.char_indices() {
        let kind = lexeme_kind(c);
        let end = start + c.len_utf8();
        let grouped = matches!(
            kind,
            LexemeKind::Word | LexemeKind::Digits | LexemeKind::HorizontalSpace
        );
        if grouped {
            if let Some(last) = tokens.last_mut() {
                if last.kind == kind {
                    last.text = &source[last.start..end];
                    continue;
                }
            }
        }
        tokens.push(Lexeme {
            kind,
            text: &source[start..end],
            start,
        });
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defines_character_classes() {
        for c in 'A'..='Z' {
            assert_eq!(classify(c), CharacterKind::UppercaseLetter);
        }
        for c in 'a'..='z' {
            assert_eq!(classify(c), CharacterKind::LowercaseLetter);
        }
        for c in '0'..='9' {
            assert_eq!(classify(c), CharacterKind::Digit);
        }
        assert_eq!(classify(' '), CharacterKind::HorizontalSpace);
        assert_eq!(classify('\t'), CharacterKind::HorizontalSpace);
        assert_eq!(classify('\r'), CharacterKind::LineBreak);
        assert_eq!(classify('\n'), CharacterKind::LineBreak);
        assert_eq!(classify('.'), CharacterKind::Punctuation);
        assert_eq!(classify('’'), CharacterKind::Punctuation);
        assert_eq!(classify('é'), CharacterKind::Other);
        assert_eq!(classify('🙂'), CharacterKind::Other);
    }

    #[test]
    fn composes_letters_into_word_forms() {
        for form in ["d", "do", "dog", "dogs", "Dogs", "DOGS"] {
            let tokens = lex(form);
            assert_eq!(tokens.len(), 1);
            assert_eq!(tokens[0].kind, LexemeKind::Word);
            assert_eq!(tokens[0].text, form);
        }
    }

    #[test]
    fn recognizes_word_and_separator_boundaries() {
        use LexemeKind::*;
        let tokens = lex("Dogs can bark.");
        let actual: Vec<_> = tokens.iter().map(|t| (t.kind, t.text)).collect();
        assert_eq!(actual, [
            (Word, "Dogs"), (HorizontalSpace, " "), (Word, "can"),
            (HorizontalSpace, " "), (Word, "bark"), (Punctuation, "."),
        ]);
    }

    #[test]
    fn preserves_every_byte_and_offset() {
        let source = "  Dogs\tcan bark.\r\n“é🙂” 42";
        let tokens = lex(source);
        let mut next = 0;
        for token in &tokens {
            assert_eq!(token.start, next);
            assert_eq!(&source[token.start..token.end()], token.text);
            next = token.end();
        }
        assert_eq!(next, source.len());
        assert_eq!(tokens.iter().map(|t| t.text).collect::<String>(), source);
        assert!(lex("").is_empty());
    }

    #[test]
    fn does_not_invent_word_rules() {
        use LexemeKind::*;
        let tokens = lex("can't A42");
        let actual: Vec<_> = tokens.iter().map(|t| (t.kind, t.text)).collect();
        assert_eq!(actual, [
            (Word, "can"), (Punctuation, "'"), (Word, "t"),
            (HorizontalSpace, " "), (Word, "A"), (Digits, "42"),
        ]);
    }
}
