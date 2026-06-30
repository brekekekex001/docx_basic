#[allow(clippy::unwrap_used)]
#[cfg(test)]
pub mod test {
    use crate::{Color, Docx, DocxError, PageSize, Paragraph, SectionProperties, StyleCollection};

    #[test]
    fn docx_builds_correctly() {
        let docx = Docx::new()
            .title("Test document")
            .creator("docx_basic")
            .paragraph(Paragraph::text("Test paragraph"));

        assert_eq!(docx.metadata.title, "Test document");
        assert_eq!(docx.metadata.creator, "docx_basic");
    }

    #[test]
    fn replacing_style_collection() {
        let styles = StyleCollection::empty();
        let doc = Docx::new().styles(styles);

        assert!(!doc.styles.has_paragraph_style("Normal"));
    }

    #[test]
    fn without_default_styles_removes_normal() {
        let doc = Docx::new().without_default_styles();

        assert!(!doc.styles.has_paragraph_style("Normal"));
    }

    #[test]
    fn paragraph_style_with_adds_style() {
        let doc = Docx::new().paragraph_style_with("h1", |s| s.name("Heading 1"));

        assert!(doc.validate().is_ok());
        assert!(doc.styles.has_paragraph_style("h1"));
    }

    #[test]
    fn character_style_with_adds_style() {
        let doc = Docx::new().character_style_with("em", |s| s.name("Emphasis"));

        assert!(doc.validate().is_ok());
        assert!(doc.styles.has_character_style("em"));
    }

    #[test]
    fn paragraph_with_adds_paragraph() {
        let doc = Docx::new().paragraph_with(|p| p.push_text("Hello"));

        assert_eq!(doc.blocks.len(), 1);
    }

    #[test]
    fn declared_paragraph_style_validates() {
        let doc = Docx::new()
            .paragraph_style(crate::ParagraphStyle::new("minister"))
            .paragraph(
                Paragraph::new()
                    .style("minister")
                    .push_text("The Lord be with you."),
            );

        assert!(doc.validate().is_ok());
    }

    #[test]
    fn undeclared_paragraph_style_fails_validation() {
        let doc = Docx::new().paragraph(Paragraph::new().style("missing").push_text("Hello"));

        assert!(matches!(
            doc.validate(),
            Err(DocxError::UndeclaredParagraphStyle(style)) if style == "missing"
        ));
    }

    #[test]
    fn undeclared_character_style_fails_validation() {
        let doc = Docx::new()
            .paragraph(Paragraph::new().run(crate::Run::new().style("missing").push_text("Hello")));

        assert!(matches!(
            doc.validate(),
            Err(DocxError::UndeclaredCharacterStyle(style)) if style == "missing"
        ));
    }

    #[test]
    fn paragraph_style_based_on_does_exist() {
        let doc = Docx::new()
            .paragraph_style(crate::ParagraphStyle::new("parent"))
            .paragraph_style(crate::ParagraphStyle::new("child").based_on("parent"));

        assert!(doc.validate().is_ok());
    }

    #[test]
    fn paragraph_style_based_on_must_exist() {
        let doc =
            Docx::new().paragraph_style(crate::ParagraphStyle::new("child").based_on("missing"));

        assert!(matches!(
            doc.validate(),
            Err(DocxError::UndeclaredBaseParagraphStyle(style)) if style == "missing"
        ));
    }

    #[test]
    fn paragraph_style_next_does_exist() {
        let doc = Docx::new()
            .paragraph_style(crate::ParagraphStyle::new("normal"))
            .paragraph_style(crate::ParagraphStyle::new("heading").next("normal"));

        assert!(doc.validate().is_ok());
    }

    #[test]
    fn paragraph_style_next_must_exist() {
        let doc =
            Docx::new().paragraph_style(crate::ParagraphStyle::new("heading").next("missing"));

        assert!(matches!(
            doc.validate(),
            Err(DocxError::UndeclaredNextParagraphStyle(style)) if style == "missing"
        ));
    }

    #[test]
    fn default_normal_style_exists() {
        let doc = Docx::new().paragraph(Paragraph::new().style("Normal").push_text("Hello"));

        assert!(doc.validate().is_ok());
    }

    #[test]
    fn paragraph_style_color_validates() {
        let doc = Docx::new().paragraph_style_with("body", |style| {
            style.run_properties_with(|props| props.color(Color::rgb("FF0000")))
        });

        assert!(doc.validate().is_ok());
    }

    #[test]
    fn paragraph_style_color_fails_validation() {
        let doc = Docx::new().paragraph_style_with("body", |style| {
            style.run_properties_with(|props| props.color(Color::rgb("GF0000")))
        });

        assert!(matches!(doc.validate(), Err(DocxError::InvalidColor(color)) if color == "GF0000"));
    }

    #[test]
    fn paragraph_style_color_length_fails_validation() {
        let doc = Docx::new().paragraph_style_with("body", |style| {
            style.run_properties_with(|props| props.color(Color::rgb("FF00000")))
        });

        assert!(
            matches!(doc.validate(), Err(DocxError::InvalidColor(color)) if color == "FF00000")
        );
    }

    #[test]
    fn paragraph_style_color_name_fails_validation() {
        let doc = Docx::new().paragraph_style_with("body", |style| {
            style.run_properties_with(|props| props.color(Color::rgb("red")))
        });

        assert!(matches!(doc.validate(), Err(DocxError::InvalidColor(color)) if color == "red"));
    }

    #[test]
    fn run_style_color_fails_validation() {
        let doc = Docx::new().paragraph_style_with("body", |style| {
            style.run_properties_with(|props| props.color(Color::rgb("GF0000")))
        });

        assert!(matches!(doc.validate(), Err(DocxError::InvalidColor(color)) if color == "GF0000"));
    }

    #[test]
    fn run_style_color_validates() {
        let doc = Docx::new().character_style_with("FF0000", |style| {
            style.run_properties_with(|props| props.color(Color::rgb("FF0000")))
        });

        assert!(doc.validate().is_ok());
    }

    #[test]
    fn color_leading_hash_invalidates() {
        let doc = Docx::new().character_style_with("FF0000", |style| {
            style.run_properties_with(|props| props.color(Color::rgb("#FF0000")))
        });

        assert!(
            matches!(doc.validate(), Err(DocxError::InvalidColor(color)) if color == "#FF0000")
        );
    }

    #[test]
    fn new_docx_validates() {
        assert!(Docx::new().validate().is_ok());
    }

    #[test]
    fn empty_docx_writes_empty_paragraph() {
        let xml = Docx::new().document_xml().unwrap();

        assert!(xml.contains("<w:p"));
        assert!(!xml.contains("<w:t"));
    }

    #[test]
    fn new_docx_has_empty_title_and_creator() {
        let doc = Docx::new();

        assert_eq!(doc.metadata.title, "");
        assert_eq!(doc.metadata.creator, "");
    }

    #[test]
    fn new_docx_has_created_and_modified_timestamps() {
        let doc = Docx::new();

        assert!(doc.metadata.created <= doc.metadata.modified);
    }

    #[test]
    fn section_sets_page_properties() {
        let doc =
            Docx::new().section(SectionProperties::new().page_size(PageSize::a5().landscape()));

        let xml = doc.document_xml().unwrap();

        assert!(xml.contains(r#"w:orient="landscape""#));
    }

    #[test]
    fn writes_docx_package_with_required_parts() {
        let mut output = std::io::Cursor::new(Vec::new());

        Docx::new()
            .paragraph("Hello")
            .write_writer(&mut output)
            .expect("DOCX should write");

        output.set_position(0);

        let mut archive = zip::ZipArchive::new(output).expect("output should be a ZIP");

        let mut names = Vec::new();

        for index in 0..archive.len() {
            let file = archive.by_index(index).expect("ZIP entry should exist");
            names.push(file.name().to_string());
        }

        assert!(names.contains(&"[Content_Types].xml".to_string()));
        assert!(names.contains(&"_rels/.rels".to_string()));
        assert!(names.contains(&"docProps/core.xml".to_string()));
        assert!(names.contains(&"docProps/app.xml".to_string()));
        assert!(names.contains(&"word/document.xml".to_string()));
        assert!(names.contains(&"word/styles.xml".to_string()));
        assert!(names.contains(&"word/settings.xml".to_string()));
        assert!(names.contains(&"word/_rels/document.xml.rels".to_string()));
    }

    #[test]
    fn docx_package_contains_document_text() {
        use std::io::Read;

        let mut output = std::io::Cursor::new(Vec::new());

        Docx::new()
            .paragraph("Hello")
            .write_writer(&mut output)
            .expect("DOCX should write");

        output.set_position(0);

        let mut archive = zip::ZipArchive::new(output).expect("output should be a ZIP");

        let mut document_xml = String::new();

        archive
            .by_name("word/document.xml")
            .expect("document.xml should exist")
            .read_to_string(&mut document_xml)
            .expect("document.xml should be readable");

        assert!(document_xml.contains("<w:t>Hello</w:t>"));
    }

    #[test]
    fn writes_docx_file() {
        let dir = tempfile::tempdir().expect("tempdir should be created");
        let path = dir.path().join("hello.docx");

        Docx::new()
            .paragraph("Hello")
            .write_file(&path)
            .expect("DOCX should write");

        assert!(path.exists());
        assert!(path.metadata().expect("metadata should exist").len() > 0);
    }
}
