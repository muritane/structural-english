# Structural English

**Incremental recognition of existing English structures and their correspondence with Rust.**

The project is a written-language compiler developed against existing English, not a new syntax that authors must learn and not a program that tries to infer the truth of sentences.

A grammar is a reusable system of constraints over variation. We acquire structural capabilities in dependency order, preserving distinctions and reusing previously implemented productions.

## Development and evaluation

Use existing English grammar teaching materials and graded exercises as external references. Begin with spelling, character composition, punctuation and elementary grammatical structures. Advance through established grammatical categories and compositions rather than choosing an arbitrary sentence as a language primitive.

See [assessment approach](docs/assessment.md) for sources, the distinction between lexical and grammatical assessment, and what is currently unsupported. CEFR levels guide selection of material; passing a few grammar tests does not establish a CEFR proficiency level.

## Current checkpoint — 0.6.0: layered word inspection

```sh
cargo test
cargo run -- "I can help."
cargo run -- --inspect "I can help."
cargo run -- --inspect "I for sure can help."
cargo run -- --inspect --file document.txt
cargo run -- "I can help. Can I help?"
cargo run -- " I for sure can help. "
cargo run -- " I cann help. "
cargo run -- --file document.txt
```

With no arguments, the executable reads UTF-8 from standard input until EOF. Example of the expected tree (abbreviated):

```text
Text [0..11]
└── TerminatedWordSequence [0..11] "I can help."
    └── ModalDeclarative [0..11] "I can help."
        ├── Subject [0..1] "I"
        │   └── PersonalPronoun [0..1] "I"
        │       └── Word [0..1] "I" [candidates: [PersonalPronoun]]
        │           └── UppercaseLetter [0..1] "I"
        ├── HorizontalSpace [1..2] " "
        │   └── HorizontalSpace [1..2] " "
        ├── ModalAuxiliary [2..5] "can"
        │   └── Word [2..5] "can" [candidates: [ModalAuxiliary, Noun, Verb]]
        ...
```

Byte ranges are half-open UTF-8 offsets into the original source. All children partition their parent span; role wrappers preserve the same span. Unsupported structures are explicitly Unresolved, with their lexical and character children retained. Multiple provisional text segments can be inspected in one tree.

Version 0.5.0 adds a shared, independent [grammatical inventory](src/lexicon.rs). Every Word node now shows its known candidate classes even when its surrounding clause is Unresolved. An absent entry is displayed as `[classes: unlisted]`; this is not a spelling diagnosis. For example, an unresolved clause containing "can" still exposes modal auxiliary, noun and verb candidates. A resolved clause selects a contextual role while retaining the other known possibilities at the lexical layer.

The inventory is a small typed Rust table under Git version control, not an exhaustive dictionary. No database or morphology engine has been introduced. The clause grammar now queries the same table instead of maintaining separate word lists.

The first grammatical production distinguishes a subject pronoun, a modal auxiliary and a known base-form verb in a declarative clause or its corresponding inverted question. This reuses the grammatical classes from the British Council's [question forms](https://learnenglish.britishcouncil.org/free-resources/grammar/a1-a2/question-forms), [personal pronouns](https://learnenglish.britishcouncil.org/free-resources/grammar/english-grammar-reference/personal-pronouns) and [verb phrases](https://learnenglish.britishcouncil.org/free-resources/grammar/english-grammar-reference/verb-phrases). It is not a general English parser, sentence splitter, dictionary, or semantic evaluator.

See [grammar](docs/grammar.md) for exact rules and [assessment](docs/assessment.md) for capabilities and limitations. The tree is constructed in memory for finite UTF-8 input; processing large corpora will require incremental I/O, storage and boundary handling. The implementation and tests have not been run in the publishing environment.

### Layered inspection

The optional `--inspect` flag prints one record per word occurrence, rather than a containment tree. It reads the same analysis, not a second parser. For the first word of `I can help.`, the expected output is:

```text
"I" [0..1]
├── Characters: 'I': UppercaseLetter
├── Lexical form: Word
├── Word class candidates: [PersonalPronoun]
├── Resolved word class: PersonalPronoun
├── Pronoun reading: Resolved
├── Grammatical person: First
├── Grammatical number candidates: [Singular]
├── Grammatical case candidates: [Subject]
├── Resolved grammatical case: Subject
├── Reference rule: Speaker
├── Grammatical role: Subject
└── Actual referent: Unresolved (no discourse context supplied)
```

The [morphology module](src/morphology.rs) records personal-pronoun features and reference rules. In unresolved constructions, features are explicitly marked as a candidate pronoun reading; grammatical roles remain unresolved. Ambiguity is retained: `you` can be singular or plural and subject or object; `they` can refer to one or multiple individuals; `it` can be referential or nonreferential. The number alternatives for `they` describe possible referents, not a change to its ordinary agreement pattern. No discourse bindings, verb conjugation, or executable semantic resolution are implemented.

Default output remains the full source-preserving tree. Severity levels such as info, warning, error and fatal are deferred until the relevant stage and its requirements are defined. A missing lexical entry, unsupported syntax and unbound referent are different results, not interchangeable errors. See [inspection](docs/inspection.md).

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
