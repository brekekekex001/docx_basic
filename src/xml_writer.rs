use crate::Result;
use std::io::Write;
use xml::writer::EventWriter;

/// Private trait for writing complete XML elements
///
/// This trait is deliberately crate-private. It is an internal implementation
/// detail, not an extension point for downstream users.
pub(crate) trait WriteXml {
    fn write_xml<W: Write>(&self, writer: &mut EventWriter<W>) -> Result<()>;
}

#[cfg(test)]
/// Writes an XML value to a string for unit tests.
pub(crate) fn write_to_string<T: WriteXml>(value: &T) -> Result<String> {
    let mut buffer = Vec::new();

    let mut writer = xml::writer::EmitterConfig::new()
        .perform_indent(false)
        .write_document_declaration(false)
        .create_writer(&mut buffer);

    value.write_xml(&mut writer)?;

    Ok(String::from_utf8(buffer).expect("XML writer should produce UTF-8"))
}
