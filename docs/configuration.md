# Runtime language configuration

Version 0.7.0 separates the reusable matching engine from the language data. The CLI loads a TOML file at startup; the desktop workbench loads it at startup and again on request. The default is [config/english.toml](../config/english.toml), relative to the working directory.

## Start the workbench

From the repository root:

```sh
cargo run --features gui --bin structural-english-gui
```

The optional native GUI uses egui/eframe. Paste text or enter a UTF-8 document path and press Open. Live analysis refreshes the tree and inspection as text changes; disable it for manual analysis. Each output pane is selectable and scrollable. Change the configuration path or edit its file in an external editor, save, then press Reload config.

Reload is transactional: a failed load keeps the last valid model and shows the configuration error. On startup, if no model can be loaded, the GUI waits for a successful reload. CLI configuration failures return a nonzero exit code.

## Schema 1

`schema = 1` is required. The three arrays of tables can contain zero or more groups or rules.

### Word groups

```toml
[[words]]
forms = "help work book"
classes = ["Noun", "Verb"]
base_verb = true
```

Forms are separated by whitespace. Each must be a nonempty ASCII alphabetic word form. Lookup is ASCII-case-insensitive. Groups merge positive class candidates, and `base_verb` defaults to false. The flag is true if any group for that form explicitly sets it. A true flag requires Verb in that group. Use pronoun groups rather than adding PersonalPronoun here.

Allowed classes: ModalAuxiliary, Noun, Verb, Adjective, Adverb, Determiner, Preposition, Conjunction, Particle. PersonalPronoun is derived from pronoun groups. These are candidate classes, not resolved syntactic roles.

To add words with the same known classes, extend a group's forms string. If a form needs a different class set, place it in another group. Unknown forms remain visible as unlisted; the configuration is not an exhaustive dictionary.

### Pronoun groups

```toml
[[pronouns]]
forms = "you"
person = "Second"
numbers = ["Singular", "Plural"]
cases = ["Subject", "Object"]
reference = "Addressee"
```

Allowed person values: First, Second, Third. Numbers: Singular, Plural. Cases: Subject, Object. Reference rules: Speaker, SpeakerGroup, Addressee, ContextDependent, ContextDependentOrNonreferential. Numbers and cases must be nonempty. Duplicate pronoun definitions of the same form are rejected. A pronoun form may also occur in a word group for another class, such as a determiner. No actual referent is bound. Number candidates are not a complete agreement system.

### Productions

```toml
[[rules]]
name = "ModalWithObject"
terminator = "."
slots = ["SubjectPronoun", "ModalAuxiliary", "BaseVerb", "ObjectPronoun"]
```

Add this table to the existing config and reload. The input `I can help you.` then matches this new pattern. This is a restricted surface construction, not a verb-valency check. No code change is needed.

Slots: SubjectPronoun, ObjectPronoun, ModalAuxiliary, BaseVerb, Noun, Adjective, Adverb, Determiner, Preposition, Conjunction, Particle. The pronoun slots require a corresponding case candidate; BaseVerb requires the base-verb flag; other slots require the corresponding class. Word count, order and terminal punctuation must match. Rule names are unique and nonblank; terminators are period, question mark or exclamation mark; slot arrays must be nonempty. A unique match produces its configured name and roles; multiple matches stay unresolved and list competing productions.

Unknown fields, invalid enum names, incompatible flags and invalid schema versions are errors. No arbitrary Rust code or scripts are evaluated from the configuration.

## CLI and library

```sh
cargo run -- --config config/english.toml --inspect "I can help."
cargo test
cargo check --features gui --bin structural-english-gui
```

Library users can call Model::load or Model::from_toml and analyze_with. The convenience analyze function uses the immutable bundled snapshot; it does not reload the file. The tree owns its metadata, allowing separate analyses using different configurations.

## Current boundary

The lexical rules, character classes, boundary recognition, feature types and slot matching mechanisms remain implemented in Rust. Configuration expresses finite sequences of existing slot types. Recursive grammar, optional alternatives within a slot, punctuation beyond the surface production, verb valency, inflection rules, context binding and code generation remain future work.

The GUI is a workbench for the existing analysis, not a second language implementation. It holds the source and rendered outputs in memory; live analysis is intended for ordinary document-sized input, not large corpora. Rust build and GUI execution have not been verified in the publishing environment.
