# Reading, writing and language composition

Status: partial implementation in the local Rust language engine.

The workbench can inspect written UTF-8 text, preserve spans, classify known word forms, and match configurable elementary grammar productions. OCR and speech providers can supply derived text to the same engine.

A1 assessment requires more than grammar recognition: reading comprehension, vocabulary, task response, grammatical completion, written production and interaction. Reuse an existing documented linguistic API when a real assessment requires it; keep results and unresolved dependencies separate. Do not replace assessment with a dictionary-size metric.

Writing includes generating or editing text under explicit constraints and rendering it when required. For document output, existing tools such as [Typst](https://typst.app/) are possible renderers; layout is separate from language structure. No generative writing, general grammar evaluation, rendering pipeline or automatic A1 scoring is currently implemented.

See [assessment approach](../assessment.md) and [capability map](../proficiency.md).
