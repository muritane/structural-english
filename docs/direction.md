# Development direction

## Existing English, not a new language for authors

The input is English that already occurs in speech transcripts, documents, literature, learning materials, specifications and technical discussion. The objective is to recover reusable structures from those inputs, not to make authors write Rust disguised as English.

The initial corpus is deliberately basic. A construction already encountered in the project discussion, "Dogs can bark.", is enough to begin. Progress can draw on the sort of simple examples used in language learning, expanding from repeated constructions to their combinations as actual inputs require. This is a development analogy, not a claim that children acquire language by first learning a formal grammar or that every child follows the same sequence.

## The constraint

Rust does not accept every arrangement of its tokens. Keywords, positions, delimiters and recursive grammatical productions determine which structures are admissible. A recognized production admits variation in its parameters without requiring enumeration of every valid expression.

English also contains recurring patterns with recognizable constraints. The work is to discover and implement a useful subset of those patterns as they already occur. An unrecognized input is not therefore invalid English.

The theoretical grounding is [equivalence-class-constraint](https://github.com/muritane/equivalence-class-constraint). Two expressions can instantiate the same construction while retaining different parameters. A projection onto a construction identifier can induce an equivalence class; the full representation can preserve the differences. Structural recognition does not establish semantic or physical equivalence.

## Current checkpoint: lexical foundations before sentence recognition

The earlier special-case recognizer assumed letters, words, separators and terminators. Version 0.2.0 establishes these explicitly, in dependency order, and builds the existing recognizer on them.

See [the exact grammar](grammar.md) for the admitted character classes, lexical productions and initial sentence production. The same rules recognize d, do, dog and dogs as different instances of a Word production, without requiring a dictionary or a model of animals.

The simple sentence production accepts a sequence of lexical words separated by horizontal space and a terminal period, question mark or exclamation mark. This is a limited syntactic form, not a universal definition of English sentences. The existing `X can Y.` recognizer now uses that production.

There is no general word taxonomy, ontology, semantic runtime or independent compiler at this stage. Unsupported text remains available. Lexical and grammatical recognition are the immediate work; meaning and executable correspondence are distinct later capabilities.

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

A separate English AST or other intermediate representation may become necessary to preserve distinctions absent from the Rust AST. Do not prohibit it or introduce a universal tree preemptively. The first construction's Rust data type is already a minimal intermediate representation.

The longer-term direction is bidirectional correspondence: recover structural relationships from existing English and Rust, compare them, and generate the other representation where justified. The process is not assumed to be losslessly reversible. Retain source provenance and model versions.

## Iteration

Begin with an existing simple expression, isolate a recurring construction, establish the admissible variation, implement it, check the boundary, and retain the result as a versioned checkpoint. Extend only when actual inputs or unresolved relationships justify extension.

Reuse existing domain implementations such as [de-law-rs](https://github.com/muritane/de_law_rs) where relevant. Do not rebuild their rules or demand global agreement on words such as betrayal and happiness before structural recognition can progress. Versioned domain definitions can coexist when their relationships differ.

The project is related to [constraint grammar discovery](https://github.com/muritane/constraint_grammar_discovery), [diagnostic resolution](https://github.com/muritane/diagnostic-resolution), [operational map generation](https://github.com/muritane/operational_map_generation) and [computational cultivation](https://github.com/muritane/computational-cultivation).

No general claim about the tractability of unrestricted English, automatic program generation or complete semantic alignment has been established.
