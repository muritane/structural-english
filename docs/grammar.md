# Lexical and syntactic foundations — 0.2.0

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

Word, Digits and HorizontalSpace use maximal consecutive runs of their own class. LineBreak, Punctuation and Other are single scalar lexemes. Thus `d`, `do`, `dog`, `dogs` and `DOGS` are all Word instances, not declarations of five independent dictionary entries. They are distinct strings; grouping them under one production does not equate their meanings. The rules permit arbitrary finite alphabetic combinations, including strings not found in a dictionary.

A Word here is only a lexical word form. Apostrophes and hyphens are separate punctuation; contractions and compound word rules are not implemented. Digits are not evaluated as numbers. Recognition of punctuation does not automatically resolve its syntactic role.

Every lexeme retains a borrowed source slice and its UTF-8 byte offset. The ordered slices reconstruct the source exactly, including whitespace and unrecognized scalars.

## 4. Initial sentence production

```ebnf
Terminator     = "." | "?" | "!" ;
SimpleSentence = [ HorizontalSpace ], Word,
                 { HorizontalSpace, Word },
                 [ HorizontalSpace ], Terminator ;
CanForm        = [ HorizontalSpace ], Word, HorizontalSpace,
                 "can", HorizontalSpace, Word,
                 [ HorizontalSpace ], "." ;
```

The whole input must match. These are narrow surface productions, not universal definitions of grammatical sentences. They do not require a capital initial letter; they permit horizontal padding before the first word and before the terminal punctuation. Trailing input, multiple sentences, internal punctuation and line breaks are not supported. The marker "can" is case sensitive. It is not a globally reserved English keyword.

For example, "Dogs can bark." first satisfies SimpleSentence. Its three words and period then satisfy CanForm. "Can dogs bark?" satisfies SimpleSentence but not CanForm. The compiler does not need to decide whether either expression refers to a true proposition. Nor does it need to infer subject, verb, capability, permission or a Rust trait.

A period is a recognized character; a terminal period is a role within a production. A period in an abbreviation, decimal or quotation may have a different role. Those constructions remain outside this checkpoint. The rule does not split arbitrary prose at periods.

## 5. Composition and checkpoints

The dependency order is encoding -> character classification -> lexical production -> syntactic production -> larger compositions. Each step uses the previous ones rather than hiding new assumptions in a special-case recognizer. An unsupported construction must not be mistaken for a supported one.

Explicit rules are not a demand to reimplement Unicode, Rust or all English. Start with reusable infrastructure and a small admitted subset. Extend the grammar through concrete existing text when a relevant distinction becomes necessary. Tests record positive cases, variation boundaries and rejected inputs. Preserve versions so changes in admitted structures are visible.

The next lexical or grammatical additions should be chosen from actual input. No semantic engine or code generation is needed to establish these foundations.
