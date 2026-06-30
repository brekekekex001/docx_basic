use std::{fs::File, io::Read};

pub fn docx_part(doc: &docx_basic::Docx, part_name: &str) -> String {
    let dir = tempfile::tempdir().expect("tempdir should be created");
    let path = dir.path().join("test.docx");

    doc.write_file(&path).expect("docx should write");

    let file = File::open(&path).expect("docx file should open");
    let mut archive = zip::ZipArchive::new(file).expect("docx should be a zip archive");

    let mut xml = String::new();
    archive
        .by_name(part_name)
        .unwrap_or_else(|_| panic!("part {part_name} should exist"))
        .read_to_string(&mut xml)
        .unwrap_or_else(|_| panic!("part {part_name} should be readable"));

    xml
}
