# Grammar-led assessment

The objective is to recognize English grammatical structures, not evaluate whether their payloads are true. Use existing graded learning material and independently specified grammar exercises instead of choosing a subject matter and hardcoding a recognizer for it.

## References

- [British Council: A1–A2 grammar](https://learnenglish.britishcouncil.org/free-resources/grammar/a1-a2)
- [British Council: question forms](https://learnenglish.britishcouncil.org/free-resources/grammar/a1-a2/question-forms)
- [British Council: present simple — to be](https://learnenglish.britishcouncil.org/free-resources/grammar/a1-a2/present-simple-be)
- [Cambridge: word classes and phrase classes](https://dictionary.cambridge.org/grammar/british-grammar/word-classes-and-phrase-classes)
- [Cambridge: modal verbs](https://dictionary.cambridge.org/grammar/british-grammar/modal)
- [Cambridge: grammar quizzes](https://dictionary.cambridge.org/plus/quiz/grammar/)

The British Council organizes learning materials by proficiency bands; Cambridge provides grammatical descriptions and quizzes. Neither is a single mandatory compiler grammar or a universal acquisition order. Use the grammar objectives and independently checked examples. Do not copy entire proprietary exercise banks into the repository. Where possible, use openly licensed annotated examples or brief attributed examples and record original source, intended skill and expected result.

## Assessment by capability

| Capability | Question to assess | Current status |
|---|---|---|
| Character classification | Is this scalar an admitted letter, digit, separator or punctuation? | Implemented, unrun tests |
| Lexical composition | Where does a maximal word form begin and end? | Implemented, unrun tests |
| Surface composition | Does the input match the terminated word sequence production? | Implemented, unrun tests |
| Word classes | Which classes are possible for a word form? | Runtime-configured finite inventory of candidate classes and admitted forms |
| Grammatical roles | Which role does a word have in this construction? | Restricted modal clause roles |
| Phrase and clause composition | Which grammatical constituents and relations occur? | Configurable finite ordered-slot productions; general phrases not implemented |
| Agreement, tense, questions, negation and other constructions | Which rules apply and are their constraints satisfied? | Not implemented |
| Mapping to Rust | Which executable representation is justified? | Not implemented |

This is a dependency-oriented assessment map, not a claim that human learners follow the same fixed sequence. CEFR levels include communicative skills beyond grammar; the compiler cannot be assigned A1 or any other CEFR level on the basis of these tests.

## First externally grounded fixtures

The British Council question-forms lesson gives the pair "I can help." and "Can I help?". The lexical tests check words, positions and terminal punctuation. Version 0.4.0 additionally checks the modal auxiliary, subject pronoun and base verb roles and the change in subject-auxiliary order. These roles follow from a restricted clause production, not the surface form alone.

Version 0.5.0 tests candidate classes independently of full clause recognition, including the user-observed unresolved inputs containing 'cann' and 'for sure'. It also checks inventory consistency and separates subject-pronoun forms from object forms and base verbs from inflected forms. The same word form can belong to multiple grammatical classes: can may be a modal auxiliary, a noun or a lexical verb. An inventory of candidate modal forms is not sufficient to determine the role of every occurrence. Implement general grammatical rules rather than a recognizer named for a single example.

The present-simple lesson also includes "I'm a student." This remains unsupported by the current surface production because contractions have not yet been implemented. That is a concrete gap, not evidence that the source is ungrammatical.

## Runtime configuration assessment

Version 0.7.0 tests that the bundled model preserves the earlier supported examples, rejects invalid configuration, adds a new word and production without code changes, and retains competing production names rather than guessing a unique analysis. The initial GUI consumes exactly the same tree and inspection functions as the CLI. No GUI execution or new Rust test run has been verified in the publishing environment.

## Test discipline

Record the capability under assessment, original source, expected output and unsupported cases. Tests for higher productions depend on lower-level rules. Deliberately altered contrast cases may isolate a boundary, but are not attributed to the teaching source. Do not count lexical acceptance as grammatical correctness. Do not make a test of English proficiency into a test of the truth of its payload.

The current tests use a few published lesson examples and derived contrast cases, not the full interactive assessments or official exam answer keys. Tree tests also check source-span partitioning, Unicode preservation, multiple provisional segments and unresolved text. Expansion should follow independently specified grammatical topics and actual assessment material.
