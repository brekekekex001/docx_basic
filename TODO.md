# TODO

A practical roadmap for `docx_basic`, ordered roughly from highest-impact cleanup to larger feature ideas.

## Before the next release

- [ ] Add validation for duplicate style IDs.
  - Paragraph styles should not contain duplicate IDs.
  - Character styles should not contain duplicate IDs.
  - Decide whether a paragraph style and character style may share the same ID, and document the rule.
- [ ] Validate color values created with `Color::rgb`.
  - Require exactly six ASCII hex digits.
  - Add a `DocxError` variant for invalid colors, or introduce a fallible constructor such as `Color::try_rgb`.
  - Keep `Color::black` and `Color::red` as safe convenience constructors.
- [ ] Add more named color constructors.
  - Good first set: `white`, `gray`, `blue`, `green`, `yellow`, `cyan`, `magenta`.
  - Consider whether named colors should be constructors only, constants, or an enum.
- [ ] Add tests for validation failures.
  - Duplicate paragraph style IDs.
  - Duplicate character style IDs.
  - Invalid RGB strings: wrong length, leading `#`, non-hex characters, empty strings.
- [ ] Run and fix `cargo test`, `cargo clippy --all-targets --all-features`, and `cargo doc --no-deps` before publishing.

## API polish

- [ ] Decide whether constructors that can panic should gain fallible alternatives.
  - Measurement conversions currently panic for invalid floating-point values.
  - `LineSpacing::multiple` also panics for invalid values.
- [ ] Review public methods for consistency between `*_with` builder helpers and direct setters.
- [ ] Consider exposing read-only accessors for document/style structures where useful for tests or callers.
- [ ] Decide whether style IDs should be represented by a small validated newtype instead of raw `String` values.
- [ ] Consider adding `Color::from_hex` / `Color::try_from_hex` naming if it reads better than `rgb`.

## DOCX compatibility and XML correctness

- [ ] Add snapshot-style tests for generated XML parts.
  - `word/document.xml`
  - `word/styles.xml`
  - `docProps/core.xml`
  - `[Content_Types].xml`
- [ ] Add tests for XML escaping and whitespace preservation.
  - Special characters: `&`, `<`, `>`, quotes.
  - Leading, trailing, and repeated spaces.
  - Newlines converted through `From<&str>` / `From<String>`.
- [ ] Open generated example files in Word, LibreOffice, and/or Google Docs and note any compatibility issues.
- [ ] Add a small validation checklist for required OPC/DOCX package parts and relationships.

## Documentation and examples

- [ ] Add README examples for paragraph properties.
  - Alignment.
  - Spacing.
  - Indentation.
  - Tab stops.
  - Keep-with-next and page-break-before.
- [ ] Add an example showing document defaults and reusable styles in a realistic document.
- [ ] Add an example for page setup with A4/Letter, margins, and landscape orientation.
- [ ] Document what `docx_basic` intentionally does not support and why.
- [ ] Add crate-level docs for publishing on docs.rs.

## Test coverage

- [ ] Add unit tests for `ParagraphProperties` XML output.
- [ ] Add unit tests for `RunProperties` XML output.
- [ ] Add unit tests for section/page setup XML output.
- [ ] Add unit tests for metadata XML output.
- [ ] Add integration tests that generate an in-memory `.docx` and inspect key ZIP entries.
- [ ] Add tests for empty document behavior.

## Potential future features

These are intentionally larger and should stay out of the minimal v0.1 scope unless the project direction changes.

- [ ] Tables.
- [ ] Images.
- [ ] Headers and footers.
- [ ] Multiple sections.
- [ ] Hyperlinks.
- [ ] Numbered and bulleted lists.
- [ ] Footnotes and endnotes.
- [ ] Document comments.
- [ ] More page settings, such as columns and different first-page options.

## Release and maintenance

- [ ] Add a `CHANGELOG.md` before publishing beyond `0.1.0`.
- [ ] Confirm crate metadata is complete: repository, homepage/documentation links, keywords, categories, and license.
- [ ] Add CI for formatting, tests, clippy, and docs.
- [ ] Add a contribution note describing the style-first design constraint.
- [ ] Add a minimal release checklist.
