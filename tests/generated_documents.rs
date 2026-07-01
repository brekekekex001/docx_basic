#![allow(clippy::unwrap_used)]

mod common;
use common::docx_part;
use docx_basic::Inches;

#[test]
fn generated_minimal_paragraph() {
    let docx = docx_basic::Docx::new().paragraph_with(|para| para.push_text("Hello"));

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains("<w:p"));
    assert!(document.contains("<w:r"));
    assert!(document.contains("<w:t>Hello</w:t>"));
}

#[test]
fn generated_empty_document() {
    let docx = docx_basic::Docx::new();

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains("<w:body>"));
    assert!(document.contains("<w:p />"));
}

#[test]
fn generated_styled_paragraph() {
    let docx = docx_basic::Docx::new()
        .paragraph_style_with("h1", |style| {
            style.paragraph_properties_with(|props| props.alignment(docx_basic::Alignment::Center))
        })
        .paragraph_with(|para| para.push_text("Hello").style("h1"));

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains(r#"<w:p><w:pPr><w:pStyle w:val="h1""#));
}

#[test]
fn generated_styled_run() {
    let docx = docx_basic::Docx::new()
        .character_style_with("em", |style| {
            style.run_properties_with(|props| props.italic(true))
        })
        .paragraph_with(|para| para.run_with(|run| run.style("em").push_text("Hello")));

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains(r#"<w:r><w:rPr><w:rStyle w:val="em""#));
}

#[test]
fn generates_tab() {
    let docx = docx_basic::Docx::new()
        .paragraph_with(|para| para.run_with(|run| run.push_text("Hello").tab()));

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains("<w:tab />"));
}

#[test]
fn generates_line_break() {
    let docx = docx_basic::Docx::new()
        .paragraph_with(|para| para.run_with(|run| run.push_text("Hello").line_break()));

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains("<w:br />"));
}

#[test]
fn converts_line_break_to_break() {
    let docx = docx_basic::Docx::new()
        .paragraph_with(|para| para.run(docx_basic::Run::text_with_breaks("Hello\nworld")));

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains("<w:t>Hello</w:t><w:br /><w:t>world</w:t>"));
}

#[test]
fn converts_line_break_to_break_directly() {
    let docx =
        docx_basic::Docx::new().paragraph_with(|para| para.push_text_with_breaks("Hello\nworld"));

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains("<w:t>Hello</w:t><w:br /><w:t>world</w:t>"));
}

#[test]
fn generates_section_with_margins() {
    let docx = docx_basic::Docx::new().section(
        docx_basic::SectionProperties::new()
            .page_size(docx_basic::PageSize::a5())
            .page_margins(docx_basic::PageMargins::all(Inches(2.0))),
    );

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains("<w:pgSz"));
    assert!(document.contains(r#"w:w="8391""#));
    assert!(document.contains(r#"w:h="11906""#));
    assert!(document.contains("<w:pgMar"));
    assert!(document.contains(r#"w:top="2880""#));
    assert!(document.contains(r#"w:right="2880""#));
    assert!(document.contains(r#"w:bottom="2880""#));
    assert!(document.contains(r#"w:left="2880""#));
}

#[test]
fn generates_landscape_section() {
    let docx = docx_basic::Docx::new().section(
        docx_basic::SectionProperties::new().page_size(docx_basic::PageSize::a5().landscape()),
    );

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains(r#"w:orient="landscape""#));
    assert!(document.contains(r#"w:w="11906""#));
    assert!(document.contains(r#"w:h="8391""#));
}

#[test]
fn generates_metadata() {
    let docx = docx_basic::Docx::new()
        .title("Test document")
        .creator("docx_basic test");

    let document = docx_part(&docx, "docProps/core.xml");

    assert!(document.contains("<dc:title>Test document</dc:title>"));
    assert!(document.contains("<dc:creator>docx_basic test</dc:creator>"));
}

#[test]
fn escapes_metadata() {
    let docx = docx_basic::Docx::new().title("A & B").creator("<creator>");

    let core = docx_part(&docx, "docProps/core.xml");

    assert!(core.contains("<dc:title>A &amp; B</dc:title>"));
    assert!(core.contains("<dc:creator>&lt;creator&gt;</dc:creator>"));
}

#[test]
fn paragraph_style_is_written_to_styles_xml() {
    let docx = docx_basic::Docx::new().paragraph_style_with("h1", |style| {
        style
            .name("Heading 1")
            .run_properties_with(|run| run.bold(true))
    });

    let styles = docx_part(&docx, "word/styles.xml");

    assert!(styles.contains(r#"w:type="paragraph""#));
    assert!(styles.contains(r#"w:styleId="h1""#));
    assert!(styles.contains(r#"w:name w:val="Heading 1""#));
    assert!(styles.contains("<w:b"));
}

#[test]
fn character_style_is_written_to_styles_xml() {
    let docx = docx_basic::Docx::new().character_style_with("em", |style| {
        style
            .name("Emphasis")
            .run_properties_with(|run| run.italic(true))
    });

    let styles = docx_part(&docx, "word/styles.xml");

    assert!(styles.contains(r#"w:type="character""#));
    assert!(styles.contains(r#"w:styleId="em""#));
    assert!(styles.contains("<w:i"));
}

#[test]
fn document_defaults_are_written_to_styles_xml() {
    let styles = docx_basic::StyleCollection::new()
        .default_run_properties_with(|run| run.font("Arial").size(docx_basic::Points(12.0)));

    let docx = docx_basic::Docx::new().styles(styles);

    let styles_xml = docx_part(&docx, "word/styles.xml");

    assert!(styles_xml.contains("<w:docDefaults>"));
    assert!(styles_xml.contains(r#"w:ascii="Arial""#));
    assert!(styles_xml.contains(r#"w:sz w:val="24""#));
}

#[test]
fn default_paragraph_properties_are_written_to_styles_xml() {
    let styles = docx_basic::StyleCollection::new().default_paragraph_properties_with(|props| {
        props.alignment(docx_basic::Alignment::Justified)
    });

    let docx = docx_basic::Docx::new().styles(styles);

    let styles_xml = docx_part(&docx, "word/styles.xml");

    assert!(styles_xml.contains("<w:docDefaults>"));
    assert!(styles_xml.contains(r#"<w:jc w:val="both""#));
}

#[test]
fn document_escapes_text() {
    let docx = docx_basic::Docx::new().paragraph("<hello & goodbye>");

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains("&lt;hello &amp; goodbye&gt;"));
}

#[test]
fn empty_document_writes_empty_paragraph() {
    let docx = docx_basic::Docx::new();

    let document = docx_part(&docx, "word/document.xml");

    assert!(document.contains("<w:body><w:p />"));
}

#[test]
fn write_file_creates_docx_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hello.docx");

    docx_basic::Docx::new()
        .paragraph("Hello")
        .write_file(&path)
        .unwrap();

    assert!(path.exists());
    assert!(path.metadata().unwrap().len() > 0);
}
