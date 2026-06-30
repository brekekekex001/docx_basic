# docx_basic

`docx_basic` is a minimal, style-first Rust library for generating simple `.docx` files.

It is **write-only**: it creates new DOCX documents, but does not read, inspect, or modify existing `.docx` files. The crate intentionally supports a small subset of WordprocessingML so the API can stay compact and predictable.

## Features

`docx_basic` currently supports:

- creating DOCX files;
- paragraphs and runs;
- text, tabs, and line breaks;
- paragraph styles and character styles;
- document default paragraph/run properties;
- basic document metadata;
- a single section;
- page size, margins, and orientation;
- strongly typed measurement units such as `Inches`, `Mm`, `Points`, `Twips`, and `HalfPoints`;
- validation of style references before writing.

Formatting is deliberately style-first. Direct visual formatting on document content is not exposed; define formatting in styles, then reference those styles from paragraphs and runs.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
docx_basic = "0.1"
```

In Rust code, the crate is imported as `docx_basic`:

```rust
use docx_basic::Docx;
```

## Quick start

```rust
use docx_basic::Docx;

fn main() -> docx_basic::Result<()> {
    Docx::new()
        .paragraph("Hello from docx-basic.")
        .write_file("hello.docx")?;

    Ok(())
}
```

## Styled document

Styles are declared on the document and then referenced by ID from paragraphs or runs.

```rust
use docx_basic::{Color, Docx, ParagraphStyle, Points};

fn main() -> docx_basic::Result<()> {
    Docx::new()
        .title("Styled example")
        .creator("docx-basic")
        .paragraph_style_with("h1", |style| {
            style
                .name("Heading 1")
                .run_properties_with(|run| {
                    run.bold(true)
                        .font("Times New Roman")
                        .size(Points(18.0))
                        .color(Color::rgb("A00000"))
                })
        })
        .paragraph_style_with("body", |style| {
            style
                .name("Body")
                .run_properties_with(|run| run.font("Arial").size(Points(12.0)))
        })
        .paragraph_with(|p| p.style("h1").push_text("Hello"))
        .paragraph_with(|p| p.style("body").push_text("This paragraph uses the body style."))
        .write_file("styled.docx")?;

    Ok(())
}
```

## Character styles

Character styles define reusable run-level formatting for inline text. Declare them on the document, then reference them from individual runs.

```rust
use docx_basic::{Color, Docx, Points};

fn main() -> docx_basic::Result<()> {
    Docx::new()
        .character_style_with("emphasis", |style| {
            style
                .name("Emphasis")
                .run_properties_with(|run| run.italic(true))
        })
        .character_style_with("code", |style| {
            style
                .name("Code")
                .run_properties_with(|run| {
                    run.font("Courier New")
                        .size(Points(10.0))
                        .color(Color::rgb("333333"))
                })
        })
        .paragraph_with(|p| {
            p.push_text("Use ")
                .run_with(|r| r.style("emphasis").push_text("character styles"))
                .push_text(" for inline formatting, including ")
                .run_with(|r| r.style("code").push_text("code-like text"))
                .push_text(".")
        })
        .write_file("character-styles.docx")?;

    Ok(())
}
```

## Runs, tabs, and line breaks

A paragraph can contain one or more runs. Runs can contain text, tabs, and line breaks.

```rust
use docx_basic::Docx;

fn main() -> docx_basic::Result<()> {
    Docx::new()
        .paragraph_with(|p| {
            p.run_with(|r| {
                r.push_text("Name")
                    .tab()
                    .push_text("docx-basic")
                    .line_break()
                    .push_text("A small DOCX writer")
            })
        })
        .write_file("runs.docx")?;

    Ok(())
}
```

## Paragraph properties

Paragraph-level formatting is defined in paragraph styles. You can configure alignment, indentation, spacing, tab stops, keep-with-next, and page-break-before behavior.

Paragraphs can also be styled with character styles.

```rust
use docx_basic::{Alignment, Docx, Inches, LineSpacing, Points, TabStop};

fn main() -> docx_basic::Result<()> {
    Docx::new()
        .paragraph_style_with("heading", |style| {
            style
                .name("Heading")
                .paragraph_properties_with(|paragraph| {
                    paragraph
                        .alignment(Alignment::Center)
                        .spacing_with(|spacing| spacing.before(Points(12.0)).after(Points(6.0)))
                        .keep_next(true)
                })
                .run_properties_with(|run| {
                    run.bold(true)
                })
        })
        .paragraph_style_with("body", |style| {
            style
                .name("Body")
                .paragraph_properties_with(|paragraph| {
                    paragraph
                        .indent_with(|indent| indent.start(Inches(0.25)).first_line(Inches(0.25)))
                        .spacing_with(|spacing| {
                            spacing
                                .after(Points(6.0))
                                .line_spacing(LineSpacing::multiple(1.15))
                        })
                        .tab_stop(TabStop::left(Inches(2.0)))
                })
        })
        .paragraph_with(|p| p.style("heading").push_text("Paragraph formatting"))
        .paragraph_with(|p| p.style("body").push_text("Indented body text with spacing."))
        .paragraph_with(|p| p.page_break_before().style("heading").push_text("New page"))
        .write_file("paragraph-properties.docx")?;

    Ok(())
}
```

## Page setup

`docx_basic` supports a single section with configurable page size, orientation, and margins.

```rust
use docx_basic::{Docx, Inches, PageMargins, PageSize, SectionProperties};

fn main() -> docx_basic::Result<()> {
    Docx::new()
        .section(
            SectionProperties::new()
                .page_size(PageSize::a5().landscape())
                .page_margins(
                    PageMargins::all(Inches(0.75))
                        .top(Inches(1.0))
                        .bottom(Inches(1.0)),
                ),
        )
        .paragraph("A5 landscape document")
        .write_file("page-setup.docx")?;

    Ok(())
}
```

## Document defaults and reusable styles

You can set document-wide defaults through a custom `StyleCollection`, then add reusable paragraph and character styles on top.

```rust
use docx_basic::{Color, Docx, ParagraphStyle, Points, StyleCollection};

fn main() -> docx_basic::Result<()> {
    let styles = StyleCollection::new()
        .default_run_properties_with(|run| run.font("Lato").size(Points(12.0)))
        .paragraph_style(
            ParagraphStyle::new("subtitle")
                .name("Subtitle")
                .run_properties_with(|run| {
                    run.italic(true)
                        .size(Points(14.0))
                        .color(Color::rgb("555555"))
                }),
        );

    Docx::new()
        .styles(styles)
        .title("Reusable styles")
        .paragraph_with(|p| p.style("subtitle").push_text("A reusable subtitle style"))
        .paragraph("This paragraph uses the document default run properties.")
        .write_file("defaults.docx")?;

    Ok(())
}
```

## Validation

Most construction methods are infallible. Validation happens when calling `validate`, `write_file`, or `write_writer`.

Style IDs must be unique. Two paragraph styles cannot share an ID, two character styles cannot share an ID, and a paragraph style and character style cannot share the same ID.

For example, this document fails because it references a paragraph style that was never declared:

```rust
use docx_basic::{Docx, DocxError};

fn main() {
    let result = Docx::new()
        .paragraph_with(|p| p.style("missing-style").push_text("Hello"))
        .validate();

    assert!(matches!(
        result,
        Err(DocxError::UndeclaredParagraphStyle(_))
    ));
}
```

The built-in `Normal` paragraph style is available by default:

```rust
use docx_basic::Docx;

let doc = Docx::new()
    .paragraph_with(|p| p.style("Normal").push_text("Hello"));

assert!(doc.validate().is_ok());
```

If you want full control over styles, you can start without default styles:

```rust
use docx_basic::Docx;

let doc = Docx::new()
    .without_default_styles()
    .paragraph("No explicit style reference here, so this is still valid.");

assert!(doc.validate().is_ok());
```

## Measurement units

WordprocessingML uses units such as twips and half-points. `docx_basic` exposes those raw units, but also provides ergonomic conversions from common units.

```rust
use docx_basic::{HalfPoints, Inches, Mm, Points, Twips};

assert_eq!(Twips::from(Inches(1.0)).get(), 1440);
assert_eq!(Twips::from(Mm(10.0)).get(), 567);
assert_eq!(HalfPoints::from(Points(12.0)).get(), 24);
```

Conversions from floating-point units panic for values that cannot represent meaningful document measurements, such as `NaN`, infinity, negative values, or values too large for the target unit.

## Limitations

`docx_basic` is intentionally small. Version `0.1` does not support:

- reading existing DOCX files;
- editing existing DOCX files;
- tables;
- images;
- headers or footers;
- footnotes or endnotes;
- multiple sections;
- direct per-paragraph or per-run visual formatting outside styles;
- automatic validation of every possible WordprocessingML constraint.

Some values, such as style IDs and color strings, are emitted as supplied. Invalid values may produce a document that word processors reject or repair.

## Examples

The repository includes runnable examples:

```sh
cargo run --example hello
cargo run --example hello_styles
cargo run --example validation_failure
```

Generated files are written under `target/docx-basic-output/`.

## License

This project is licensed under the MIT license. See [`LICENSE`](LICENSE).
