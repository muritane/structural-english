# Layered inspection

Version 0.7.0 also exposes these same views in the optional native GUI (see [configuration](configuration.md)). The containment tree answers how a source document is composed. The optional inspection view answers what is available about each word occurrence at the currently implemented layers. Both consume the same source-preserving analysis.

```sh
cargo run -- --inspect "I can help."
cargo run -- --inspect "Can you help?"
cargo run -- --inspect "I for sure can help."
cargo run -- --inspect --file document.txt
```

## Current resolution layers

| Layer | Result |
|---|---|
| Characters | Exact source scalars and character classes |
| Lexical form | Word and source byte range |
| Lexicon | Candidate grammatical classes |
| Morphology | Personal-pronoun reading, person, possible number and case |
| Grammar | Role and class selected by a supported clause production |
| Reference | Rule associated with the pronoun reading |
| Referent | Unresolved; no discourse bindings supplied |

Pronoun features are now loaded from the runtime configuration and retained in word nodes. Pronoun features follow the elementary personal-pronoun distinctions described by the [British Council](https://learnenglish.britishcouncil.org/free-resources/grammar/english-grammar-reference/personal-pronouns). First-person singular pronouns conventionally refer to the speaker or represented speaker. First-person plural includes a speaker group. Second person depends on the addressee; third person depends on context and can be nonreferential (e.g. dummy it). These are reference rules, not entity bindings. Singular they and singular/plural you are retained as possibilities; referential number must not be used as a substitute for grammatical agreement rules.

If the full clause is unsupported, the grammatical role and selected class remain unresolved. The lexicon and pronoun-form candidates are still available. For a word such as her, a personal-pronoun reading does not exclude its determiner reading. ASCII-case-insensitive lookup is retained from the preceding checkpoint and is not a capitalization validator.

The inspection view does not implement a separate parser, spelling correction, type system, domain model, or meaning inference. Nonword constituents are still visible in the default tree.

## Later diagnostics

Do not assign severity merely because an analysis layer is unresolved. The relevant requirement depends on the operation requested. For example, an unbound speaker is ordinary during syntax inspection but may block an operation requiring a concrete speaker. An unlisted word may be a legitimate form absent from the finite inventory. An unsupported clause is not necessarily invalid English.

A future diagnostic view may distinguish informational observations, warnings, errors and fatal failures, referring to the original source span and the rule or requirement that was not satisfied. Those severity levels are not implemented in this checkpoint.

## Assessment

Tests cover the personal-pronoun inventory and its consistency with existing grammatical flags, singular/plural and subject/object possibilities, and rendered inspection of resolved and unresolved word occurrences. The implementation and tests have not been executed in the publishing environment.
