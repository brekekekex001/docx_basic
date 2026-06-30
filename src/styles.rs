use crate::properties::{ParagraphProperties, RunProperties};
use crate::{
    Result,
    properties::{Alignment, Indent, LineSpacing, Spacing, SpecialIndent, TabStop, TabStopKind},
    xml_writer::WriteXml,
};
use std::io::Write;
use xml::writer::{EventWriter, XmlEvent};

/// A collection of styles used by a document
///
/// `StyleCollection::new()` includes the default styles required for a simple document.
/// The `StyleCollection::empty()` constructor provides a completely empty style collection
/// for callers who want full control.
///
/// Both character styles and paragraph styles are supported.
///
/// # Examples
///
/// ```
/// use docx_basic::{Docx, StyleCollection};
///
/// let collection = StyleCollection::new();
/// let doc = Docx::new().styles(collection);
///
/// assert!(doc.validate().is_ok());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleCollection {
    pub(crate) paragraph_styles: Vec<ParagraphStyle>,
    pub(crate) character_styles: Vec<CharacterStyle>,
    pub(crate) default_paragraph_properties: ParagraphProperties,
    pub(crate) default_run_properties: RunProperties,
}

impl StyleCollection {
    /// Creates a style collection with sensible defaults
    ///
    /// This collection includes the default paragraph style "Normal" and no character styles.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::StyleCollection;
    ///
    /// let collection = StyleCollection::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self {
            paragraph_styles: vec![ParagraphStyle::new("Normal").name("Normal")],
            character_styles: Vec::new(),
            default_paragraph_properties: ParagraphProperties::new(),
            default_run_properties: RunProperties::new(),
        }
    }

    /// Creates an empty style collection
    ///
    /// This collection has no paragraph or character styles, and default properties are empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::StyleCollection;
    ///
    /// let collection = StyleCollection::empty();
    /// ```
    #[must_use]
    pub fn empty() -> Self {
        Self {
            paragraph_styles: Vec::new(),
            character_styles: Vec::new(),
            default_paragraph_properties: ParagraphProperties::new(),
            default_run_properties: RunProperties::new(),
        }
    }

    /// Adds a paragraph style
    ///
    /// Generally you will want to use [`Docx::paragraph_style`][crate::Docx::paragraph_style]
    /// or [`Docx::paragraph_style_with`][crate::Docx::paragraph_style_with] instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{StyleCollection, ParagraphStyle};
    ///
    /// let collection = StyleCollection::empty()
    ///     .paragraph_style(ParagraphStyle::new("h1"));
    /// ```
    #[must_use]
    pub fn paragraph_style(mut self, style: ParagraphStyle) -> Self {
        self.paragraph_styles.push(style);
        self
    }

    /// Adds a character style
    ///
    /// Generally you will want to use [`Docx::character_style`][crate::Docx::character_style]
    /// or [`Docx::character_style_with`][crate::Docx::character_style_with] instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{CharacterStyle, StyleCollection};
    ///
    /// let collection = StyleCollection::empty()
    ///     .character_style(CharacterStyle::new("emphasis"));
    /// ```
    #[must_use]
    pub fn character_style(mut self, style: CharacterStyle) -> Self {
        self.character_styles.push(style);
        self
    }

    /// Sets the document default paragraph properties
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Alignment, ParagraphProperties, StyleCollection};
    ///
    /// let collection = StyleCollection::empty()
    ///     .default_paragraph_properties(
    ///         ParagraphProperties::new()
    ///             .alignment(Alignment::Justified)
    ///     );
    /// ```
    #[must_use]
    pub fn default_paragraph_properties(mut self, properties: ParagraphProperties) -> Self {
        self.default_paragraph_properties = properties;
        self
    }

    /// Sets the document default paragraph properties using a builder function
    ///
    /// Existing default properties are retained unless overridden by the builder function.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Alignment, StyleCollection};
    ///
    /// let collection = StyleCollection::empty()
    ///     .default_paragraph_properties_with(
    ///         |props| props.alignment(Alignment::Justified)
    ///     );
    /// ```
    #[must_use]
    pub fn default_paragraph_properties_with<F>(mut self, func: F) -> Self
    where
        F: FnOnce(ParagraphProperties) -> ParagraphProperties,
    {
        self.default_paragraph_properties = func(self.default_paragraph_properties);
        self
    }

    /// Sets the document default run properties
    ///
    /// Existing default properties are discarded and replaced.
    ///
    /// Generally you will prefer to use [`default_run_properties_with`][Self::default_run_properties_with]
    /// instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{RunProperties, StyleCollection};
    ///
    /// let collection = StyleCollection::empty()
    ///     .default_run_properties(RunProperties::new().bold(true));
    /// ```
    #[must_use]
    pub fn default_run_properties(mut self, properties: RunProperties) -> Self {
        self.default_run_properties = properties;
        self
    }

    /// Sets the document default run properties using a builder function
    ///
    /// Existing properties are kept unless overridden by the builder function.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, StyleCollection};
    ///
    /// let doc = Docx::new().styles(
    ///     StyleCollection::empty()
    ///         .default_run_properties_with(|props| props.bold(true))
    ///         .default_run_properties_with(|props| props.italic(true))
    /// );
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn default_run_properties_with<F>(mut self, func: F) -> Self
    where
        F: FnOnce(RunProperties) -> RunProperties,
    {
        self.default_run_properties = func(self.default_run_properties);
        self
    }

    pub(crate) fn has_paragraph_style(&self, id: &str) -> bool {
        self.paragraph_styles.iter().any(|style| style.id == id)
    }

    pub(crate) fn has_character_style(&self, id: &str) -> bool {
        self.character_styles.iter().any(|style| style.id == id)
    }
}

impl Default for StyleCollection {
    fn default() -> Self {
        Self::new()
    }
}

/// A paragraph style
///
/// Paragraph styles may contain both paragraph properties and run properties.
/// This mirrors WordprocessingML: a paragraph style can define the shape of the
/// paragraph and the default formatting of runs inside it.
///
/// # Examples
///
/// ## Manual construction
/// ```
/// use docx_basic::{Alignment, Docx, ParagraphStyle};
///
/// let style = ParagraphStyle::new("Heading1")
///     .name("Heading 1")
///     .paragraph_properties_with(|props| {
///         props.alignment(Alignment::Center)
///     })
///     .run_properties_with(|props| {
///         props.bold(true)
///     });
/// let doc = Docx::new().paragraph_style(style);
/// assert!(doc.validate().is_ok());
/// ```
/// ## Using the builder pattern
/// ```
/// use docx_basic::{Alignment, Docx};
///
/// let doc = Docx::new()
///     .paragraph_style_with("Heading1", |style| {
///         style
///             .name("Heading 1")
///             .paragraph_properties_with(|props| {
///                 props.alignment(Alignment::Center)
///             })
///             .run_properties_with(|props| {
///                 props.bold(true)
///             })
///     });
/// assert!(doc.validate().is_ok());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParagraphStyle {
    pub(crate) id: String,
    pub(crate) name: Option<String>,
    pub(crate) based_on: Option<String>,
    pub(crate) next: Option<String>,
    pub(crate) paragraph_properties: ParagraphProperties,
    pub(crate) run_properties: RunProperties,
}

impl ParagraphStyle {
    /// Creates a paragraph style with the given style ID
    ///
    /// As of v0.1, style IDs are not validated at construction time.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::ParagraphStyle;
    ///
    /// let style = ParagraphStyle::new("Heading1");
    /// ```
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: None,
            based_on: None,
            next: None,
            paragraph_properties: ParagraphProperties::new(),
            run_properties: RunProperties::new(),
        }
    }

    /// Sets the human-readable style name
    ///
    /// This is the value that is displayed in word processors in menus.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::ParagraphStyle;
    ///
    /// let style = ParagraphStyle::new("Heading1").name("Heading 1");
    /// ```
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the base paragraph style
    ///
    /// Any styling not explicitly applied in this style will be inherited from
    /// the base style.
    ///
    /// The referenced style is validated when the document is built or written.
    /// See [`Docx::validate`][crate::Docx::validate].
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::ParagraphStyle;
    ///
    /// let style = ParagraphStyle::new("Heading1").based_on("Heading2");
    /// ```
    #[must_use]
    pub fn based_on(mut self, style_id: impl Into<String>) -> Self {
        self.based_on = Some(style_id.into());
        self
    }

    /// Sets the next paragraph style
    ///
    /// This affects the style a word processor will choose when a user presses
    /// Enter after a paragraph using this style.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::ParagraphStyle;
    ///
    /// let style = ParagraphStyle::new("Heading1").next("Heading2");
    /// ```
    #[must_use]
    pub fn next(mut self, style_id: impl Into<String>) -> Self {
        self.next = Some(style_id.into());
        self
    }

    /// Sets paragraph properties for this style
    ///
    /// Generally it is more ergonomic to use
    /// [`paragraph_properties_with`][Self::paragraph_properties_with]
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Alignment, ParagraphProperties, ParagraphStyle};
    ///
    /// let style = ParagraphStyle::new("Heading1").paragraph_properties(
    ///     ParagraphProperties::new()
    ///         .alignment(Alignment::Center)
    /// );
    /// ```
    #[must_use]
    pub fn paragraph_properties(mut self, properties: ParagraphProperties) -> Self {
        self.paragraph_properties = properties;
        self
    }

    /// Sets run properties for this style
    ///
    /// Generally it is more ergonomic to use
    /// [`run_properties_with`][Self::run_properties_with]
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{ParagraphStyle, RunProperties};
    ///
    /// let style = ParagraphStyle::new("Heading1").run_properties(
    ///     RunProperties::new()
    ///         .bold(true)
    /// );
    /// ```
    #[must_use]
    pub fn run_properties(mut self, properties: RunProperties) -> Self {
        self.run_properties = properties;
        self
    }

    /// Sets paragraph properties for this style using a builder function
    ///
    /// Any existing properties are retained unless overwritten by the builder
    /// function.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Alignment, ParagraphStyle};
    ///
    /// let style = ParagraphStyle::new("Heading1").paragraph_properties_with(
    ///     |props| props
    ///         .alignment(Alignment::Center)
    /// );
    /// ```
    #[must_use]
    pub fn paragraph_properties_with<F>(mut self, func: F) -> Self
    where
        F: FnOnce(ParagraphProperties) -> ParagraphProperties,
    {
        self.paragraph_properties = func(self.paragraph_properties);
        self
    }

    /// Sets run properties for this style using a builder function
    ///
    /// Any existing properties are retained unless overwritten by the builder
    /// function.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{CharacterStyle, Color};
    ///
    /// let style = CharacterStyle::new("Heading1").run_properties_with(
    ///     |props| props
    ///         .bold(true)
    ///         .italic(false)
    ///         .color(Color::red())
    /// );
    /// ```
    #[must_use]
    pub fn run_properties_with<F>(mut self, func: F) -> Self
    where
        F: FnOnce(RunProperties) -> RunProperties,
    {
        self.run_properties = func(self.run_properties);
        self
    }
}

/// A character style
///
/// Character styles contain run properties only.
///
/// # Examples
///
/// ## Manual construction
/// ```
/// use docx_basic::{CharacterStyle, Color, Docx};
///
/// let style = CharacterStyle::new("Heading1").run_properties_with(
///     |props| props
///         .bold(true)
///         .italic(false)
///         .color(Color::red())
/// );
///
/// let doc = Docx::new()
///     .character_style(style)
///     .paragraph_with(|p| p.run_with(|r| r.style("Heading1")));
///
/// assert!(doc.validate().is_ok());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterStyle {
    pub(crate) id: String,
    pub(crate) name: Option<String>,
    pub(crate) based_on: Option<String>,
    pub(crate) run_properties: RunProperties,
}

impl CharacterStyle {
    /// Creates a character style with the given style ID
    ///
    /// Style IDs are not validated at construction time. A future version
    /// of the library may cause invalid IDs to cause an error at build
    /// time.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::CharacterStyle;
    ///
    /// let style = CharacterStyle::new("Heading1");
    /// ```
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: None,
            based_on: None,
            run_properties: RunProperties::new(),
        }
    }

    /// Sets the human-readable style name
    ///
    /// If a name is not set, the style ID will be used as the name.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::CharacterStyle;
    ///
    /// let style = CharacterStyle::new("Heading1").name("Heading 1");
    /// ```
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the base character style
    ///
    /// The referenced style is validated when the document is built or written.
    /// See [`Docx::validate`][crate::Docx::validate].
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .character_style_with("Heading", |style| style.name("Heading"))
    ///     .character_style_with("Heading1", |style| style.name("Heading 1").based_on("Heading"));
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn based_on(mut self, style_id: impl Into<String>) -> Self {
        self.based_on = Some(style_id.into());
        self
    }

    /// Sets run properties for this style
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, RunProperties};
    ///
    /// let doc = Docx::new()
    ///     .character_style_with("Heading", |style| {
    ///         style.run_properties(RunProperties::new().bold(true))
    ///     });
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn run_properties(mut self, properties: RunProperties) -> Self {
        self.run_properties = properties;
        self
    }

    /// Uses a function to set the run properties of this style
    ///
    /// Existing run properties are retained unless overwritten by the builder function.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .character_style_with("Heading", |style| {
    ///         style.run_properties_with(|props| props.bold(true))
    ///     });
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn run_properties_with<F>(mut self, func: F) -> Self
    where
        F: FnOnce(RunProperties) -> RunProperties,
    {
        self.run_properties = func(self.run_properties);
        self
    }
}

impl WriteXml for StyleCollection {
    fn write_xml<W: Write>(&self, writer: &mut EventWriter<W>) -> Result<()> {
        writer.write(XmlEvent::start_element("w:styles").attr(
            "xmlns:w",
            "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
        ))?;

        write_doc_defaults(
            writer,
            &self.default_paragraph_properties,
            &self.default_run_properties,
        )?;

        for style in &self.paragraph_styles {
            style.write_xml(writer)?;
        }

        for style in &self.character_styles {
            style.write_xml(writer)?;
        }

        writer.write(XmlEvent::end_element())?;

        Ok(())
    }
}

impl WriteXml for ParagraphStyle {
    fn write_xml<W: Write>(&self, writer: &mut EventWriter<W>) -> Result<()> {
        writer.write(
            XmlEvent::start_element("w:style")
                .attr("w:type", "paragraph")
                .attr("w:styleId", &self.id),
        )?;

        if let Some(name) = &self.name {
            write_empty_with_val(writer, "w:name", name)?;
        }

        if let Some(based_on) = &self.based_on {
            write_empty_with_val(writer, "w:basedOn", based_on)?;
        }

        if let Some(next) = &self.next {
            write_empty_with_val(writer, "w:next", next)?;
        }

        write_paragraph_properties(writer, &self.paragraph_properties)?;
        write_run_properties(writer, &self.run_properties)?;

        writer.write(XmlEvent::end_element())?;

        Ok(())
    }
}

impl WriteXml for CharacterStyle {
    fn write_xml<W: Write>(&self, writer: &mut EventWriter<W>) -> Result<()> {
        writer.write(
            XmlEvent::start_element("w:style")
                .attr("w:type", "character")
                .attr("w:styleId", &self.id),
        )?;

        if let Some(name) = &self.name {
            write_empty_with_val(writer, "w:name", name)?;
        }

        if let Some(based_on) = &self.based_on {
            write_empty_with_val(writer, "w:basedOn", based_on)?;
        }

        write_run_properties(writer, &self.run_properties)?;

        writer.write(XmlEvent::end_element())?;

        Ok(())
    }
}

fn write_doc_defaults<W: Write>(
    writer: &mut EventWriter<W>,
    paragraph_properties: &ParagraphProperties,
    run_properties: &RunProperties,
) -> Result<()> {
    writer.write(XmlEvent::start_element("w:docDefaults"))?;

    writer.write(XmlEvent::start_element("w:rPrDefault"))?;
    write_run_properties(writer, run_properties)?;
    writer.write(XmlEvent::end_element())?;

    writer.write(XmlEvent::start_element("w:pPrDefault"))?;
    write_paragraph_properties(writer, paragraph_properties)?;
    writer.write(XmlEvent::end_element())?;

    writer.write(XmlEvent::end_element())?;

    Ok(())
}

fn write_paragraph_properties<W: Write>(
    writer: &mut EventWriter<W>,
    properties: &ParagraphProperties,
) -> Result<()> {
    if properties.alignment.is_none()
        && properties.indent.is_none()
        && properties.spacing.is_none()
        && properties.tabs.is_empty()
        && properties.keep_next.is_none()
        && properties.page_break_before.is_none()
    {
        return Ok(());
    }

    writer.write(XmlEvent::start_element("w:pPr"))?;

    if let Some(alignment) = properties.alignment {
        write_alignment(writer, alignment)?;
    }

    if let Some(indent) = &properties.indent {
        write_indent(writer, indent)?;
    }

    if let Some(spacing) = &properties.spacing {
        write_spacing(writer, spacing)?;
    }

    if !properties.tabs.is_empty() {
        write_tabs(writer, &properties.tabs)?;
    }

    if let Some(keep_next) = properties.keep_next {
        write_bool_empty(writer, "w:keepNext", keep_next)?;
    }

    if let Some(page_break_before) = properties.page_break_before {
        write_bool_empty(writer, "w:pageBreakBefore", page_break_before)?;
    }

    writer.write(XmlEvent::end_element())?;

    Ok(())
}

fn write_run_properties<W: Write>(
    writer: &mut EventWriter<W>,
    properties: &RunProperties,
) -> Result<()> {
    if properties.bold.is_none()
        && properties.italic.is_none()
        && properties.color.is_none()
        && properties.size.is_none()
        && properties.font.is_none()
    {
        return Ok(());
    }

    writer.write(XmlEvent::start_element("w:rPr"))?;

    if let Some(bold) = properties.bold {
        write_bool_empty(writer, "w:b", bold)?;
    }

    if let Some(italic) = properties.italic {
        write_bool_empty(writer, "w:i", italic)?;
    }

    if let Some(color) = &properties.color {
        writer.write(XmlEvent::start_element("w:color").attr("w:val", color.as_str()))?;
        writer.write(XmlEvent::end_element())?;
    }

    if let Some(size) = properties.size {
        let size = size.get().to_string();

        writer.write(XmlEvent::start_element("w:sz").attr("w:val", &size))?;
        writer.write(XmlEvent::end_element())?;
    }

    if let Some(font) = &properties.font {
        writer.write(
            XmlEvent::start_element("w:rFonts")
                .attr("w:ascii", font)
                .attr("w:hAnsi", font),
        )?;
        writer.write(XmlEvent::end_element())?;
    }

    writer.write(XmlEvent::end_element())?;

    Ok(())
}

fn write_alignment<W: Write>(writer: &mut EventWriter<W>, alignment: Alignment) -> Result<()> {
    let value = match alignment {
        Alignment::Start => "start",
        Alignment::Center => "center",
        Alignment::End => "end",
        Alignment::Justified => "both",
    };

    write_empty_with_val(writer, "w:jc", value)
}

fn write_indent<W: Write>(writer: &mut EventWriter<W>, indent: &Indent) -> Result<()> {
    let mut start_value = None;
    let mut end_value = None;
    let mut first_line_value = None;
    let mut hanging_value = None;

    if let Some(start) = indent.start {
        start_value = Some(start.get().to_string());
    }

    if let Some(end) = indent.end {
        end_value = Some(end.get().to_string());
    }

    if let Some(special) = indent.special {
        match special {
            SpecialIndent::FirstLine(value) => {
                first_line_value = Some(value.get().to_string());
            }
            SpecialIndent::Hanging(value) => {
                hanging_value = Some(value.get().to_string());
            }
        }
    }

    let mut element = XmlEvent::start_element("w:ind");

    if let Some(value) = &start_value {
        element = element.attr("w:start", value);
    }

    if let Some(value) = &end_value {
        element = element.attr("w:end", value);
    }

    if let Some(value) = &first_line_value {
        element = element.attr("w:firstLine", value);
    }

    if let Some(value) = &hanging_value {
        element = element.attr("w:hanging", value);
    }

    writer.write(element)?;
    writer.write(XmlEvent::end_element())?;

    Ok(())
}

fn write_spacing<W: Write>(writer: &mut EventWriter<W>, spacing: &Spacing) -> Result<()> {
    let mut before_value = None;
    let mut after_value = None;
    let mut line_value = None;
    let mut line_rule_value = None;

    if let Some(before) = spacing.before {
        before_value = Some(before.get().to_string());
    }

    if let Some(after) = spacing.after {
        after_value = Some(after.get().to_string());
    }

    if let Some(line_spacing) = spacing.line {
        match line_spacing {
            LineSpacing::Auto(value) => {
                line_value = Some(value.to_string());
                line_rule_value = Some("auto");
            }
            LineSpacing::Exact(value) => {
                line_value = Some(value.get().to_string());
                line_rule_value = Some("exact");
            }
            LineSpacing::AtLeast(value) => {
                line_value = Some(value.get().to_string());
                line_rule_value = Some("atLeast");
            }
        }
    }

    let mut element = XmlEvent::start_element("w:spacing");

    if let Some(value) = &before_value {
        element = element.attr("w:before", value);
    }

    if let Some(value) = &after_value {
        element = element.attr("w:after", value);
    }

    if let Some(value) = &line_value {
        element = element.attr("w:line", value);
    }

    if let Some(value) = line_rule_value {
        element = element.attr("w:lineRule", value);
    }

    writer.write(element)?;
    writer.write(XmlEvent::end_element())?;

    Ok(())
}

fn write_tabs<W: Write>(writer: &mut EventWriter<W>, tabs: &[TabStop]) -> Result<()> {
    writer.write(XmlEvent::start_element("w:tabs"))?;

    for tab in tabs {
        write_tab_stop(writer, *tab)?;
    }

    writer.write(XmlEvent::end_element())?;

    Ok(())
}

fn write_tab_stop<W: Write>(writer: &mut EventWriter<W>, tab: TabStop) -> Result<()> {
    let value = match tab.kind {
        TabStopKind::Left => "left",
        TabStopKind::Center => "center",
        TabStopKind::Right => "right",
    };

    let position = tab.position.get().to_string();

    writer.write(
        XmlEvent::start_element("w:tab")
            .attr("w:val", value)
            .attr("w:pos", &position),
    )?;
    writer.write(XmlEvent::end_element())?;

    Ok(())
}

fn write_bool_empty<W: Write>(writer: &mut EventWriter<W>, name: &str, value: bool) -> Result<()> {
    if value {
        writer.write(XmlEvent::start_element(name))?;
    } else {
        writer.write(XmlEvent::start_element(name).attr("w:val", "false"))?;
    }

    writer.write(XmlEvent::end_element())?;

    Ok(())
}

fn write_empty_with_val<W: Write>(
    writer: &mut EventWriter<W>,
    name: &str,
    value: &str,
) -> Result<()> {
    writer.write(XmlEvent::start_element(name).attr("w:val", value))?;
    writer.write(XmlEvent::end_element())?;

    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use super::*;
    use crate::xml_writer::write_to_string;

    #[test]
    fn default_style_collection_contains_normal() {
        let styles = StyleCollection::new();

        assert!(styles.has_paragraph_style("Normal"));
    }

    #[test]
    fn empty_style_collection_has_no_normal() {
        let styles = StyleCollection::empty();

        assert!(!styles.has_paragraph_style("Normal"));
    }

    #[test]
    fn default_run_properties_with_sets_defaults() {
        let styles = StyleCollection::new().default_run_properties_with(|r| r.font("Arial"));

        let xml = write_to_string(&styles).unwrap();

        assert!(xml.contains("w:docDefaults"));
        assert!(xml.contains(r#"w:ascii="Arial""#));
    }

    #[test]
    fn writes_paragraph_style_name_based_on_and_next() {
        let style = ParagraphStyle::new("h1")
            .name("Heading 1")
            .based_on("Normal")
            .next("Normal");

        let xml = write_to_string(&style).unwrap();

        assert!(xml.contains(r#"w:styleId="h1""#));
        assert!(xml.contains(r#"w:name w:val="Heading 1""#));
        assert!(xml.contains(r#"w:basedOn w:val="Normal""#));
        assert!(xml.contains(r#"w:next w:val="Normal""#));
    }

    #[test]
    fn writes_character_style() {
        let style = CharacterStyle::new("em")
            .name("Emphasis")
            .run_properties_with(|r| r.italic(true));

        let xml = write_to_string(&style).unwrap();

        assert!(xml.contains(r#"w:type="character""#));
        assert!(xml.contains(r#"w:styleId="em""#));
        assert!(xml.contains("<w:i"));
    }
}
