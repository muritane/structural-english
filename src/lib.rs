//! First checkpoint: recognize one recurring English surface construction.
//!
//! Recognition is not interpretation. The slots are borrowed source text,
//! not resolved entities, types, capabilities or claims.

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
    let body = source.strip_suffix('.')?;
    let mut parts = body
        .split(|c| c == ' ' || c == '\t')
        .filter(|part| !part.is_empty());

    let before_can = parts.next()?;
    if parts.next()? != "can" {
        return None;
    }
    let after_can = parts.next()?;
    if parts.next().is_some() || !word(before_can) || !word(after_can) {
        return None;
    }

    Some(CanConstruction {
        source,
        before_can,
        after_can,
    })
}

fn word(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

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
