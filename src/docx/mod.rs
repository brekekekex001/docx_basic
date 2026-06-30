mod parts;
#[cfg(test)]
mod tests;
mod writer;

use crate::{
    Block, CharacterStyle, DocxError, Metadata, Paragraph, ParagraphStyle, Result,
    SectionProperties, StyleCollection,
};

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
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.metadata.title = title.into();
        self
    }

    /// Sets the document creator
    #[must_use]
    pub fn creator(mut self, creator: impl Into<String>) -> Self {
        self.metadata.creator = creator.into();
        self
    }

    /// Replaces the document style collection
    #[must_use]
    pub fn styles(mut self, styles: StyleCollection) -> Self {
        self.styles = styles;
        self
    }

    /// Replaces the document style collection with an empty one
    ///
    /// Any existing styles are discarded.
    #[must_use]
    pub fn without_default_styles(mut self) -> Self {
        self.styles = StyleCollection::empty();
        self
    }

    /// Adds a paragraph style to the document style collection
    #[must_use]
    pub fn paragraph_style(mut self, style: ParagraphStyle) -> Self {
        self.styles = self.styles.paragraph_style(style);
        self
    }

    /// Adds a paragraph style to the document style collection using a builder function
    #[must_use]
    pub fn paragraph_style_with<F>(self, id: impl Into<String>, func: F) -> Self
    where
        F: FnOnce(ParagraphStyle) -> ParagraphStyle,
    {
        self.paragraph_style(func(ParagraphStyle::new(id.into())))
    }

    /// Adds a character style to the document style collection
    #[must_use]
    pub fn character_style(mut self, style: CharacterStyle) -> Self {
        self.styles = self.styles.character_style(style);
        self
    }

    /// Adds a character style to the document style collection using a builder function
    #[must_use]
    pub fn character_style_with<F>(self, id: impl Into<String>, func: F) -> Self
    where
        F: FnOnce(CharacterStyle) -> CharacterStyle,
    {
        self.character_style(func(CharacterStyle::new(id.into())))
    }

    /// Sets section properties
    #[must_use]
    pub fn section(mut self, section: SectionProperties) -> Self {
        self.section = section;
        self
    }

    /// Adds a block to the document
    #[must_use]
    pub fn block(mut self, block: impl Into<Block>) -> Self {
        self.blocks.push(block.into());
        self
    }

    /// Adds a paragraph to the document
    #[must_use]
    pub fn paragraph(mut self, paragraph: impl Into<Paragraph>) -> Self {
        self.blocks.push(Block::Paragraph(paragraph.into()));
        self
    }

    /// Adds a paragraph to the document using a callback function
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
    pub fn validate(&self) -> Result<()> {
        self.validate_styles()
    }

    // todo:
    // * detect duplicate styles
    // * validate colors
    fn validate_styles(&self) -> Result<()> {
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
        }

        for style in &self.styles.character_styles {
            if let Some(base) = &style.based_on
                && !self.styles.has_character_style(base)
            {
                return Err(DocxError::UndeclaredBaseCharacterStyle(base.clone()));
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
}

impl Default for Docx {
    fn default() -> Self {
        Self::new()
    }
}
