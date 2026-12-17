# Structural English

**Incremental recognition of existing English structures and their correspondence with Rust.**

The project is a written-language compiler developed against existing English, not a new syntax that authors must learn and not a program that tries to infer the truth of sentences.

A grammar is a reusable system of constraints over variation. We acquire structural capabilities in dependency order, preserving distinctions and reusing previously implemented productions.

## Development and evaluation

Use existing English grammar teaching materials and graded exercises as external references. Begin with spelling, character composition, punctuation and elementary grammatical structures. Advance through established grammatical categories and compositions rather than choosing an arbitrary sentence as a language primitive.

See [assessment approach](docs/assessment.md) for sources, the distinction between lexical and grammatical assessment, and what is currently unsupported. CEFR levels guide selection of material; passing a few grammar tests does not establish a CEFR proficiency level.

## Current checkpoint — 0.8.0: HTTP workbench

The GUI now has **Language** and **HTTP providers** views. Language remains the local structural compiler. The provider view loads [config/providers.toml](config/providers.toml), explicitly invokes a configured HTTP endpoint on demand, and displays the returned JSON, mapped text, input description and endpoint. Results stay in an in-memory history. Use extracted text in Language to run the existing grammar analysis; no model-specific parsing logic is added to the Rust compiler.

### Try it without recognition models

In one terminal (Python 3 required, no packages for this test):

```sh
python adapters/server.py
```

In another:

```sh
cargo run --features gui --bin structural-english-gui
```

Select HTTP providers, choose health and press Invoke provider. Then choose echo to round-trip the current Language source. Use extracted text in Language to inspect the returned text. Calls only occur when explicitly invoked.

### Add recognition capabilities

The optional loopback service supplies adapters for Ultralytics YOLO object detection, Tesseract OCR and Vosk speech recognition. Install only the providers you want, and supply their model files. See [provider installation and HTTP configuration](docs/providers.md) for Windows-friendly commands, official download sources, supported inputs, remote API configuration and authentication.

The service runs independently from the workbench, caches loaded models while running and imports dependencies on demand. A remote HTTPS API can be configured instead. No external service or model is automatically installed or invoked.

```sh
cargo test --features providers
cargo check --features gui --bin structural-english-gui
```

Rust compilation, GUI execution and model inference have not been verified in the publishing environment.

## Language configuration and GUI

### Start the desktop GUI

From the repository root:

```sh
cargo run --features gui --bin structural-english-gui
```

The native window uses egui/eframe. It contains editable source text, a text-file path and Open button, a language-configuration path and Reload config button, live analysis or manual Analyze, and independently scrollable, selectable Structure tree and Word inspection views. Both views use the same Rust analysis. No server, browser or AI service is required for the Language view. The optional HTTP provider view requires a reachable endpoint.

The configuration defaults to `config/english.toml` relative to the working directory. The GUI also searches the executable's ancestor directories for that file, so a repository-local Windows build can be launched directly from Explorer. If necessary, enter the appropriate configuration path in the window and reload.

To build once and launch without Cargo on Windows:

```sh
cargo build --release --features gui --bin structural-english-gui
```

Open `target/release/structural-english-gui.exe`. An invalid reload displays the error and retains the last valid model. The first GUI build downloads and compiles the optional GUI dependencies.

### Edit the language model

The [runtime TOML configuration](config/english.toml) contains the word-class groups, personal-pronoun features and ordered grammatical productions. For example, append a word to an existing group with the same class and form constraints, or add a new group:

```toml
[[words]]
forms = "fish"
classes = ["Noun", "Verb"]
base_verb = true
```

Save the file and press Reload config. The existing modal clause production can now recognize `I can fish.`, without changing Rust source or rebuilding. This is a deliberately small inventory, not a full dictionary. See [configuration](docs/configuration.md) for rule syntax, validation, and limits.

### CLI and tests

```sh
cargo test
cargo run -- "I can help."
cargo run -- --inspect "I can help."
cargo run -- --config config/english.toml --inspect --file document.txt
cargo check --features gui --bin structural-english-gui
```

The CLI loads the config from disk on each invocation; library callers can use an explicit Model or the bundled immutable snapshot for convenience. With no arguments the CLI reads UTF-8 from stdin. The GUI is an optional Cargo feature, so the CLI does not need to compile graphical dependencies.

The existing tree and inspection views retain UTF-8 byte ranges, character and lexical classes, candidate grammatical classes, personal-pronoun features and contextual roles. Unsupported structures remain visible; competing matching productions are reported without assigning a unique role. Reference rules do not bind actual entities.

Only the data and the currently supported ordered-slot patterns are configurable. Rust still implements character classification, tokenization, surface boundaries, typed slot constraints and the matching algorithm. A new grammatical mechanism (recursive phrases, agreement, morphology, etc.) may still need a new implementation. The current model is not a full English grammar or English-to-Rust executable translator.

Tests exercise runtime loading, validation, adding a word and a rule, ambiguous productions, source preservation and existing inspection behavior. The language configuration was introduced in 0.7.0. The current version has not been compiled or run in the publishing environment.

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

- [HTTP providers](docs/providers.md) — request contracts, local adapters and remote endpoints.
- [Grammar](docs/grammar.md) — explicit initial productions.
- [Assessment](docs/assessment.md) — externally grounded progression and test scope.
- [Development direction](docs/direction.md) — responsibility separation and iteration.
- [Equivalence class constraint](https://github.com/muritane/equivalence-class-constraint)
- [Constraint grammar discovery](https://github.com/muritane/constraint_grammar_discovery)
- [de-law-rs](https://github.com/muritane/de_law_rs)
- [Computational cultivation](https://github.com/muritane/computational-cultivation)
