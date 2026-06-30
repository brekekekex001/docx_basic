use thiserror::Error;

/// The error type used by `docx-basic`
///
/// Most construction APIs are infallible. Errors usually occur while validating,
/// building, or writing the final `.docx` package.
#[derive(Debug, Error)]
pub enum DocxError {
    /// An error occurred while writing to the filesystem or an arbitrary writer
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// An error occurred while serializing XML
    #[error("XML writing error: {0}")]
    Xml(#[from] xml::writer::Error),

    /// An error occurred while creating the `.docx` ZIP package
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    /// A paragraph refers to a paragraph style that has not been declared
    #[error("undeclared paragraph style: {0}")]
    UndeclaredParagraphStyle(String),

    /// A run refers to a character style that has not been declared
    #[error("undeclared character style: {0}")]
    UndeclaredCharacterStyle(String),

    /// A paragraph style refers to another paragraph style that has not been
    /// declared
    #[error("undeclared base paragraph style: {0}")]
    UndeclaredBaseParagraphStyle(String),

    /// A character style refers to another character style that has not been
    /// declared
    #[error("undeclared base character style: {0}")]
    UndeclaredBaseCharacterStyle(String),

    /// A paragraph style declares a next style that has not been declared
    #[error("undeclared next paragraph style: {0}")]
    UndeclaredNextParagraphStyle(String),

    /// More than one paragraph style declares the same style ID
    #[error("duplicate paragraph style ID: {0}")]
    DuplicateParagraphStyleId(String),

    /// More than one character style declares the same style ID
    #[error("duplicate character style ID: {0}")]
    DuplicateCharacterStyleId(String),

    /// A paragraph style and a character style declare the same style ID
    #[error("style ID is used by both a paragraph style and a character style: {0}")]
    DuplicateStyleId(String),

    /// An invalid color string was encountered
    #[error("invalid color: {0}")]
    InvalidColor(String),

    /// The document is structurally invalid
    #[error("invalid document: {0}")]
    InvalidDocument(String),
}

/// Convenient crate-local result type
pub type Result<T> = std::result::Result<T, DocxError>;
