use crate::{Result, run::Run, xml_writer::WriteXml};
use std::io::Write;
use xml::writer::{EventWriter, XmlEvent};

/// A paragraph in the document body
///
/// Paragraphs contain runs. A paragraph may reference a paragraph style by ID.
/// Direct visual formatting is intentionally not exposed on paragraphs; define
/// formatting through [`ParagraphStyle`](crate::ParagraphStyle).
///
/// Rather than constructing paragraphs directly, use [`crate::Docx::paragraph_with`] to
/// create paragraphs with a closure and add them to the document automatically.
///
/// # Examples
///
/// ```
/// use docx_basic::Docx;
///
/// let doc = Docx::new().paragraph_with(|para| {
///     // para is a Paragraph object
///     para.push_text("Hello").run_with(|run| {
///         run.line_break().tab().push_text("World!")
///     })
/// });
/// assert!(doc.validate().is_ok());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Paragraph {
    /// The ID of the paragraph's style
    pub(crate) style: Option<String>,
    /// A vector of runs contained in the paragraph
    pub(crate) runs: Vec<Run>,
    /// Whether there should be a page break before the paragraph
    pub(crate) page_break_before: bool,
}

impl Paragraph {
    /// Creates an empty paragraph
    ///
    /// Generally you should use [`crate::Docx::paragraph_with`] to create paragraphs with a closure.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Paragraph};
    ///
    /// let doc = Docx::new().paragraph(Paragraph::new().push_text("Hello"));
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: None,
            runs: Vec::new(),
            page_break_before: false,
        }
    }

    /// Creates a paragraph containing one text run
    ///
    /// This is a convenience method for creating a paragraph with a single text run.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Paragraph};
    ///
    /// let doc = Docx::new().paragraph(Paragraph::text("Hello"));
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::new().run(Run::text(text))
    }

    /// Sets the paragraph's [`ParagraphStyle`](crate::ParagraphStyle) ID
    ///
    /// The style ID is validated when the document is built or written. If it does
    /// not match a valid style ID, the document will fail validation.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Paragraph, ParagraphStyle};
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style(ParagraphStyle::new("Heading1"))
    ///     .paragraph_with(|para| para.style("Heading1"));
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn style(mut self, style: impl Into<String>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Adds a run to this paragraph
    ///
    /// Generally you should use [`Self::run_with`] instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Run};
    ///
    /// let doc = Docx::new()
    ///     .paragraph_with(|para| para.run(Run::text("Hello, world")));
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn run(mut self, run: impl Into<Run>) -> Self {
        self.runs.push(run.into());
        self
    }

    /// Adds a text run to this paragraph
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .paragraph_with(|para| para.push_text("Hello, world"));
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn push_text(self, text: impl Into<String>) -> Self {
        self.run(Run::text(text))
    }

    /// Adds a text run to this paragraph with line breaks
    ///
    /// Line breaks are inserted at `\n` characters in the text. Trailing line breaks are removed.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .paragraph_with(|para| para.push_text_with_breaks("Hello,\nworld"));
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn push_text_with_breaks(self, text: impl AsRef<str>) -> Self {
        self.run(Run::text_with_breaks(text.as_ref()))
    }

    /// Causes this paragraph to begin on a new page
    ///
    /// This emits `w:pageBreakBefore` in the WordprocessingML paragraph properties.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .paragraph_with(|para| para.page_break_before());
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn page_break_before(mut self) -> Self {
        self.page_break_before = true;
        self
    }

    /// Adds a run to this paragraph using a builder function
    ///
    /// An empty run is created and passed to the builder function, which can then be modified.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .paragraph_with(|para| {
    ///         para.run_with(|run| { // run is the newly created Run
    ///             run.push_text("Hello, World!")
    ///         })
    ///     });
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn run_with<F>(self, func: F) -> Self
    where
        F: FnOnce(Run) -> Run,
    {
        let mut run = Run::new();

        run = func(run);

        self.run(run)
    }
}

impl From<&str> for Paragraph {
    fn from(value: &str) -> Self {
        Paragraph::text(value)
    }
}

impl From<String> for Paragraph {
    fn from(value: String) -> Self {
        Paragraph::text(value)
    }
}

impl WriteXml for Paragraph {
    fn write_xml<W: Write>(&self, writer: &mut EventWriter<W>) -> Result<()> {
        writer.write(XmlEvent::start_element("w:p"))?;

        if self.style.is_some() || self.page_break_before {
            writer.write(XmlEvent::start_element("w:pPr"))?;

            if let Some(style) = &self.style {
                writer.write(XmlEvent::start_element("w:pStyle").attr("w:val", style))?;
                writer.write(XmlEvent::end_element())?;
            }

            if self.page_break_before {
                writer.write(XmlEvent::start_element("w:pageBreakBefore"))?;
                writer.write(XmlEvent::end_element())?;
            }

            writer.write(XmlEvent::end_element())?;
        }

        for run in &self.runs {
            run.write_xml(writer)?;
        }

        writer.write(XmlEvent::end_element())?;

        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use super::*;
    use crate::xml_writer::write_to_string;

    #[test]
    fn paragraph_builds_correctly() {
        let para = Paragraph::new()
            .style("h1")
            .run("Test text")
            .page_break_before()
            .push_text("More test text");

        assert!(para.page_break_before);
        assert_eq!(para.style, Some("h1".to_string()));
    }

    #[test]
    fn paragraph_builts_from_text() {
        let para = Paragraph::text("Test text");

        assert_eq!(para.style, None);
    }

    #[test]
    fn writes_paragraph_with_text() {
        let paragraph = Paragraph::from("Hello");

        let xml = write_to_string(&paragraph).unwrap();

        assert!(xml.contains("<w:p>"));
        assert!(xml.contains("<w:r>"));
        assert!(xml.contains("<w:t>Hello</w:t>"));
    }

    #[test]
    fn writes_paragraph_style() {
        let paragraph = Paragraph::new().style("h1").push_text("Hello");

        let xml = write_to_string(&paragraph).unwrap();

        assert!(xml.contains(r#"<w:pStyle w:val="h1""#));
    }

    #[test]
    fn run_with_adds_built_run() {
        let paragraph = Paragraph::new().run_with(|r| r.push_text("Hello").tab());

        assert_eq!(paragraph.runs.len(), 1);
    }

    #[test]
    fn writes_runs_in_order() {
        let paragraph = Paragraph::new().run("One").run("Two");

        let xml = write_to_string(&paragraph).unwrap();

        assert!(xml.find("One").unwrap() < xml.find("Two").unwrap());
    }

    #[test]
    fn writes_page_break_before() {
        let paragraph = Paragraph::new().page_break_before();

        let xml = write_to_string(&paragraph).unwrap();

        assert!(xml.contains("<w:pageBreakBefore"));
    }

    #[test]
    fn writes_paragraph_with_text_with_breaks() {
        let paragraph = Paragraph::new().push_text_with_breaks("Hello\nWorld");

        let xml = write_to_string(&paragraph).unwrap();

        assert!(xml.contains("<w:t>Hello</w:t>"));
        assert!(xml.contains("<w:br />"));
        assert!(xml.contains("<w:t>World</w:t>"));
    }

    #[test]
    fn writes_paragraph_with_text_with_trailing_break() {
        let paragraph = Paragraph::new().push_text_with_breaks("Hello World\n");

        let xml = write_to_string(&paragraph).unwrap();

        assert!(xml.contains("<w:t>Hello World</w:t>"));
        assert!(!xml.contains("<w:br />"));
    }
}
