use crate::units::{HalfPoints, Twips};

/// Horizontal paragraph alignment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    /// Align text to the start edge
    Start,

    /// Centre text
    Center,

    /// Align text to the end edge
    End,

    /// Justify text
    Justified,
}

/// Paragraph indentation
///
/// Indents are represented semantically. Hanging and first-line indents are
/// modelled directly rather than by using negative measurements.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Indent {
    pub(crate) start: Option<Twips>,
    pub(crate) end: Option<Twips>,
    pub(crate) special: Option<SpecialIndent>,
}

/// A special first-line or hanging indent
///
/// Note that only one of these can be applied. Other indentation should be
/// implemented with [`Indent::start`]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialIndent {
    /// First line is indented by this amount
    FirstLine(Twips),

    /// All lines after the first are indented by this amount
    Hanging(Twips),
}

impl Indent {
    /// Creates an empty indentation definition
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the start indent
    #[must_use]
    pub fn start(mut self, value: impl Into<Twips>) -> Self {
        self.start = Some(value.into());
        self
    }

    /// Sets the end indent
    #[must_use]
    pub fn end(mut self, value: impl Into<Twips>) -> Self {
        self.end = Some(value.into());
        self
    }

    /// Sets a first-line indent
    #[must_use]
    pub fn first_line(mut self, value: impl Into<Twips>) -> Self {
        self.special = Some(SpecialIndent::FirstLine(value.into()));
        self
    }

    /// Sets a hanging indent
    #[must_use]
    pub fn hanging(mut self, value: impl Into<Twips>) -> Self {
        self.special = Some(SpecialIndent::Hanging(value.into()));
        self
    }
}

/// Paragraph spacing and line spacing
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Spacing {
    pub(crate) before: Option<Twips>,
    pub(crate) after: Option<Twips>,
    pub(crate) line: Option<LineSpacing>,
}

/// Line spacing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineSpacing {
    /// Exact line spacing
    Exact(Twips),

    /// Minimum line spacing
    AtLeast(Twips),

    /// Automatic line-spacing, expressed in 240ths of a line
    Auto(u32),
}

impl LineSpacing {
    /// Auto line spacing
    ///
    /// Default (i.e. single) line spacing
    #[must_use]
    pub const fn auto() -> Self {
        Self::Auto(240)
    }

    /// Multiple automatic line spacing
    ///
    /// For example, `multiple(1.5)` is one-and-a-half spacing.
    ///
    /// # Panics
    ///
    /// Panics if `multiple` is `NaN`, infinite, negative, or too large.
    #[must_use]
    pub fn multiple(amount: f64) -> Self {
        assert!(amount.is_finite(), "line spacing multiple must be finite");
        assert!(amount >= 0.0, "line spacing multiple must not be negative");

        let value = (amount * 240.0).round();

        assert!(
            value <= f64::from(u32::MAX),
            "line spacing multiple is too large"
        );

        #[allow(clippy::cast_possible_truncation)]
        #[allow(clippy::cast_sign_loss)]
        Self::Auto(value as u32)
    }

    /// Exact line spacing
    ///
    /// Expressed in twips.
    ///
    /// Example:
    ///
    /// ```no_run
    /// let line_spacing = docx_basic::LineSpacing::exact(docx_basic::Points(24.0));
    /// ```
    #[must_use]
    pub fn exact(amount: impl Into<Twips>) -> Self {
        Self::Exact(amount.into())
    }
}

impl Spacing {
    /// Creates an empty spacing definition
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets spacing before the paragraph
    #[must_use]
    pub fn before(mut self, value: impl Into<Twips>) -> Self {
        self.before = Some(value.into());
        self
    }

    /// Sets spacing after the paragraph
    #[must_use]
    pub fn after(mut self, value: impl Into<Twips>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// Sets line spacing
    ///
    /// Examples:
    ///
    /// ```
    /// use docx_basic::{Points, LineSpacing, Spacing};
    /// let single = Spacing::new().line_spacing(LineSpacing::auto()); // single line-spacing
    /// let one_point_five = Spacing::new().line_spacing(LineSpacing::multiple(1.5));
    /// let fifteen_pt = Spacing::new().line_spacing(LineSpacing::exact(Points(15.0)));
    /// ```
    #[must_use]
    pub fn line_spacing(mut self, spacing: LineSpacing) -> Self {
        self.line = Some(spacing);
        self
    }
}

/// A tab stop
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabStop {
    pub(crate) position: Twips,
    pub(crate) kind: TabStopKind,
}

/// The kind of tab stop
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabStopKind {
    /// A left tab stop
    Left,

    /// A centre tab stop
    Center,

    /// A right tab stop
    Right,
}

impl TabStop {
    /// Creates a left tab stop
    pub fn left(position: impl Into<Twips>) -> Self {
        Self {
            position: position.into(),
            kind: TabStopKind::Left,
        }
    }

    /// Creates a centre tab stop
    pub fn center(position: impl Into<Twips>) -> Self {
        Self {
            position: position.into(),
            kind: TabStopKind::Center,
        }
    }

    /// Creates a right tab stop
    pub fn right(position: impl Into<Twips>) -> Self {
        Self {
            position: position.into(),
            kind: TabStopKind::Right,
        }
    }
}

/// Paragraph-level properties used by paragraph styles
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParagraphProperties {
    pub(crate) alignment: Option<Alignment>,
    pub(crate) indent: Option<Indent>,
    pub(crate) spacing: Option<Spacing>,
    pub(crate) tabs: Vec<TabStop>,
    pub(crate) keep_next: Option<bool>,
    pub(crate) page_break_before: Option<bool>,
}

impl ParagraphProperties {
    /// Creates an empty set of paragraph properties
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets paragraph alignment
    #[must_use]
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = Some(alignment);
        self
    }

    /// Sets paragraph indentation
    #[must_use]
    pub fn indent(mut self, indent: Indent) -> Self {
        self.indent = Some(indent);
        self
    }

    /// Sets paragraph indentation using a builder function
    #[must_use]
    pub fn indent_with<F>(self, func: F) -> Self
    where
        F: FnOnce(Indent) -> Indent,
    {
        self.indent(func(Indent::new()))
    }

    /// Sets paragraph spacing
    #[must_use]
    pub fn spacing(mut self, spacing: Spacing) -> Self {
        self.spacing = Some(spacing);
        self
    }

    /// Sets paragraph spacing using a builder function
    #[must_use]
    pub fn spacing_with<F>(self, func: F) -> Self
    where
        F: FnOnce(Spacing) -> Spacing,
    {
        self.spacing(func(Spacing::new()))
    }

    /// Adds a tab stop
    #[must_use]
    pub fn tab_stop(mut self, tab: TabStop) -> Self {
        self.tabs.push(tab);
        self
    }

    /// Sets whether this paragraph should be kept with the following paragraph
    #[must_use]
    pub fn keep_next(mut self, value: bool) -> Self {
        self.keep_next = Some(value);
        self
    }

    /// Sets whether paragraphs using this style should begin on a new page
    #[must_use]
    pub fn page_break_before(mut self, value: bool) -> Self {
        self.page_break_before = Some(value);
        self
    }
}

/// An RGB color
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Color(String);

impl Color {
    /// Creates a color from a six-character RGB hex string
    ///
    /// The string should not contain a leading `#`.
    ///
    /// This method does not validate the string in v0.1. The value is emitted
    /// exactly as supplied.
    #[must_use]
    pub fn rgb(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Black
    #[must_use]
    pub fn black() -> Self {
        Self::rgb("000000")
    }

    /// Red
    #[must_use]
    pub fn red() -> Self {
        Self::rgb("FF0000")
    }

    /// Get the color as a raw string value
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Run-level properties used by paragraph and character styles
///
/// Boolean properties are tri-state:
///
/// - `None`: not specified here
/// - `Some(true)`: explicitly on
/// - `Some(false)`: explicitly off
///
/// This matters when styles inherit from other styles. If a style is `None`,
/// its properties are inherited from parent styles. `Some` values will override.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunProperties {
    pub(crate) bold: Option<bool>,
    pub(crate) italic: Option<bool>,
    pub(crate) color: Option<Color>,
    pub(crate) size: Option<HalfPoints>,
    pub(crate) font: Option<String>,
}

impl RunProperties {
    /// Creates an empty set of run properties
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets bold on or off
    #[must_use]
    pub fn bold(mut self, value: bool) -> Self {
        self.bold = Some(value);
        self
    }

    /// Sets italic on or off
    #[must_use]
    pub fn italic(mut self, value: bool) -> Self {
        self.italic = Some(value);
        self
    }

    /// Sets the run color
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the font size
    #[must_use]
    pub fn size(mut self, size: impl Into<HalfPoints>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Sets the run font
    #[must_use]
    pub fn font(mut self, font: impl Into<String>) -> Self {
        self.font = Some(font.into());
        self
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use super::*;
    use crate::{CharacterStyle, Inches, Mm, ParagraphStyle, Points, xml_writer::write_to_string};

    #[test]
    fn writes_paragraph_properties() {
        let style = ParagraphStyle::new("body").paragraph_properties_with(|p| {
            p.alignment(Alignment::Justified)
                .indent_with(|i| i.start(Mm(10.0)).hanging(Mm(5.0)))
                .spacing_with(|s| s.after(Points(12.0)))
                .keep_next(true)
                .page_break_before(true)
                .tab_stop(TabStop::left(Inches(2.0)))
                .tab_stop(TabStop::left(Inches(4.0)))
        });

        let xml = write_to_string(&style).unwrap();

        assert!(xml.contains(r#"w:jc w:val="both""#));
        assert!(xml.contains(r#"<w:ind w:start="567" w:hanging="283""#));
        assert!(xml.contains(r#"w:spacing w:after="240"#));
        assert!(xml.contains("w:keepNext"));
        assert!(xml.contains("w:pageBreakBefore"));
        assert!(xml.contains(r#"<w:tab w:val="left" w:pos="2880""#));
        assert!(xml.contains(r#"<w:tab w:val="left" w:pos="5760""#));
    }

    #[test]
    fn writes_character_properties() {
        let style_positive = CharacterStyle::new("em").run_properties_with(|p| {
            p.bold(true)
                .italic(true)
                .color(Color::red())
                .size(Points(14.0))
                .font("Arial")
        });

        let xml = write_to_string(&style_positive).unwrap();

        assert!(xml.contains("<w:b />"));
        assert!(xml.contains("<w:i />"));
        assert!(xml.contains(r#"<w:color w:val="FF0000""#));
        assert!(xml.contains(r#"<w:sz w:val="28""#));
        assert!(xml.contains(r#"<w:rFonts w:ascii="Arial""#));
    }
}
