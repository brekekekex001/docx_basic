use jiff::Timestamp;

/// Core document metadata
///
/// `created` and `modified` are generated automatically by [`Docx`](crate::Docx)
/// unless explicitly set internally. The public v0.1 API exposes title and
/// creator only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    pub(crate) title: String,
    pub(crate) creator: String,
    pub(crate) created: Timestamp,
    pub(crate) modified: Timestamp,
}

impl Metadata {
    /// Creates empty metadata with current timestamps
    #[must_use]
    pub fn new() -> Self {
        let now = Timestamp::now();

        Self {
            title: String::new(),
            creator: String::new(),
            created: now,
            modified: now,
        }
    }
}

impl Default for Metadata {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use std::io::Read;

    #[test]
    fn writes_core_properties_metadata() {
        let mut output = std::io::Cursor::new(Vec::new());

        crate::Docx::new()
            .title("Test Document")
            .creator("docx_basic test")
            .write_writer(&mut output)
            .unwrap();

        output.set_position(0);
        let mut archive = zip::ZipArchive::new(output).unwrap();

        let mut core = String::new();
        archive
            .by_name("docProps/core.xml")
            .unwrap()
            .read_to_string(&mut core)
            .unwrap();

        assert!(core.contains("<dc:title>Test Document</dc:title>"));
        assert!(core.contains("<dc:creator>docx_basic test</dc:creator>"));
    }

    #[test]
    fn escapes_metadata() {
        let mut output = std::io::Cursor::new(Vec::new());

        crate::Docx::new()
            .title("<Test Document>")
            .creator("docx_basic test & example")
            .write_writer(&mut output)
            .unwrap();

        output.set_position(0);
        let mut archive = zip::ZipArchive::new(output).unwrap();

        let mut core = String::new();
        archive
            .by_name("docProps/core.xml")
            .unwrap()
            .read_to_string(&mut core)
            .unwrap();

        assert!(core.contains("<dc:title>&lt;Test Document&gt;</dc:title>"));
        assert!(core.contains("<dc:creator>docx_basic test &amp; example</dc:creator>"));
    }
}
