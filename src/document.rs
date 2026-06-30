use crate::paragraph::Paragraph;

/// A block-level item in the document body
///
/// v0.1 supports paragraphs only. This enum exists so that tables and other
/// block-level items can be added later without changing the shape of the
/// document body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// A paragraph.
    Paragraph(Paragraph),
}

impl From<Paragraph> for Block {
    fn from(value: Paragraph) -> Self {
        Block::Paragraph(value)
    }
}

impl From<&str> for Block {
    fn from(value: &str) -> Self {
        Block::Paragraph(Paragraph::from(value))
    }
}

impl From<String> for Block {
    fn from(value: String) -> Self {
        Block::Paragraph(Paragraph::from(value))
    }
}
