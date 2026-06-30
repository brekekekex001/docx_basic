use crate::docx::metadata::Metadata;
use crate::{
    Block, Docx, Paragraph, Result,
    docx::parts::{
        app_properties_xml, content_types_xml, document_relationships_xml, root_relationships_xml,
        settings_xml,
    },
    xml_writer::WriteXml,
};
use std::{
    fs::File,
    io::{Seek, Write},
    path::Path,
};
use xml::writer::{EmitterConfig, XmlEvent};
use zip::{ZipWriter, write::SimpleFileOptions};

impl Docx {
    /// Writes this document to a `.docx` file
    ///
    /// This validates and builds the document automatically.
    ///
    /// For more details on validation, see [`Docx::validate`].
    ///
    /// # Errors
    ///
    /// If the document is invalid, this will return [`crate::DocxError`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new();
    /// assert!(doc.write_file("output.docx").is_ok());
    /// ```
    pub fn write_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        self.validate()?;

        let file = File::create(path)?;
        self.write_writer(file)
    }

    /// Writes this document as a `.docx` package to any writable and seekable
    /// output.
    ///
    /// This is useful for tests and for callers who want to write to an
    /// in-memory buffer.
    ///
    /// For more details on validation, see [`Docx::validate`].
    ///
    /// # Errors
    ///
    /// Returns an error if validation fails, if XML serialization fails, or if
    /// the ZIP package cannot be written.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    /// use std::io::Cursor;
    ///
    /// let doc = Docx::new();
    /// let mut output = Cursor::new(Vec::new());
    /// assert!(doc.write_writer(&mut output).is_ok());
    /// ```
    pub fn write_writer<W: Write + Seek>(&self, output: W) -> Result<()> {
        self.validate()?;

        let mut zip = ZipWriter::new(output);
        let options = SimpleFileOptions::default();

        write_zip_entry(
            &mut zip,
            options,
            "[Content_Types].xml",
            &content_types_xml(),
        )?;
        write_zip_entry(&mut zip, options, "_rels/.rels", &root_relationships_xml())?;
        write_zip_entry(
            &mut zip,
            options,
            "docProps/core.xml",
            &core_properties_xml(&self.metadata)?,
        )?;
        write_zip_entry(&mut zip, options, "docProps/app.xml", &app_properties_xml())?;

        write_zip_entry(
            &mut zip,
            options,
            "word/document.xml",
            &self.document_xml()?,
        )?;
        write_zip_entry(&mut zip, options, "word/styles.xml", &self.styles_xml()?)?;
        write_zip_entry(&mut zip, options, "word/settings.xml", &settings_xml())?;
        write_zip_entry(
            &mut zip,
            options,
            "word/_rels/document.xml.rels",
            &document_relationships_xml(),
        )?;

        zip.finish()?;

        Ok(())
    }

    pub(crate) fn write_document_xml<W: std::io::Write>(&self, output: W) -> Result<()> {
        let mut writer = EmitterConfig::new()
            .perform_indent(false)
            .write_document_declaration(true)
            .create_writer(output);

        writer.write(
            XmlEvent::start_element("w:document")
                .attr(
                    "xmlns:w",
                    "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
                )
                .attr(
                    "xmlns:r",
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
                ),
        )?;

        writer.write(XmlEvent::start_element("w:body"))?;

        if self.blocks.is_empty() {
            Paragraph::new().write_xml(&mut writer)?;
        } else {
            for block in &self.blocks {
                match block {
                    Block::Paragraph(paragraph) => paragraph.write_xml(&mut writer)?,
                }
            }
        }

        self.section.write_xml(&mut writer)?;

        writer.write(XmlEvent::end_element())?; // w:body
        writer.write(XmlEvent::end_element())?; // w:document

        Ok(())
    }

    pub(crate) fn document_xml(&self) -> Result<String> {
        let mut output = Vec::new();
        self.write_document_xml(&mut output)?;

        Ok(String::from_utf8(output).expect("XML writer should produce UTF-8"))
    }

    pub(crate) fn styles_xml(&self) -> Result<String> {
        let mut output = Vec::new();

        let mut writer = xml::writer::EmitterConfig::new()
            .perform_indent(false)
            .write_document_declaration(true)
            .create_writer(&mut output);

        self.styles.write_xml(&mut writer)?;

        Ok(String::from_utf8(output).expect("XML writer should produce UTF-8"))
    }
}

fn core_properties_xml(metadata: &Metadata) -> Result<String> {
    let mut output = Vec::new();

    let mut writer = xml::writer::EmitterConfig::new()
        .perform_indent(false)
        .write_document_declaration(true)
        .create_writer(&mut output);

    writer.write(
        xml::writer::XmlEvent::start_element("cp:coreProperties")
            .attr(
                "xmlns:cp",
                "http://schemas.openxmlformats.org/package/2006/metadata/core-properties",
            )
            .attr("xmlns:dc", "http://purl.org/dc/elements/1.1/")
            .attr("xmlns:dcterms", "http://purl.org/dc/terms/")
            .attr("xmlns:dcmitype", "http://purl.org/dc/dcmitype/")
            .attr("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"),
    )?;

    write_text_element(&mut writer, "dc:title", &metadata.title)?;
    write_text_element(&mut writer, "dc:creator", &metadata.creator)?;
    write_text_element(&mut writer, "cp:lastModifiedBy", &metadata.creator)?;

    let created = metadata.created.to_string();
    let modified = metadata.modified.to_string();

    writer.write(
        xml::writer::XmlEvent::start_element("dcterms:created").attr("xsi:type", "dcterms:W3CDTF"),
    )?;
    writer.write(xml::writer::XmlEvent::characters(&created))?;
    writer.write(xml::writer::XmlEvent::end_element())?;

    writer.write(
        xml::writer::XmlEvent::start_element("dcterms:modified").attr("xsi:type", "dcterms:W3CDTF"),
    )?;
    writer.write(xml::writer::XmlEvent::characters(&modified))?;
    writer.write(xml::writer::XmlEvent::end_element())?;

    writer.write(xml::writer::XmlEvent::end_element())?;

    Ok(String::from_utf8(output).expect("XML writer should produce UTF-8"))
}

fn write_text_element<W: Write>(
    writer: &mut xml::writer::EventWriter<W>,
    name: &str,
    value: &str,
) -> Result<()> {
    writer.write(xml::writer::XmlEvent::start_element(name))?;
    writer.write(xml::writer::XmlEvent::characters(value))?;
    writer.write(xml::writer::XmlEvent::end_element())?;

    Ok(())
}

fn write_zip_entry<W: Write + Seek>(
    zip: &mut ZipWriter<W>,
    options: SimpleFileOptions,
    name: &str,
    contents: &str,
) -> Result<()> {
    zip.start_file(name, options)?;
    zip.write_all(contents.as_bytes())?;
    Ok(())
}
