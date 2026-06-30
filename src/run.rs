use crate::{Result, xml_writer::WriteXml};
use std::io::Write;
use xml::writer::{EventWriter, XmlEvent};

/// A run of inline content inside a paragraph
///
/// Runs may contain text, tabs, and line breaks. Runs may also reference a
/// character style by ID. A paragraph may contain any number of runs.
///
/// Direct visual formatting is intentionally not exposed on runs. Define
/// formatting through [`CharacterStyle`](crate::CharacterStyle) instead.
///
/// Runs may be converted from [`String`] or [`&str`] using the [`From`] trait.
///
/// If preserving line breaks is desired, use [`Run::text_with_breaks`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Run {
    pub(crate) style: Option<String>,
    pub(crate) children: Vec<RunChild>,
}

/// A child item inside a [`Run`]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunChild {
    /// A text node
    Text(String),

    /// A WordprocessingML tab
    Tab,

    /// A line break
    Break,
}

impl Run {
    /// Creates an empty run
    ///
    /// You will normally want to use [`Run::text`] or [`Run::text_with_breaks`] instead,
    /// or construct a run with [`Paragraph::run_with`][crate::Paragraph::run_with].
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Run;
    /// let run = Run::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self {
            style: None,
            children: Vec::new(),
        }
    }

    /// Creates a run containing one text node
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Run;
    /// let run = Run::text("Hello, world!");
    /// ```
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::new().push_text(text)
    }

    /// Creates a run, preserving line breaks
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Run;
    /// let run = Run::text_with_breaks("Hello,\nworld!");
    /// ```
    #[must_use]
    pub fn text_with_breaks(text: &str) -> Self {
        run_from_text(text)
    }

    /// Sets the character style ID for this run
    ///
    /// The style ID is validated when the document is built or written.
    ///
    /// See [`Docx::validate`][`crate::Docx::validate`] for more information
    /// on validation.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Run;
    /// let run = Run::text("Hello, world!").style("Heading1");
    /// ```
    #[must_use]
    pub fn style(mut self, style: impl Into<String>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Appends text to this run
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Run;
    /// let run = Run::text("Hello, world!").push_text("Goodbye, world!");
    /// ```
    #[must_use]
    pub fn push_text(mut self, text: impl Into<String>) -> Self {
        self.children.push(RunChild::Text(text.into()));
        self
    }

    /// Appends a tab to this run
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Run;
    /// let run = Run::text("Hello, world!").tab();
    /// ```
    #[must_use]
    pub fn tab(mut self) -> Self {
        self.children.push(RunChild::Tab);
        self
    }

    /// Appends a line break to this run
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Run;
    /// let run = Run::text("Hello, world!").line_break();
    /// ```
    #[must_use]
    pub fn line_break(mut self) -> Self {
        self.children.push(RunChild::Break);
        self
    }
}

impl From<&str> for Run {
    fn from(value: &str) -> Self {
        Self::text(value)
    }
}
impl From<String> for Run {
    fn from(value: String) -> Self {
        Self::text(value)
    }
}

fn run_from_text(value: &str) -> Run {
    value
        .lines()
        .enumerate()
        .fold(Run::new(), |run, (index, part)| {
            let run = if index == 0 { run } else { run.line_break() };
            if part.is_empty() {
                run
            } else {
                run.push_text(part)
            }
        })
}

impl WriteXml for Run {
    fn write_xml<W: Write>(&self, writer: &mut EventWriter<W>) -> Result<()> {
        writer.write(XmlEvent::start_element("w:r"))?;

        if let Some(style) = &self.style {
            writer.write(XmlEvent::start_element("w:rPr"))?;
            writer.write(XmlEvent::start_element("w:rStyle").attr("w:val", style))?;
            writer.write(XmlEvent::end_element())?;
            writer.write(XmlEvent::end_element())?;
        }

        for child in &self.children {
            match child {
                RunChild::Text(text) => write_text(writer, text)?,
                RunChild::Tab => {
                    writer.write(XmlEvent::start_element("w:tab"))?;
                    writer.write(XmlEvent::end_element())?;
                }
                RunChild::Break => {
                    writer.write(XmlEvent::start_element("w:br"))?;
                    writer.write(XmlEvent::end_element())?;
                }
            }
        }

        writer.write(XmlEvent::end_element())?;

        Ok(())
    }
}

fn write_text<W: Write>(writer: &mut EventWriter<W>, text: &str) -> Result<()> {
    let mut element = XmlEvent::start_element("w:t");

    if should_preserve_space(text) {
        element = element.attr("xml:space", "preserve");
    }

    writer.write(element)?;
    writer.write(XmlEvent::characters(text))?;
    writer.write(XmlEvent::end_element())?;

    Ok(())
}

fn should_preserve_space(text: &str) -> bool {
    text.starts_with(char::is_whitespace)
        || text.ends_with(char::is_whitespace)
        || text.contains("  ")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use super::*;
    use crate::xml_writer::write_to_string;

    #[test]
    fn writes_simple_run() {
        let run = Run::text("Hello");

        let xml = write_to_string(&run).unwrap();

        assert!(xml.contains("<w:r>"));
        assert!(xml.contains("<w:t>Hello</w:t>"));
    }

    #[test]
    fn writes_run_style() {
        let run = Run::new().style("pilcrow").push_text("¶");

        let xml = write_to_string(&run).unwrap();

        assert!(
            xml.contains(r#"<w:rStyle w:val="pilcrow" />"#)
                || xml.contains(r#"<w:rStyle w:val="pilcrow"></w:rStyle>"#)
        );
    }

    #[test]
    fn preserves_leading_space() {
        let run = Run::text(" Hello");

        let xml = write_to_string(&run).unwrap();

        assert!(xml.contains(r#"xml:space="preserve""#));
    }

    #[test]
    fn preserves_trailing_space() {
        let run = Run::text("Hello ");

        let xml = write_to_string(&run).unwrap();

        assert!(xml.contains(r#"xml:space="preserve""#));
    }

    #[test]
    fn preserves_internal_double_space() {
        let run = Run::text("Hello  world");

        let xml = write_to_string(&run).unwrap();

        assert!(xml.contains(r#"xml:space="preserve""#));
    }

    #[test]
    fn renders_line_break() {
        let run = Run::new().line_break();

        let xml = write_to_string(&run).unwrap();

        assert!(xml.contains("w:br"));
    }

    #[test]
    fn renders_tab() {
        let run = Run::new().tab();

        let xml = write_to_string(&run).unwrap();

        assert!(xml.contains(r"w:tab"));
    }

    #[test]
    fn converts_newlines_to_breaks() {
        let run = Run::text_with_breaks("Hello\nWorld");

        assert_eq!(
            run.children,
            vec![
                RunChild::Text("Hello".to_owned()),
                RunChild::Break,
                RunChild::Text("World".to_owned()),
            ]
        );
    }

    #[test]
    fn preserves_consecutive_newlines() {
        let run = Run::text_with_breaks("Hello\n\nWorld");

        assert_eq!(
            run.children,
            vec![
                RunChild::Text("Hello".to_owned()),
                RunChild::Break,
                RunChild::Break,
                RunChild::Text("World".to_owned()),
            ]
        );
    }

    #[test]
    fn drops_trailing_newlines() {
        let run = Run::text_with_breaks("Hello World\n");

        assert_eq!(
            run.children,
            vec![RunChild::Text("Hello World".to_owned()),]
        );
    }

    #[test]
    fn writes_run_children_in_order() {
        let run = Run::new()
            .push_text("A")
            .tab()
            .push_text("B")
            .line_break()
            .push_text("C");

        let xml = write_to_string(&run).unwrap();

        assert!(xml.find('A').unwrap() < xml.find("w:tab").unwrap());
        assert!(xml.find("w:tab").unwrap() < xml.find('B').unwrap());
        assert!(xml.find('B').unwrap() < xml.find("w:br").unwrap());
        assert!(xml.find("w:br").unwrap() < xml.find('C').unwrap());
    }

    #[test]
    fn escapes_text_content() {
        let run = Run::text("<hello & goodbye>");

        let xml = write_to_string(&run).unwrap();

        assert!(xml.contains("&lt;hello &amp; goodbye&gt;"));
    }
}
