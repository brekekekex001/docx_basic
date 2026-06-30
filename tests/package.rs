#![allow(clippy::unwrap_used)]

mod common;
use common::docx_part;

use docx_basic::Docx;
use std::{fs::File, io::Read};

const REQUIRED_PARTS: [&str; 8] = [
    "[Content_Types].xml",
    "_rels/.rels",
    "docProps/core.xml",
    "docProps/app.xml",
    "word/document.xml",
    "word/styles.xml",
    "word/settings.xml",
    "word/_rels/document.xml.rels",
];

fn docx_archive(doc: &Docx) -> zip::ZipArchive<File> {
    let dir = tempfile::tempdir().expect("tempdir should be created");
    let path = dir.path().join("test.docx");

    doc.write_file(&path).expect("docx should write");

    let file = File::open(&path).expect("docx file should open");
    zip::ZipArchive::new(file).expect("docx should be a zip archive")
}

fn assert_well_formed_xml(xml: &str) {
    let parser = xml::reader::EventReader::from_str(xml);

    for event in parser {
        event.unwrap_or_else(|error| panic!("xml should be well formed: {error}"));
    }
}

#[test]
fn package_contains_required_parts() {
    let doc = Docx::new().paragraph("Hello");
    let mut archive = docx_archive(&doc);

    for required_part in REQUIRED_PARTS {
        let file = archive
            .by_name(required_part)
            .expect("required part should exist");
        assert!(
            file.is_file(),
            "required part should be a file: {required_part}"
        );
    }
}

#[test]
fn required_xml_parts_are_well_formed() {
    let doc = Docx::new()
        .title("A & B")
        .creator("<creator>")
        .paragraph("<hello & goodbye>");

    for part_name in REQUIRED_PARTS {
        let xml = docx_part(&doc, part_name);
        assert_well_formed_xml(&xml);
    }
}

#[test]
fn content_types_declares_required_parts() {
    let doc = Docx::new().paragraph("Hello");

    let content_types = docx_part(&doc, "[Content_Types].xml");

    assert!(content_types.contains(
        r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#
    ));
    assert!(content_types.contains(r#"<Default Extension="xml" ContentType="application/xml"/>"#));
    assert!(content_types.contains(r#"PartName="/word/document.xml""#));
    assert!(content_types.contains(r#"PartName="/word/styles.xml""#));
    assert!(content_types.contains(r#"PartName="/word/settings.xml""#));
    assert!(content_types.contains(r#"PartName="/docProps/core.xml""#));
    assert!(content_types.contains(r#"PartName="/docProps/app.xml""#));
}

#[test]
fn root_relationships_link_office_document_and_properties() {
    let doc = Docx::new().paragraph("Hello");

    let relationships = docx_part(&doc, "_rels/.rels");

    assert!(relationships.contains(r#"Target="word/document.xml""#));
    assert!(relationships.contains(r#"Target="docProps/core.xml""#));
    assert!(relationships.contains(r#"Target="docProps/app.xml""#));
    assert!(relationships.contains(
        r#"Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument""#
    ));
    assert!(relationships.contains(
        r#"Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties""#
    ));
    assert!(relationships.contains(
        r#"Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties""#
    ));
}

#[test]
fn document_relationships_link_styles_and_settings() {
    let doc = Docx::new().paragraph("Hello");

    let relationships = docx_part(&doc, "word/_rels/document.xml.rels");

    assert!(relationships.contains(r#"Target="styles.xml""#));
    assert!(relationships.contains(r#"Target="settings.xml""#));
    assert!(relationships.contains(
        r#"Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles""#
    ));
    assert!(relationships.contains(
        r#"Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings""#
    ));
}

#[test]
fn package_entries_are_readable() {
    let doc = Docx::new().paragraph("Hello");
    let mut archive = docx_archive(&doc);

    for part_name in REQUIRED_PARTS {
        let mut contents = String::new();

        archive
            .by_name(part_name)
            .unwrap_or_else(|_| panic!("part {part_name} should exist"))
            .read_to_string(&mut contents)
            .unwrap_or_else(|_| panic!("part {part_name} should be readable"));

        assert!(!contents.is_empty(), "part {part_name} should not be empty");
    }
}
