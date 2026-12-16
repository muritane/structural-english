# Structural English

**Incremental recognition of existing English structures and their correspondence with Rust.**

The project is a written-language compiler developed against existing English, not a new syntax that authors must learn and not a program that tries to infer the truth of sentences.

A grammar is a reusable system of constraints over variation. We acquire structural capabilities in dependency order, preserving distinctions and reusing previously implemented productions.

## Development and evaluation

Use existing English grammar teaching materials and graded exercises as external references. Begin with spelling, character composition, punctuation and elementary grammatical structures. Advance through established grammatical categories and compositions rather than choosing an arbitrary sentence as a language primitive.

See [assessment approach](docs/assessment.md) for sources, the distinction between lexical and grammatical assessment, and what is currently unsupported. CEFR levels guide selection of material; passing a few grammar tests does not establish a CEFR proficiency level.

## Current checkpoint — 0.3.0

A dependency-free Rust library recognizes character classes, lexical forms and a narrow terminated word-sequence production. See [the grammar specification](docs/grammar.md).

```rust
use structural_english::{lexical::{lex, LexemeKind}, recognize_terminated_words};

let tokens = lex("I can help.");
assert_eq!(tokens[0].kind, LexemeKind::Word);
assert_eq!(tokens[0].text, "I");

let result = recognize_terminated_words("Can I help?").unwrap();
assert_eq!(result.words, vec!["Can", "I", "help"]);
assert_eq!(result.terminator, '?');
```

The example pair comes from the British Council's [A1–A2 question forms lesson](https://learnenglish.britishcouncil.org/free-resources/grammar/a1-a2/question-forms). The implementation does not yet identify modal verbs, subjects or grammatical inversion. Accepting a terminated word sequence is not a judgment of grammatical correctness.

The former special-case recognizer has been removed. There is no sentence-specific rule for any particular modal verb.

```sh
cargo test
```

Tests cover exact character classes, lexical composition, source reconstruction, byte offsets and the limited surface production. These tests have not been executed in the publishing environment.

## Responsibility separation

- Preserve original UTF-8 input.
- Recognize existing lexical and grammatical constructions through explicit rules.
- Establish grammatical roles separately from lexical word forms.
- Preserve relevant distinctions before choosing a Rust representation.
- Map to Rust where a correspondence has been established.
- Delegate Rust syntax, names, types, traits and compilation to Rust.
- Establish intended or empirical behavior separately.

The compiler's longer-term objective includes recovering structure from English and Rust, comparing them and translating in either direction where supported. No general translation, execution or semantic alignment mechanism is implemented.

## Connections

- [Grammar](docs/grammar.md) — explicit initial productions.
- [Assessment](docs/assessment.md) — externally grounded progression and test scope.
- [Development direction](docs/direction.md) — responsibility separation and iteration.
- [Equivalence class constraint](https://github.com/muritane/equivalence-class-constraint)
- [Constraint grammar discovery](https://github.com/muritane/constraint_grammar_discovery)
- [de-law-rs](https://github.com/muritane/de_law_rs)
- [Computational cultivation](https://github.com/muritane/computational-cultivation)
