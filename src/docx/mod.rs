mod metadata;
mod parts;
#[cfg(test)]
mod tests;
mod writer;

use crate::{
    Block, CharacterStyle, Color, DocxError, Paragraph, ParagraphStyle, Result, SectionProperties,
    StyleCollection,
};
use metadata::Metadata;
use std::collections::HashSet;

/// A DOCX document
///
/// `Docx` is the main public type in the crate. It represents a complete
/// `.docx` document that can be validated and written to a file.
///
/// The v0.1 document model supports paragraphs only. Empty documents are valid;
/// when written, an empty document receives a single empty paragraph so that
/// Word can open it cleanly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Docx {
    pub(crate) metadata: Metadata,
    pub(crate) styles: StyleCollection,
    pub(crate) blocks: Vec<Block>,
    pub(crate) section: SectionProperties,
}

impl Docx {
    /// Creates an empty document with default styles, default metadata, and
    /// default section properties
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new();
    /// assert!(doc.validate().is_ok()); // an  empty document passes validation
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self {
            metadata: Metadata::new(),
            styles: StyleCollection::new(),
            blocks: Vec::new(),
            section: SectionProperties::new(),
        }
    }

    /// Sets the document title
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new().title("My Document");
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.metadata.title = title.into();
        self
    }

    /// Sets the document creator
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new().creator("John Doe");
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn creator(mut self, creator: impl Into<String>) -> Self {
        self.metadata.creator = creator.into();
        self
    }

    /// Replaces the document style collection
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, StyleCollection};
    ///
    /// let doc = Docx::new().styles(StyleCollection::new());
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn styles(mut self, styles: StyleCollection) -> Self {
        self.styles = styles;
        self
    }

    /// Replaces the document style collection with an empty one
    ///
    /// Any existing styles are discarded.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new().without_default_styles();
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn without_default_styles(mut self) -> Self {
        self.styles = StyleCollection::empty();
        self
    }

    /// Adds a paragraph style to the document style collection
    ///
    /// Generally you should prefer [`Docx::paragraph_style_with`] over this method.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, ParagraphStyle};
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style(ParagraphStyle::new("my_style"))
    ///     .paragraph_with(|para| para.style("my_style"));
    ///
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn paragraph_style(mut self, style: ParagraphStyle) -> Self {
        self.styles = self.styles.paragraph_style(style);
        self
    }

    /// Adds a paragraph style to the document style collection using a builder function
    ///
    /// A new [`ParagraphStyle`] is created using the provided `id`. It is then passed to
    /// the provided `func` to allow customization before being added to the style collection.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style_with("my_style", |style| style.name("My Style"))
    ///     .paragraph_with(|para| para.style("my_style"));
    ///
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn paragraph_style_with<F>(self, id: impl Into<String>, func: F) -> Self
    where
        F: FnOnce(ParagraphStyle) -> ParagraphStyle,
    {
        self.paragraph_style(func(ParagraphStyle::new(id.into())))
    }

    /// Adds a character style to the document style collection
    ///
    /// Generally you should prefer [`Docx::character_style_with`] over this method.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, CharacterStyle};
    ///
    /// let doc = Docx::new()
    ///     .character_style(CharacterStyle::new("my_style"))
    ///     .paragraph_with(|para| para.run_with(|run| run.style("my_style")));
    ///
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn character_style(mut self, style: CharacterStyle) -> Self {
        self.styles = self.styles.character_style(style);
        self
    }

    /// Adds a character style to the document style collection using a builder function
    ///
    /// A new [`CharacterStyle`] is created using the provided `id`. It is then passed to
    /// the provided `func` to allow customization before being added to the style collection.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .character_style_with("my_style", |style| style.name("My Style"))
    ///     .paragraph_with(|para| para.run_with(|run| run.style("my_style")));
    ///
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn character_style_with<F>(self, id: impl Into<String>, func: F) -> Self
    where
        F: FnOnce(CharacterStyle) -> CharacterStyle,
    {
        self.character_style(func(CharacterStyle::new(id.into())))
    }

    /// Sets section properties
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, SectionProperties};
    ///
    /// let doc = Docx::new()
    ///     .section(SectionProperties::new());
    ///
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn section(mut self, section: SectionProperties) -> Self {
        self.section = section;
        self
    }

    /// Adds a block to the document
    ///
    /// Currently only [`Paragraph`] blocks are supported.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::{Docx, Paragraph};
    ///
    /// let doc = Docx::new()
    ///     .block(Paragraph::new());
    ///
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn block(mut self, block: impl Into<Block>) -> Self {
        self.blocks.push(block.into());
        self
    }

    /// Adds a paragraph to the document
    ///
    /// Generally you should prefer [`Docx::paragraph_with`] over this method.
    ///
    /// Note that any type that implements `Into<Paragraph>` may be passed to this
    /// method. This includes strings and string slices, which will be converted to
    /// an unstyled [`Paragraph`] containing the text.
    ///
    /// # Examples
    ///
    /// ## Using a [`Paragraph`] instance
    /// ```
    /// use docx_basic::{Docx, Paragraph};
    ///
    /// let doc = Docx::new()
    ///     .paragraph(Paragraph::new());
    /// assert!(doc.validate().is_ok());
    /// ```
    ///
    /// ## Using a string slice
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .paragraph("Hello world");
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn paragraph(mut self, paragraph: impl Into<Paragraph>) -> Self {
        self.blocks.push(Block::Paragraph(paragraph.into()));
        self
    }

    /// Adds a paragraph to the document using a callback function
    ///
    /// A new [`Paragraph`] is created and passed to the callback function for modification
    /// before it is added to the document.
    ///
    /// # Examples
    ///
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new()
    ///     .paragraph_with(|p| p.push_text("Hello world"));
    ///
    /// assert!(doc.validate().is_ok());
    /// ```
    #[must_use]
    pub fn paragraph_with<F>(self, func: F) -> Self
    where
        F: FnOnce(Paragraph) -> Paragraph,
    {
        self.paragraph(func(Paragraph::new()))
    }

    /// Validates the document
    ///
    /// This method is called automatically by [`write_file`](Self::write_file).
    /// Call it directly only when you want to check a document without writing it.
    ///
    /// # Errors
    ///
    /// If the document is invalid, this will return [`crate::DocxError`].
    ///
    /// # Examples
    ///
    /// ## Empty document
    /// ```
    /// use docx_basic::Docx;
    ///
    /// let doc = Docx::new();
    /// assert!(doc.validate().is_ok());
    /// ```
    ///
    /// ## Successful validation with valid styling
    /// ```
    /// use docx_basic::{Alignment, Docx};
    ///
    /// let doc = Docx::new()
    ///     .paragraph_style_with("h1", |style| {
    ///         style.paragraph_properties_with(|props| {
    ///             props.alignment(Alignment::Center)
    ///         })
    ///     })
    ///     .paragraph_with(|para| para.style("h1").push_text("Hello, World!"));
    /// assert!(doc.validate().is_ok());
    /// ```
    ///
    /// ## Invalid document
    /// ```
    /// use docx_basic::{Docx, DocxError};
    ///
    /// let doc = Docx::new().paragraph_with(|para| {
    ///     para.style("h1") // this style does not exist
    /// });
    /// assert!(doc.validate().is_err());
    /// assert!(matches!(doc.validate(), Err(DocxError::UndeclaredParagraphStyle(_))));
    /// ```
    pub fn validate(&self) -> Result<()> {
        self.validate_styles()
    }

    // todo:
    // * validate colors
    // * validate ids
    fn validate_styles(&self) -> Result<()> {
        self.validate_style_ids_are_unique()?;

        for style in &self.styles.paragraph_styles {
            if let Some(base) = &style.based_on
                && !self.styles.has_paragraph_style(base)
            {
                return Err(DocxError::UndeclaredBaseParagraphStyle(base.clone()));
            }

            if let Some(next) = &style.next
                && !self.styles.has_paragraph_style(next)
            {
                return Err(DocxError::UndeclaredNextParagraphStyle(next.clone()));
            }

            if let Some(color) = &style.run_properties.color {
                validate_color(color)?;
            }
        }

        for style in &self.styles.character_styles {
            if let Some(base) = &style.based_on
                && !self.styles.has_character_style(base)
            {
                return Err(DocxError::UndeclaredBaseCharacterStyle(base.clone()));
            }

            if let Some(color) = &style.run_properties.color {
                validate_color(color)?;
            }
        }

        for block in &self.blocks {
            match block {
                Block::Paragraph(paragraph) => {
                    if let Some(style) = &paragraph.style
                        && !self.styles.has_paragraph_style(style)
                    {
                        return Err(DocxError::UndeclaredParagraphStyle(style.clone()));
                    }

                    for run in &paragraph.runs {
                        if let Some(style) = &run.style
                            && !self.styles.has_character_style(style)
                        {
                            return Err(DocxError::UndeclaredCharacterStyle(style.clone()));
                        }
                    }
                }
            }
        }

        Ok(())
    }

    fn validate_style_ids_are_unique(&self) -> Result<()> {
        let mut paragraph_ids = HashSet::new();

        for style in &self.styles.paragraph_styles {
            if !paragraph_ids.insert(style.id.as_str()) {
                return Err(DocxError::DuplicateParagraphStyleId(style.id.clone()));
            }
        }

        let mut character_ids = HashSet::new();

        for style in &self.styles.character_styles {
            if !character_ids.insert(style.id.as_str()) {
                return Err(DocxError::DuplicateCharacterStyleId(style.id.clone()));
            }

            if paragraph_ids.contains(style.id.as_str()) {
                return Err(DocxError::DuplicateStyleId(style.id.clone()));
            }
        }

        Ok(())
    }
}

fn validate_color(color: &Color) -> Result<()> {
    let color_raw = color.as_str();
    if color_raw.len() != 6 {
        return Err(DocxError::InvalidColor(color_raw.to_string()));
    }
    for c in color_raw.chars() {
        if !c.is_ascii_hexdigit() {
            return Err(DocxError::InvalidColor(color_raw.to_string()));
        }
    }
    Ok(())
}

impl Default for Docx {
    /// Creates a new [`Docx`] instance with default settings.
    ///
    /// This is equivalent to calling [`Docx::new()`].
    fn default() -> Self {
        Self::new()
    }
}
