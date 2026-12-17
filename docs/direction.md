# Development direction

## Existing English, not a new language for authors

The input is English that already occurs in speech transcripts, documents, literature, learning materials, specifications and technical discussion. The objective is to recover reusable structures from those inputs, not to make authors write Rust disguised as English.

The initial corpus is deliberately basic. Use established graded English teaching and assessment material to select grammatical capabilities, not a subject-specific example to determine the grammar. See [assessment](assessment.md). This is a development analogy, not a claim that children acquire language by first learning a formal grammar or that every child follows the same sequence.

## The constraint

Rust does not accept every arrangement of its tokens. Keywords, positions, delimiters and recursive grammatical productions determine which structures are admissible. A recognized production admits variation in its parameters without requiring enumeration of every valid expression.

English also contains recurring patterns with recognizable constraints. The work is to discover and implement a useful subset of those patterns as they already occur. An unrecognized input is not therefore invalid English.

The theoretical grounding is [equivalence-class-constraint](https://github.com/muritane/equivalence-class-constraint). Two expressions can instantiate the same construction while retaining different parameters. A projection onto a construction identifier can induce an equivalence class; the full representation can preserve the differences. Structural recognition does not establish semantic or physical equivalence.

## Current checkpoint: lexical and surface foundations

Version 0.3.0 removed the special-case recognizer. Version 0.4.0 added a general restricted modal clause production and a source-preserving text tree. Version 0.5.0 separated a shared grammatical inventory from clause recognition, exposing candidate word classes in unresolved regions. Version 0.6.0 added pronoun features and layered inspection. Version 0.7.0 moves language data and finite clause productions into a runtime TOML model and adds a native graphical workbench. The exact character, lexical and terminated word-sequence productions are specified in [grammar](grammar.md). The last production is not a grammatical sentence validator.

Further grammatical word classes, roles, phrases and clause constructions should be introduced through independently specified grammar learning objectives and test material. For example, recognizing a word form is not the same as determining whether it functions as a modal auxiliary in a clause.

There is no general word taxonomy, ontology, semantic runtime or independent compiler at this stage. Unsupported text remains available. Lexical and grammatical recognition are the immediate work; meaning and executable correspondence are distinct later capabilities.

The configuration is version-controlled data; the engine implements reusable typed constraints. A new word or supported slot sequence need not add a Rust function. See [configuration](configuration.md).

## Responsibility separation

| Component | Responsibility |
|---|---|
| Source | Preserve the existing text, including UTF-8 data and original formatting |
| English recognizer | Admit known constructions and preserve their parameters |
| Correspondence | Establish justified mappings between recognized English structures and Rust structures |
| Rust compiler | Parse and validate Rust syntax, names, types, traits, ownership and other Rust rules |
| Execution and observation | Establish implemented behavior and test correspondence with intended or observed relationships |

The source may contain arbitrary UTF-8. Recognition remains whitelisted; unsupported input is not silently discarded. Spaces and punctuation acquire roles through actual constructions. Quoted payloads may eventually be recognized as data without interpreting every character within them, but no quoting rule is implemented yet.

## Rust as existing infrastructure

Use ordinary Rust types to represent extracted structures. Reuse existing Rust syntax tools or direct source generation when a mapping is sufficiently established. Do not duplicate Rust's compiler responsibilities.

The statement "My integer score in a test had value 'foo'." is not inherently a Rust variable declaration. It may refer to a field, a function result or a historical observation. Automatically generating a declaration would introduce a relationship not present in the source. Once a correspondence to a typed Rust assignment is actually established, Rust can reject a type mismatch without a redundant English type checker.

A separate English AST or other intermediate representation may become necessary to preserve distinctions absent from the Rust AST. Do not prohibit it or introduce a universal tree preemptively. The current lexical and surface Rust data types are minimal intermediate representations.

The longer-term direction is bidirectional correspondence: recover structural relationships from existing English and Rust, compare them, and generate the other representation where justified. The process is not assumed to be losslessly reversible. Retain source provenance and model versions.

## Iteration

Begin with an existing simple expression, isolate a recurring construction, establish the admissible variation, implement it, check the boundary, and retain the result as a versioned checkpoint. Extend only when actual inputs or unresolved relationships justify extension.

Reuse existing domain implementations such as [de-law-rs](https://github.com/muritane/de_law_rs) where relevant. Do not rebuild their rules or demand global agreement on words such as betrayal and happiness before structural recognition can progress. Versioned domain definitions can coexist when their relationships differ.

The project is related to [constraint grammar discovery](https://github.com/muritane/constraint_grammar_discovery), [diagnostic resolution](https://github.com/muritane/diagnostic-resolution), [operational map generation](https://github.com/muritane/operational_map_generation) and [computational cultivation](https://github.com/muritane/computational-cultivation).

No general claim about the tractability of unrestricted English, automatic program generation or complete semantic alignment has been established.

## External capabilities — 0.8.0

The HTTP workbench separates provider execution from structural interpretation. Requests and response text mappings are configured independently of the language model. Object detections, OCR and speech observations remain attributable to their producing endpoint and source; no cross-modal identity or meaning is inferred. See [providers](providers.md). Recognition engines need not be reimplemented in Rust.
