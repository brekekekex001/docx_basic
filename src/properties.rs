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
///
/// Internally, indents are measured in twips (a twip is one twentieth of a point).
/// For convenience, you can pass [`Mm`][`crate::Mm`] and [`Inches`][`crate::Inches`]
/// units, which are converted to twips internally.
///
/// # Examples
///
/// ## Constructed directly
/// ```
/// use docx_basic::{Inches, Indent};
///
/// let indent = Indent::new().start(Inches(1.0)).end(Inches(0.5));
/// ```
/// ## Constructed from [`ParagraphProperties`][`crate::ParagraphProperties`]
/// ```
/// use docx_basic::{Docx, Inches};
///
/// let docx = Docx::new().paragraph_style_with("body", |style| {
///     style.paragraph_properties_with(|props| {
///         props.indent_with(|indent| {
///             indent.start(Inches(1.0)).end(Inches(0.5))
///         })
///     })
/// });
/// assert!(docx.validate().is_ok());
/// ```
///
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
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Indent;
    ///
    /// let indent = Indent::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the start indent
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Inches, Indent};
    ///
    /// let indent = Indent::new().start(Inches(1.0));
    /// ```
    #[must_use]
    pub fn start(mut self, value: impl Into<Twips>) -> Self {
        self.start = Some(value.into());
        self
    }

    /// Sets the end indent
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Inches, Indent};
    ///
    /// let indent = Indent::new().end(Inches(1.0));
    /// ```
    #[must_use]
    pub fn end(mut self, value: impl Into<Twips>) -> Self {
        self.end = Some(value.into());
        self
    }

    /// Sets a first-line indent
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Inches, Indent};
    ///
    /// let indent = Indent::new().first_line(Inches(1.0));
    /// ```
    #[must_use]
    pub fn first_line(mut self, value: impl Into<Twips>) -> Self {
        self.special = Some(SpecialIndent::FirstLine(value.into()));
        self
    }

    /// Sets a hanging indent
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Inches, Indent};
    ///
    /// let indent = Indent::new().hanging(Inches(1.0));
    /// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::LineSpacing;
    ///
    /// let line_spacing = LineSpacing::auto();
    /// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::LineSpacing;
    ///
    /// let line_spacing = LineSpacing::multiple(1.5);
    /// ```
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
    /// Expressed in twips, which can be converted from other units that implement
    /// `Into<Twips>`.
    ///
    /// Example:
    ///
    /// ```
    /// use docx_basic::{LineSpacing, Points};
    ///
    /// let line_spacing = LineSpacing::exact(Points(24.0));
    /// ```
    #[must_use]
    pub fn exact(amount: impl Into<Twips>) -> Self {
        Self::Exact(amount.into())
    }
}

impl Spacing {
    /// Creates an empty spacing definition
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Spacing;
    ///
    /// let spacing = Spacing::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets spacing before the paragraph
    ///
    /// The spacing is measured in [`Twips`].
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Points, Spacing};
    ///
    /// let spacing = Spacing::new().before(Points(12.0));
    /// ```
    #[must_use]
    pub fn before(mut self, value: impl Into<Twips>) -> Self {
        self.before = Some(value.into());
        self
    }

    /// Sets spacing after the paragraph
    ///
    /// The spacing is measured in [`Twips`].
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Points, Spacing};
    ///
    /// let spacing = Spacing::new().after(Points(12.0));
    /// ```
    #[must_use]
    pub fn after(mut self, value: impl Into<Twips>) -> Self {
        self.after = Some(value.into());
        self
    }

    /// Sets line spacing
    ///
    /// The line spacing is measured in [`LineSpacing`].
    ///
    /// # Examples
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
///
/// Any number of tab stops can be added to a [`Paragraph`][`crate::Paragraph`]
/// using [`ParagraphProperties::tab_stop`][`crate::ParagraphProperties::tab_stop`].
///
/// A tab stop is defined by its position and kind (left, center, or right).
///
/// # Examples
///
/// ```
/// use docx_basic::{Docx, Inches, TabStop};
/// let tab_stop = TabStop::left(Inches(0.5));
///
/// let doc = Docx::new().paragraph_style_with("body", |style| {
///     style.paragraph_properties_with(|props| props.tab_stop(tab_stop))
/// });
/// assert!(doc.validate().is_ok());
/// ```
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
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Inches, TabStop};
    /// let tab_stop = TabStop::left(Inches(0.5));
    /// ```
    pub fn left(position: impl Into<Twips>) -> Self {
        Self {
            position: position.into(),
            kind: TabStopKind::Left,
        }
    }

    /// Creates a centre tab stop
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Inches, TabStop};
    /// let tab_stop = TabStop::center(Inches(0.5));
    /// ```
    pub fn center(position: impl Into<Twips>) -> Self {
        Self {
            position: position.into(),
            kind: TabStopKind::Center,
        }
    }

    /// Creates a right tab stop
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Inches, TabStop};
    /// let tab_stop = TabStop::right(Inches(0.5));
    /// ```
    pub fn right(position: impl Into<Twips>) -> Self {
        Self {
            position: position.into(),
            kind: TabStopKind::Right,
        }
    }
}

/// Paragraph-level properties used by paragraph styles
///
/// Paragraph properties apply to the whole paragraph. These will include properties such
/// as alignment, indentation, spacing, tab stops, and other paragraph-level settings.
///
/// These will generally be created using
/// [`ParagraphStyle::paragraph_properties_with`][crate::ParagraphStyle::paragraph_properties_with]
/// but can also be constructed manually using [`ParagraphProperties::new`].
///
/// # Examples
///
/// ```
/// use docx_basic::{Alignment, Docx};
///
/// let doc = Docx::new()
///     .paragraph_style_with("heading", |style| {
///         style.paragraph_properties_with(|props| { // props is a [`ParagraphProperties`] struct
///             props
///                 .alignment(Alignment::Justified)    // justify
///                 .keep_next(true)                    // keep next paragraph on same page
///         })
///     });
/// assert!(doc.validate().is_ok());
/// ```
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
    ///
    /// Generally you will use
    /// [`ParagraphStyle::paragraph_properties_with`][crate::ParagraphStyle::paragraph_properties_with]
    /// to create a [`ParagraphProperties`] struct.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::ParagraphProperties;
    ///
    /// let props = ParagraphProperties::new().keep_next(true);
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets paragraph alignment
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::ParagraphProperties;
    ///
    /// let props = ParagraphProperties::new().alignment(docx_basic::Alignment::Center);
    /// ```
    #[must_use]
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = Some(alignment);
        self
    }

    /// Sets paragraph indentation
    ///
    /// Generally you will want to use [`indent_with`][Self::indent_with] to set indentation.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Indent, ParagraphProperties};
    ///
    /// let props = ParagraphProperties::new().indent(Indent::new());
    /// ```
    #[must_use]
    pub fn indent(mut self, indent: Indent) -> Self {
        self.indent = Some(indent);
        self
    }

    /// Sets paragraph indentation using a builder function
    ///
    /// Existing indentation is retained unless overwritten by the builder function.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Inches, Indent, ParagraphProperties};
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style_with("h1", |style| {
    ///         style.paragraph_properties_with(|props| {
    ///             props.indent_with(|indent| indent.start(Inches(1.0)))
    ///         })
    ///     });
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn indent_with<F>(mut self, func: F) -> Self
    where
        F: FnOnce(Indent) -> Indent,
    {
        self.indent = Some(func(self.indent.unwrap_or_default()));
        self
    }

    /// Sets paragraph spacing
    ///
    /// Generally you will want to use [`spacing_with`][Self::spacing_with]
    /// to set paragraph spacing.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Points, Spacing};
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style_with("h1", |style| {
    ///         style.paragraph_properties_with(|props| {
    ///             props.spacing(Spacing::new().before(Points(12.0)))
    ///         })
    ///     });
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn spacing(mut self, spacing: Spacing) -> Self {
        self.spacing = Some(spacing);
        self
    }

    /// Sets paragraph spacing using a builder function
    ///
    /// Existing spacing is retained unless overwritten by the builder function.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Points};
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style_with("h1", |style| {
    ///         style.paragraph_properties_with(|props| {
    ///             props.spacing_with(|spacing| {
    ///                 spacing.before(Points(12.0))
    ///             })
    ///         })
    ///     });
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn spacing_with<F>(mut self, func: F) -> Self
    where
        F: FnOnce(Spacing) -> Spacing,
    {
        self.spacing = Some(func(self.spacing.unwrap_or_default()));
        self
    }

    /// Adds a tab stop
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Points, TabStop};
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style_with("h1", |style| {
    ///         style.paragraph_properties_with(|props| {
    ///             props.tab_stop(TabStop::left(Points(12.0)))
    ///         })
    ///     });
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn tab_stop(mut self, tab: TabStop) -> Self {
        self.tabs.push(tab);
        self
    }

    /// Sets whether this paragraph should be kept with the following paragraph
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style_with("h1", |style| {
    ///         style.paragraph_properties_with(|props| {
    ///             props.keep_next(true)
    ///         })
    ///     });
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn keep_next(mut self, value: bool) -> Self {
        self.keep_next = Some(value);
        self
    }

    /// Sets whether paragraphs using this style should begin on a new page
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style_with("h1", |style| {
    ///         style.paragraph_properties_with(|props| {
    ///             props.page_break_before(true)
    ///         })
    ///     });
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn page_break_before(mut self, value: bool) -> Self {
        self.page_break_before = Some(value);
        self
    }
}

/// An RGB color
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Color(String);

/// Models an RGB color
///
/// Note that constructing a `Color` does not validate the input in v0.1. The value is emitted
/// exactly as supplied.
///
/// # Examples
///
/// ```
/// use docx_basic::{Color, Docx};
///
/// let doc = Docx::new()
///     .paragraph_style_with("h1", |style| {
///         style.run_properties_with(|props| {
///             props.color(Color::rgb("555555")) // dark grey
///         })
///     });
/// assert!(doc.validate().is_ok());
/// ```
impl Color {
    /// Creates a color from a six-character RGB hex string
    ///
    /// The string should not contain a leading `#`.
    ///
    /// This method does not validate the string in v0.1. The value is emitted
    /// exactly as supplied.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Color;
    ///
    /// let color = Color::rgb("555555");
    /// assert_eq!(color.as_str(), "555555");
    /// ```
    #[must_use]
    pub fn rgb(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Black
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Color;
    ///
    /// let color = Color::black();
    /// assert_eq!(color.as_str(), "000000");
    /// ```
    #[must_use]
    pub fn black() -> Self {
        Self::rgb("000000")
    }

    /// Red
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Color;
    ///
    /// let color = Color::red();
    /// assert_eq!(color.as_str(), "FF0000");
    /// ```
    #[must_use]
    pub fn red() -> Self {
        Self::rgb("FF0000")
    }

    /// Get the color as a raw string value
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Color;
    ///
    /// let color = Color::rgb("FF0000");
    /// assert_eq!(color.as_str(), "FF0000");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Run-level properties used by paragraph and character styles
///
/// Run formatting can be applied to a [`CharacterStyle`][crate::CharacterStyle] or
/// a [`ParagraphStyle`][crate::ParagraphStyle] to control its appearance.
///
/// Boolean properties are tri-state:
///
/// - `None`: not specified here
/// - `Some(true)`: explicitly on
/// - `Some(false)`: explicitly off
///
/// This matters when styles inherit from other styles. If a style is `None`,
/// its properties are inherited from parent styles. `Some` values will override.
///
/// # Examples
///
/// ## Constructing manually
/// ```
/// use docx_basic::{Color, RunProperties};
///
/// let props = RunProperties::new().bold(true).color(Color::red());
/// // The run will be bold and red, with other properties inherited from parent styles
/// ```
///
/// ## Constructing from a [`CharacterStyle`][crate::CharacterStyle]
/// ```
/// use docx_basic::{Docx, Color};
///
/// let doc = Docx::new()
///     .character_style_with("emphasis", |style| {
///         style.run_properties_with(|props| {
///             props.bold(true).color(Color::red())
///             // The run will be bold and red, with other properties inherited from parent styles
///         })
///     });
///
/// assert!(doc.validate().is_ok());
/// ```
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
    ///
    /// By default, no parent styles are overriden.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::RunProperties;
    /// let props = RunProperties::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets bold on or off
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::RunProperties;
    /// let props = RunProperties::new().bold(true);
    /// ```
    #[must_use]
    pub fn bold(mut self, value: bool) -> Self {
        self.bold = Some(value);
        self
    }

    /// Sets italic on or off
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::RunProperties;
    /// let props = RunProperties::new().italic(true);
    /// ```
    #[must_use]
    pub fn italic(mut self, value: bool) -> Self {
        self.italic = Some(value);
        self
    }

    /// Sets the run color
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Color, RunProperties};
    /// let props = RunProperties::new().color(Color::red());
    /// ```
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the font size
    ///
    /// Font sizes are set in half-points, but it is normally convenient
    /// to use the [`Points`][crate::Points] type instead. Note that, because
    /// the underlying value is stored in half-points, values are rounded to
    /// the nearest half-point.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Points, RunProperties};
    /// let props = RunProperties::new().size(Points(12.5));
    /// ```
    #[must_use]
    pub fn size(mut self, size: impl Into<HalfPoints>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Sets the run font
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::RunProperties;
    /// let props = RunProperties::new().font("Arial");
    /// ```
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
