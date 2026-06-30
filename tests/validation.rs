#![allow(clippy::unwrap_used)]

mod common;
use docx_basic::Docx;

#[test]
fn fails_on_missing_paragraph_style() {
    let docx = Docx::new().paragraph_with(|para| para.push_text("Hello").style("h1"));
    assert!(matches!(
        docx.validate(),
        Err(docx_basic::DocxError::UndeclaredParagraphStyle(style)) if style == "h1"
    ));
}

#[test]
fn fails_on_missing_character_style() {
    let docx = Docx::new().paragraph_with(|para| para.run_with(|run| run.style("h1")));
    assert!(matches!(
        docx.validate(),
        Err(docx_basic::DocxError::UndeclaredCharacterStyle(style)) if style == "h1"
    ));
}

#[test]
fn fails_on_missing_paragraph_based_on_style() {
    let docx = Docx::new().paragraph_style_with("h1", |style| style.based_on("body"));
    assert!(matches!(
        docx.validate(),
        Err(docx_basic::DocxError::UndeclaredBaseParagraphStyle(style)) if style == "body"
    ));
}

#[test]
fn fails_on_missing_character_based_on_style() {
    let docx = Docx::new().character_style_with("em", |style| style.based_on("body"));
    assert!(matches!(
        docx.validate(),
        Err(docx_basic::DocxError::UndeclaredBaseCharacterStyle(style)) if style == "body"
    ));
}

#[test]
fn fails_on_missing_next_paragraph_style() {
    let docx = Docx::new().paragraph_style_with("h1", |style| style.next("h2"));
    assert!(matches!(
        docx.validate(),
        Err(docx_basic::DocxError::UndeclaredNextParagraphStyle(style)) if style == "h2"
    ));
}

#[test]
fn allows_normal() {
    let docx = Docx::new().paragraph_with(|para| para.style("Normal"));
    assert!(docx.validate().is_ok());
}

#[test]
fn fails_on_duplicate_paragraph_style_id() {
    let docx = Docx::new()
        .without_default_styles()
        .paragraph_style_with("body", |style| style.name("Body"))
        .paragraph_style_with("body", |style| style.name("Body copy"));

    assert!(matches!(
        docx.validate(),
        Err(docx_basic::DocxError::DuplicateParagraphStyleId(style)) if style == "body"
    ));
}

#[test]
fn fails_on_duplicate_character_style_id() {
    let docx = Docx::new()
        .character_style_with("em", |style| style.name("Emphasis"))
        .character_style_with("em", |style| style.name("Emphasis copy"));

    assert!(matches!(
        docx.validate(),
        Err(docx_basic::DocxError::DuplicateCharacterStyleId(style)) if style == "em"
    ));
}

#[test]
fn fails_when_paragraph_and_character_styles_share_id() {
    let docx = Docx::new()
        .paragraph_style_with("em", |style| style.name("Emphasis paragraph"))
        .character_style_with("em", |style| style.name("Emphasis character"));

    assert!(matches!(
        docx.validate(),
        Err(docx_basic::DocxError::DuplicateStyleId(style)) if style == "em"
    ));
}

#[test]
fn fails_on_no_default_styles_normal() {
    let docx = Docx::new()
        .without_default_styles()
        .paragraph_with(|para| para.style("Normal"));

    assert!(matches!(
        docx.validate(),
        Err(docx_basic::DocxError::UndeclaredParagraphStyle(style)) if style == "Normal"
    ));
}

#[test]
fn write_file_fails_validation_for_missing_style() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("invalid.docx");

    let result = docx_basic::Docx::new()
        .paragraph_with(|p| p.style("missing").push_text("Hello"))
        .write_file(&path);

    assert!(matches!(
        result,
        Err(docx_basic::DocxError::UndeclaredParagraphStyle(style)) if style == "missing"
    ));

    assert!(!path.exists());
}

#[test]
fn valid_document_validates_and_writes() {
    let docx = Docx::new()
        .paragraph_style_with("h1", |style| {
            style
                .run_properties_with(|props| props.bold(true))
                .paragraph_properties_with(|props| {
                    props.alignment(docx_basic::Alignment::Justified)
                })
        })
        .character_style_with("em", |style| {
            style.run_properties_with(|props| props.italic(true))
        })
        .paragraph_with(|para| {
            para.style("h1")
                .run_with(|run| run.style("em").push_text("Test document"))
        });
    assert!(docx.validate().is_ok());

    let styles = common::docx_part(&docx, "word/styles.xml");
    assert!(styles.contains(r#"<w:style w:type="paragraph" w:styleId="h1""#));
    assert!(styles.contains(r#"<w:style w:type="character" w:styleId="em""#));

    let content = common::docx_part(&docx, "word/document.xml");
    assert!(content.contains(r#"<w:rStyle w:val="em""#));
    assert!(content.contains(r#"<w:pStyle w:val="h1""#));
}
