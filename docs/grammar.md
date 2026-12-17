# Lexical and syntactic foundations — 0.7.0

## 1. Starting substrate

The compiler receives existing written English as Rust `&str`. Rust already defines UTF-8 decoding; we reuse `char_indices` and `char`. A Rust char is a Unicode scalar value, not necessarily a complete visually perceived character. Invalid UTF-8 is outside the input contract. No custom encoding, dictionary, ontology or model of the physical referent is introduced.

The aim is an explicit, composable grammar. Its definitions describe what this implementation admits, not everything English can express. The source remains available without normalization.

## 2. Character classes

| Class | Exact definition in this version |
|---|---|
| Uppercase letter | ASCII A through Z |
| Lowercase letter | ASCII a through z |
| Digit | ASCII 0 through 9 |
| Horizontal space | U+0020 space or U+0009 tab |
| Line break | U+000D CR or U+000A LF, each recognized separately |
| Punctuation | The finite set shown below |
| Other | Every remaining Unicode scalar value |

```text
. , : ; ! ? ' " ( ) [ ] - – — … ‘ ’ “ ”
```

These classes are disjoint and exhaustive over Rust char. For example, an accented letter is currently Other, not because it is not an English letter in every context, but because this checkpoint has an explicitly ASCII letter production. Other input is preserved rather than rejected or interpreted by the lexer.

## 3. Lexical composition

The following notation is explanatory EBNF, not a second executable grammar system. The implementation is ordinary Rust.

```ebnf
Letter          = UppercaseLetter | LowercaseLetter ;
Word            = Letter, { Letter } ;
Digits          = Digit, { Digit } ;
HorizontalSpace = SpaceOrTab, { SpaceOrTab } ;
Lexeme          = Word | Digits | HorizontalSpace
                | LineBreak | Punctuation | Other ;
Source          = { Lexeme } ;
```

Word, Digits and HorizontalSpace use maximal consecutive runs of their own class. LineBreak, Punctuation and Other are single scalar lexemes. Thus `a`, `am`, `I`, `help` and `HELP` are all Word instances, not declarations of five independent dictionary entries. They are distinct strings; grouping them under one production does not equate their meanings. The rules permit arbitrary finite alphabetic combinations, including strings not found in a dictionary.

A Word here is only a lexical word form. Apostrophes and hyphens are separate punctuation; contractions and compound word rules are not implemented. Digits are not evaluated as numbers. Recognition of punctuation does not automatically resolve its syntactic role.

Every lexeme retains a borrowed source slice and its UTF-8 byte offset. The ordered slices reconstruct the source exactly, including whitespace and unrecognized scalars.

## 4. Initial terminated word-sequence production

```ebnf
Terminator             = "." | "?" | "!" ;
TerminatedWordSequence = [ HorizontalSpace ], Word,
                         { HorizontalSpace, Word },
                         [ HorizontalSpace ], Terminator ;
```

The whole input must match. This is a surface production, not a definition of grammatical sentences. It does not require a capital initial letter; it permits horizontal padding before the first word and before the terminal punctuation. For this individual production, trailing input, multiple sentences, internal punctuation and line breaks are unsupported. The text tree composes multiple candidate segments separately.

The British Council A1–A2 question forms lesson provides an affirmative/question pair (see [assessment](assessment.md)). Both match this production. No word has a special role at this lexical/surface layer; the clause grammar below establishes roles separately.

A period is a recognized character; a terminal period is a role within a production. A period in an abbreviation, decimal or quotation may have a different role. Those constructions remain outside this checkpoint. The rule does not split arbitrary prose at periods.

## 5. Runtime grammatical inventory

The finite inventory in [config/english.toml](../config/english.toml) records candidate classes for word forms, independently of clause recognition. Word groups share class candidates and a base-form verb flag. Pronoun groups share person, number, case and reference rules. Subject-pronoun eligibility derives from case rather than a duplicated flag.

Lookup is ASCII-case-insensitive and preserves the source. Candidate classes are positive evidence from the configured inventory, not exhaustive dictionary claims. An absent entry is not evidence that a word is invalid. The tree owns its candidate and pronoun metadata, so reloading a model does not mutate prior analysis results.

## 6. Configured grammatical productions

The default configuration includes these two forms on top of the terminated word sequence:

```ebnf
ModalDeclarative   = SubjectPronoun, ModalAuxiliary, BaseVerb, "." ;
ModalInterrogative = ModalAuxiliary, SubjectPronoun, BaseVerb, "?" ;
```

The matching engine checks the configured terminator, word count and every typed slot against the same loaded inventory. A unique matching production supplies its name and slot assignments; multiple matching productions remain unresolved with their names visible. SubjectPronoun and ObjectPronoun constrain case candidates, BaseVerb checks the admitted base-form flag, and other slots match word-class candidates. General class slots do not automatically establish a syntactic function.

New finite ordered-slot productions can be loaded without rebuilding. The initial grammar does not implement optional or recursive slots, arbitrary predicates, agreement constraints, general noun phrases, or verb valency. Configuration expresses supported mechanisms, not an unrestricted grammar interpreter. See [configuration](configuration.md).

Sources: [question forms](https://learnenglish.britishcouncil.org/free-resources/grammar/a1-a2/question-forms), [personal pronouns](https://learnenglish.britishcouncil.org/free-resources/grammar/english-grammar-reference/personal-pronouns), [verb phrases](https://learnenglish.britishcouncil.org/free-resources/grammar/english-grammar-reference/verb-phrases) (British Council).

## 7. Text tree

The root spans all input bytes. A provisional segment ends at a period, question mark or exclamation mark followed by whitespace or the end of input. Intersegment whitespace is retained at the root. A remaining unrecognized segment is Unresolved. This is a deliberately limited candidate-boundary rule; abbreviations, decimals, quoted material and dialogue require more grammar. A candidate is not asserted to be a grammatical sentence.

A segment can satisfy the surface production but not the clause grammar. In this case an Unresolved node under the surface node retains all lexical information. A recognized clause wraps the lexical word nodes with grammatical roles. For example, a subject pronoun is represented by Subject -> PersonalPronoun -> Word -> character classifications. Every layer references the same original source, using half-open UTF-8 byte ranges. Whitespace, punctuation and unknown characters remain visible. Children in order partition their parent's span.

The tree is a concrete structural view, not a claim that every linguistic relationship is hierarchical. Cross-references, discourse relations and overlapping analyses may later require additional relations alongside the tree. No general subword morphology or dialogue grammar is implemented.

The current tree holds all input and nodes in memory, and rendering may generate much more text than the input. It has no arbitrary fixed document-length limit but is bounded by available resources; corpus-scale streaming and indexing are not yet implemented.

## 8. Composition and checkpoints

The dependency order is encoding -> character classification -> lexical production -> syntactic production -> larger compositions. Each step uses the previous ones rather than hiding new assumptions in a special-case recognizer. An unsupported construction must not be mistaken for a supported one.

Explicit rules are not a demand to reimplement Unicode, Rust or all English. Start with reusable infrastructure and a small admitted subset. Extend the grammar through concrete existing text when a relevant distinction becomes necessary. Tests record positive cases, variation boundaries and rejected inputs. Preserve versions so changes in admitted structures are visible.

The next lexical or grammatical additions should be chosen from actual input and established grammar references. No semantic engine or code generation is needed to establish these foundations.
