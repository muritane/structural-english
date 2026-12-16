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

## First checkpoint — 0.1.0

A dependency-free Rust library recognizes one surface construction:

```text
Dogs can bark.
```

```rust
use structural_english::recognize_can;

let result = recognize_can("Dogs can bark.").unwrap();
assert_eq!(result.before_can, "Dogs");
assert_eq!(result.after_can, "bark");
```

The current pattern is `X can Y.`, with single ASCII alphabetic words in the two slots, literal lowercase `can`, horizontal whitespace and a final period. Original text is retained. Other forms, including "A dog can bark." and "Can dogs bark?", return None. Unsupported does not mean incorrect English.

The recognizer does not resolve what dogs are, whether "can" expresses capability or permission, what barking means, whether a statement is true, or what Rust implementation would correspond to it.

```sh
cargo test
```

Tests specify the admitted construction, spacing, unsupported forms and separation of structural recognition from meaning. The initial implementation has not yet been compiled or run in the environment used to publish it.

## Responsibility separation

- Preserve original UTF-8 input without requiring every character or construction to be interpreted.
- Recognize whitelisted structures already occurring in English.
- Preserve relevant distinctions before choosing a Rust representation.
- Map to Rust where a correspondence has been established.
- Delegate Rust parsing, name resolution, typing, traits and compilation to Rust.
- Establish empirical or intended behavior separately.

The initial return type is a small Rust representation of one construction, not a universal English AST. Additional representations, parser dependencies, code generation or domain bindings should be introduced when an actual requirement justifies them.

The longer-term objective includes recovering structure from existing English and Rust, comparing them and translating in either direction where supported. No general translation, execution or semantic alignment mechanism is implemented yet.

## Connections

- [Development direction](docs/direction.md) — scope, grounding, responsibility separation and iteration.
- [Equivalence class constraint](https://github.com/muritane/equivalence-class-constraint) — theoretical foundation for constrained variation and the distinctions preserved by transformations.
- [Constraint grammar discovery](https://github.com/muritane/constraint_grammar_discovery) — coordination through linguistic structures.
- [de-law-rs](https://github.com/muritane/de_law_rs) — existing executable domain rules.
- [Computational cultivation](https://github.com/muritane/computational-cultivation) — cumulative reuse of resolved relationships.

**Discover existing structures. Constrain admissible variation. Implement reusable recognition. Delegate to Rust. Extend only when necessary.**
