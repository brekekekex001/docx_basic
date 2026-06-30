# TODO

A practical roadmap for `docx_basic`, ordered roughly from highest-impact cleanup to larger feature ideas.

## Before the next release

- [ ] Add more named color constructors.
  - Good first set: `white`, `gray`, `blue`, `green`, `yellow`, `cyan`, `magenta`.
  - Consider whether named colors should be constructors only, constants, or an enum.

## API polish

- [ ] Consider adding `Color::from_hex` / `Color::try_from_hex` naming if it reads better than `rgb`.

## DOCX compatibility and XML correctness

- [ ] Add snapshot-style tests for generated XML parts.
  - `word/document.xml`
  - `word/styles.xml`
  - `docProps/core.xml`
  - `[Content_Types].xml`
- [ ] Open generated example files in Word, LibreOffice, and/or Google Docs and note any compatibility issues.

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
- [x] Add CI for formatting, tests, clippy, and docs.
- [ ] Add a minimal release checklist.
