# English proficiency as a capability map

The benchmark is performance on independently specified tasks, not the number of rules, words, models or installed providers. Start with Pre-A1/A1 material and distinguish implemented infrastructure from demonstrated task completion.

## External references

- [Council of Europe: CEFR language activities](https://www.coe.int/en/web/portfolio/the-common-european-framework-of-reference-%20for-languages-learning-teaching-assessment-cefr-)
- [CEFR descriptor search](https://www.coe.int/en/web/common-european-framework-reference-languages/cefr-descriptors-search)
- [Cambridge Pre A1 Starters Digital exam format](https://www.cambridgeenglish.org/exams-and-tests/qualifications/young-learners/digital/starters/format/)
- [Cambridge A1 Movers paper exam format](https://www.cambridgeenglish.org/exams-and-tests/qualifications/young-learners/paper/movers/format/)
- [Cambridge A1 Movers Digital exam format](https://www.cambridgeenglish.org/exams-and-tests/qualifications/young-learners/digital/movers/format/)
- [Cambridge A1 Movers Digital preparation and sample test](https://www.cambridgeenglish.org/exams-and-tests/qualifications/young-learners/digital/movers/preparation/)

CEFR separates reception, production, interaction and mediation across language modalities. Cambridge's beginner assessments provide concrete listening, reading/writing and speaking tasks, including picture-based tasks and, in the digital format, drawing/writing simple stories. Detection, tracking, drawing and rendering are supporting computational capabilities, not independent CEFR proficiency scales.

## Capability matrix

| Activity | Input/output | Reusable implementation | Current state |
|---|---|---|---|
| Reading written text | Text → structure | [Language engine](providers/language.md) | Partial grammar |
| Reading photographed/scanned text | Image → text, regions | [Tesseract](providers/ocr.md) | Adapter implemented; inference unverified |
| Listening | Audio → words, time | [Vosk](providers/speech.md) | Adapter implemented; inference unverified |
| Visual identification | Image → classes, regions | [YOLO](providers/yolo.md) | Adapter implemented; inference unverified |
| Writing and text production | Task constraints → text | [Language engine / renderer](providers/language.md) | Planned beyond inspection |
| Speaking | Text/utterance plan → audio | [Speech synthesis](providers/synthesis.md) | Planned |
| Spoken/written interaction | Conversation → responses | [Language engine](providers/language.md) + audio I/O | Planned |
| Video comprehension | Video → timed events/tracks | [Video and tracking](providers/video.md) | Planned |
| Drawing/painting/coloring | Instructions → visual artifact | [Drawing](providers/drawing.md) | Planned |
| Cross-modal matching | Words/regions/times → relations | Explicit relation rules | Planned |
| Mediation | Source → adapted explanation or output | Task-specific composition | Planned |
| Evaluation | Exercise, response, rubric → result | Assessment harness | Planned |

A provider's output is not itself proof of a communicative skill. For example, an image detection plus an audio transcript does not prove that the two refer to the same entity. A complete assessment may require matching, spatial relationships, discourse, real referents, interactions and evaluation under the actual rubric.

## Development method

1. Select an actual published sample exercise and record its instructions, input modalities, expected output and scoring criteria. Respect reuse rights; link rather than copying entire exam banks.
2. Identify which relationships are already available from existing providers and grammar mechanisms.
3. Run only the required providers and preserve their responses and source coordinates.
4. Compose or validate the task's required response, exposing unmet constraints.
5. Record a reproducible result and extend only the missing capability.

The workbench has not yet passed a complete Pre-A1 or A1 assessment. Provider connectivity and syntax coverage are infrastructure milestones, not CEFR certification.
