use crate::{
    Result,
    units::{Inches, Twips},
    xml_writer::WriteXml,
};
use std::io::Write;
use xml::writer::{EventWriter, XmlEvent};

/// Page orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageOrientation {
    /// Portrait orientation
    Portrait,

    /// Landscape orientation
    Landscape,
}

/// Page size
///
/// Page size is calculated in twips (1/20th of a point). It is usually more
/// convenient to use [`Inches`][crate::Inches] or [`Mm`][crate::Mm] instead, or
/// to use the predefined [`a4`][Self::a4] and [`a5`][Self::a5] methods.
///
/// # Examples
///
/// ```
/// use docx_basic::PageSize;
///
/// let size = PageSize::a4();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageSize {
    pub(crate) width: Twips,
    pub(crate) height: Twips,
    pub(crate) orientation: PageOrientation,
}

impl PageSize {
    /// Creates a custom page size
    ///
    /// Page size is calculated in twips (1/20th of a point).
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Inches, PageSize};
    ///
    /// let size = PageSize::new(Inches(8.5), Inches(11.0));
    /// ```
    pub fn new(width: impl Into<Twips>, height: impl Into<Twips>) -> Self {
        Self {
            width: width.into(),
            height: height.into(),
            orientation: PageOrientation::Portrait,
        }
    }

    /// A4 page size
    ///
    /// ```
    /// use docx_basic::PageSize;
    ///
    /// let size = PageSize::a4();
    /// ```
    #[must_use]
    pub fn a4() -> Self {
        Self::new(Twips(11906), Twips(16838))
    }

    /// A5 page size
    ///
    /// ```
    /// use docx_basic::PageSize;
    ///
    /// let size = PageSize::a5();
    /// ```
    #[must_use]
    pub fn a5() -> Self {
        Self::new(Twips(8391), Twips(11906))
    }

    /// Sets portrait orientation
    ///
    /// ```
    /// use docx_basic::PageSize;
    ///
    /// let size = PageSize::a4().portrait();
    /// ```
    #[must_use]
    pub fn portrait(mut self) -> Self {
        if self.orientation == PageOrientation::Landscape {
            self.switch_orientation();
        }
        self.orientation = PageOrientation::Portrait;
        self
    }

    /// Sets landscape orientation
    ///
    /// ```
    /// use docx_basic::PageSize;
    ///
    /// let size = PageSize::a4().landscape();
    /// ```
    #[must_use]
    pub fn landscape(mut self) -> Self {
        if self.orientation == PageOrientation::Portrait {
            self.switch_orientation();
        }
        self.orientation = PageOrientation::Landscape;
        self
    }

    fn switch_orientation(&mut self) {
        std::mem::swap(&mut self.width, &mut self.height);
    }
}

impl Default for PageSize {
    fn default() -> Self {
        Self::a4()
    }
}

/// Page margins
///
/// Page margins are specified in twips (1/20th of a point), but it is
/// usually more convenient to construct these with [`Inches`][`crate::Inches`]
/// or [`Mm`][`crate::Mm`].
///
/// # Examples
///
/// ## Manual construction
/// ```
/// use docx_basic::{Docx, Inches, PageMargins, SectionProperties};
///
/// let doc = Docx::new().section(
///     SectionProperties::new().page_margins(
///         PageMargins::new(Inches(1.0), Inches(1.5), Inches(2.0), Inches(1.5))
///     )
/// );
/// assert!(doc.validate().is_ok());
/// ```
///
/// ## Construction with [`page_margins_with`][crate::SectionProperties::page_margins_with]
///
/// ```
/// use docx_basic::{Docx, Inches, SectionProperties};
///
/// let doc = Docx::new().section(
///     SectionProperties::new().page_margins_with(|margins| margins.top(Inches(1.0)))
/// );
/// assert!(doc.validate().is_ok());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageMargins {
    pub(crate) top: Twips,
    pub(crate) right: Twips,
    pub(crate) bottom: Twips,
    pub(crate) left: Twips,
}

impl PageMargins {
    /// Creates page margins
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Inches, PageMargins};
    ///
    /// let margins = PageMargins::new(Inches(1.0), Inches(1.5), Inches(2.0), Inches(1.5));
    /// ```
    pub fn new(
        top: impl Into<Twips>,
        right: impl Into<Twips>,
        bottom: impl Into<Twips>,
        left: impl Into<Twips>,
    ) -> Self {
        Self {
            top: top.into(),
            right: right.into(),
            bottom: bottom.into(),
            left: left.into(),
        }
    }

    /// Creates equal margins on all sides
    ///
    /// ```
    /// use docx_basic::{Inches, PageMargins};
    ///
    /// let margins = PageMargins::all(Inches(2.0));
    /// ```
    pub fn all(value: impl Into<Twips> + Copy) -> Self {
        Self::new(value, value, value, value)
    }

    /// Sets the top margin
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Inches;
    /// use docx_basic::PageMargins;
    ///
    /// let margins = PageMargins::default().top(Inches(2.0));
    /// ```
    #[must_use]
    pub fn top(self, value: impl Into<Twips>) -> Self {
        Self::new(value, self.right, self.bottom, self.left)
    }

    /// Sets the right margin
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Inches;
    /// use docx_basic::PageMargins;
    ///
    /// let margins = PageMargins::default().right(Inches(2.0));
    /// ```
    #[must_use]
    pub fn right(self, value: impl Into<Twips>) -> Self {
        Self::new(self.top, value, self.bottom, self.left)
    }

    /// Sets the bottom margin
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Inches;
    /// use docx_basic::PageMargins;
    ///
    /// let margins = PageMargins::default().bottom(Inches(2.0));
    /// ```
    #[must_use]
    pub fn bottom(self, value: impl Into<Twips>) -> Self {
        Self::new(self.top, self.right, value, self.left)
    }

    /// Sets the left margin
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Inches;
    /// use docx_basic::PageMargins;
    ///
    /// let margins = PageMargins::default().left(Inches(2.0));
    /// ```
    #[must_use]
    pub fn left(self, value: impl Into<Twips>) -> Self {
        Self::new(self.top, self.right, self.bottom, value)
    }
}

impl Default for PageMargins {
    /// Returns a default set of page margins with all margins set to 1 inch.
    fn default() -> Self {
        Self::all(Inches(1.0))
    }
}

/// Section-level document properties
///
/// v0.1 supports a single section only.
///
/// # Examples
///
/// ```
/// use docx_basic::{Docx, PageSize, SectionProperties};
///
/// let doc = Docx::new().section(SectionProperties::default().page_size(PageSize::a4()));
/// assert!(doc.validate().is_ok());
/// ````
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SectionProperties {
    pub(crate) page_size: PageSize,
    pub(crate) page_margins: PageMargins,
}

impl WriteXml for SectionProperties {
    fn write_xml<W: Write>(&self, writer: &mut EventWriter<W>) -> Result<()> {
        writer.write(XmlEvent::start_element("w:sectPr"))?;

        let width = self.page_size.width.get().to_string();
        let height = self.page_size.height.get().to_string();

        let mut pg_sz = XmlEvent::start_element("w:pgSz")
            .attr("w:w", &width)
            .attr("w:h", &height);

        if self.page_size.orientation == PageOrientation::Landscape {
            pg_sz = pg_sz.attr("w:orient", "landscape");
        }

        writer.write(pg_sz)?;
        writer.write(XmlEvent::end_element())?;

        let top = self.page_margins.top.get().to_string();
        let right = self.page_margins.right.get().to_string();
        let bottom = self.page_margins.bottom.get().to_string();
        let left = self.page_margins.left.get().to_string();

        writer.write(
            XmlEvent::start_element("w:pgMar")
                .attr("w:top", &top)
                .attr("w:right", &right)
                .attr("w:bottom", &bottom)
                .attr("w:left", &left),
        )?;
        writer.write(XmlEvent::end_element())?;

        writer.write(XmlEvent::end_element())?;

        Ok(())
    }
}

impl SectionProperties {
    /// Creates default section properties
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::SectionProperties;
    ///
    /// let props = SectionProperties::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the page size
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, PageSize, SectionProperties};
    ///
    /// let doc = Docx::new().section(SectionProperties::new().page_size(PageSize::a5()));
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn page_size(mut self, page_size: PageSize) -> Self {
        self.page_size = page_size;
        self
    }

    /// Sets the page margins
    ///
    /// Generally you will want to use [`page_margins_with`][Self::page_margins_with] instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Inches, PageMargins, SectionProperties};
    ///
    /// let doc = Docx::new().section(
    ///     SectionProperties::new()
    ///         .page_margins(
    ///             PageMargins::default().left(Inches(2.0)),
    ///         )
    /// );
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn page_margins(mut self, margins: PageMargins) -> Self {
        self.page_margins = margins;
        self
    }

    /// Sets the page margins using a builder pattern
    ///
    /// Note that, in contrast to other `*_with` methods, this method does not
    /// replace the existing [`PageMargins`] instance; it applies the function
    /// to the current margins.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Inches, SectionProperties};
    ///
    /// let doc = Docx::new().section(
    ///     SectionProperties::new()
    ///         .page_margins_with(|m| m.left(Inches(2.0)))
    /// );
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn page_margins_with<F>(self, func: F) -> Self
    where
        F: FnOnce(PageMargins) -> PageMargins,
    {
        self.page_margins(func(self.page_margins))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::units::{Inches, Mm, Twips};
    use crate::xml_writer::write_to_string;

    #[test]
    fn writes_default_section_properties() {
        let section = SectionProperties::new();

        let xml = write_to_string(&section).unwrap();

        assert!(xml.contains("<w:sectPr"));
        assert!(xml.contains("<w:pgSz"));
        assert!(xml.contains(r#"w:w="11906""#));
        assert!(xml.contains(r#"w:h="16838""#));
        assert!(xml.contains("<w:pgMar"));
    }

    #[test]
    fn writes_custom_page_size() {
        let section = SectionProperties::new().page_size(PageSize::new(Inches(5.0), Inches(8.0)));

        let xml = write_to_string(&section).unwrap();

        assert!(xml.contains(r#"w:w="7200""#));
        assert!(xml.contains(r#"w:h="11520""#));
    }

    #[test]
    fn writes_a5_page_size() {
        let section = SectionProperties::new().page_size(PageSize::a5());

        let xml = write_to_string(&section).unwrap();

        assert!(xml.contains(r#"w:w="8391""#));
        assert!(xml.contains(r#"w:h="11906""#));
    }

    #[test]
    fn writes_landscape_orientation() {
        let section = SectionProperties::new().page_size(PageSize::a5().landscape());

        let xml = write_to_string(&section).unwrap();

        assert!(xml.contains(r#"w:orient="landscape""#));
        assert!(xml.contains(r#"w:w="11906""#));
        assert!(xml.contains(r#"w:h="8391""#));
    }

    #[test]
    fn writes_custom_page_margins() {
        let section = SectionProperties::new().page_margins(PageMargins::new(
            Mm(10.0),
            Mm(20.0),
            Mm(30.0),
            Mm(40.0),
        ));

        let xml = write_to_string(&section).unwrap();

        assert!(xml.contains(r#"w:top="567""#));
        assert!(xml.contains(r#"w:right="1134""#));
        assert!(xml.contains(r#"w:bottom="1701""#));
        assert!(xml.contains(r#"w:left="2268""#));
    }

    #[test]
    fn sets_margins_with_methods() {
        let margins = PageMargins::default()
            .top(Twips(100))
            .right(Twips(200))
            .bottom(Twips(300))
            .left(Twips(400));

        assert_eq!(
            margins,
            PageMargins {
                top: Twips(100),
                right: Twips(200),
                bottom: Twips(300),
                left: Twips(400)
            }
        );
    }

    #[test]
    fn writes_equal_page_margins() {
        let section = SectionProperties::new().page_margins(PageMargins::all(Twips(720)));

        let xml = write_to_string(&section).unwrap();

        assert!(xml.contains(r#"w:top="720""#));
        assert!(xml.contains(r#"w:right="720""#));
        assert!(xml.contains(r#"w:bottom="720""#));
        assert!(xml.contains(r#"w:left="720""#));
    }

    #[test]
    fn page_margins_with_applies_to_existing_margins() {
        let section = SectionProperties::new()
            .page_margins(PageMargins::all(Twips(100)))
            .page_margins_with(|m| m.top(Twips(200)));

        assert_eq!(section.page_margins.top, Twips(200));
        assert_eq!(section.page_margins.right, Twips(100));
    }

    #[test]
    fn change_orientation() {
        // default is portrait
        let mut page_size = PageSize::default();
        assert_eq!(page_size.orientation, PageOrientation::Portrait);
        assert_eq!(page_size.width, Twips(11906));
        assert_eq!(page_size.height, Twips(16838));

        // setting portrait again should not change values
        page_size = page_size.portrait();
        assert_eq!(page_size.orientation, PageOrientation::Portrait);
        assert_eq!(page_size.width, Twips(11906));
        assert_eq!(page_size.height, Twips(16838));

        // setting landscape should change
        page_size = page_size.landscape();
        assert_eq!(page_size.orientation, PageOrientation::Landscape);
        assert_eq!(page_size.width, Twips(16838));
        assert_eq!(page_size.height, Twips(11906));

        // setting landscape again should not change
        page_size = page_size.landscape();
        assert_eq!(page_size.orientation, PageOrientation::Landscape);
        assert_eq!(page_size.width, Twips(16838));
        assert_eq!(page_size.height, Twips(11906));

        // setting portrait again should change
        page_size = page_size.portrait();
        assert_eq!(page_size.orientation, PageOrientation::Portrait);
        assert_eq!(page_size.width, Twips(11906));
        assert_eq!(page_size.height, Twips(16838));
    }
}
