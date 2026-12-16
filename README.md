# Structural English

**Incremental recognition of existing English structures and their correspondence with Rust.**

The project begins with English that people already use. It does not require authors to learn a new grammar disguised as English, nor does it attempt to understand or compile unrestricted English from the beginning.

A grammar is a reusable system of constraints over variation. Rust already demonstrates how keywords, delimiters, positions and parameterized productions reduce the work required to recognize new expressions. We investigate corresponding structures that already occur in English.

## Development approach

Learn incrementally, beginning with basic recurring expressions rather than sophisticated technical documents or an ambitious theory of meaning. The analogy is childhood language learning: start with limited capabilities and accumulate more through use. This is not a literal model of child language acquisition, which also involves meaning, social interaction and experience.

1. Begin with an existing expression.
2. Identify a recurring structural construction.
3. Establish which variation is admissible.
4. Implement recognition and retain the original input.
5. Check the boundary of the implementation.
6. Extend when a concrete unresolved construction warrants it.

## Current checkpoint — 0.2.0

A dependency-free Rust library now establishes explicit lexical and syntactic rules in dependency order:

```text
UTF-8 source
  -> Unicode scalar classification
  -> lexical productions (word, digits, space, punctuation, ...)
  -> simple sentence production
  -> more specific constructions
```

See [the grammar specification](docs/grammar.md) for the exact admitted character sets, maximal-run rules and sentence boundaries. A word currently means a nonempty sequence of ASCII letters, not a dictionary entry or a resolved concept. Capitalization is preserved. Other Unicode scalars remain recoverable.

```rust
use structural_english::{lexical::{lex, LexemeKind}, recognize_can};

let tokens = lex("Dogs can bark.");
assert_eq!(tokens[0].kind, LexemeKind::Word);
assert_eq!(tokens[0].text, "Dogs");

let result = recognize_can("Dogs can bark.").unwrap();
assert_eq!(result.before_can, "Dogs");
assert_eq!(result.after_can, "bark");
```

The existing recognizer is now composed from the foundational rules. It does not infer a subject, trait, action, truth or real-world meaning. The initial sentence production is deliberately limited to word sequences with a terminal punctuation mark. It does not accept all grammatical English, interpret punctuation universally or split arbitrary documents into sentences.

```sh
cargo test
```

Tests cover exact character classes, lexical composition, source reconstruction and byte offsets, the sentence form, and supported and unsupported specific constructions. The implementation and tests have not been compiled or run in the publishing environment.

## Responsibility separation

- Preserve original UTF-8 input without requiring every character or construction to be interpreted.
- Recognize whitelisted structures already occurring in English.
- Preserve relevant distinctions before choosing a Rust representation.
- Map to Rust where a correspondence has been established.
- Delegate Rust parsing, name resolution, typing, traits and compilation to Rust.
- Establish empirical or intended behavior separately.

The current return types represent lexical and syntactic productions, not a universal English AST. Additional representations, parser dependencies, code generation or domain bindings should be introduced when an actual requirement justifies them.

The longer-term objective includes recovering structure from existing English and Rust, comparing them and translating in either direction where supported. No general translation, execution or semantic alignment mechanism is implemented yet.

## Connections

- [Lexical and syntactic grammar](docs/grammar.md) — explicit initial productions and boundaries.
- [Development direction](docs/direction.md) — scope, grounding, responsibility separation and iteration.
- [Equivalence class constraint](https://github.com/muritane/equivalence-class-constraint) — theoretical foundation for constrained variation and the distinctions preserved by transformations.
- [Constraint grammar discovery](https://github.com/muritane/constraint_grammar_discovery) — coordination through linguistic structures.
- [de-law-rs](https://github.com/muritane/de_law_rs) — existing executable domain rules.
- [Computational cultivation](https://github.com/muritane/computational-cultivation) — cumulative reuse of resolved relationships.

**Discover existing structures. Constrain admissible variation. Implement reusable recognition. Delegate to Rust. Extend only when necessary.**
