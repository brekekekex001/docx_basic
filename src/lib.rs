#![warn(clippy::pedantic)]
#![deny(clippy::unwrap_used)]

//! A minimal, style-first DOCX generation library
//!
//! `docx-basic` is a library for generating simple `.docx` files. It is
//! a write-only library, with no provision for reading files. It intentionally
//! supports a small subset of WordprocessingML:
//!
//! - paragraphs
//! - runs
//! - text
//! - tabs
//! - line breaks
//! - paragraph styles
//! - character styles
//! - page size, margins, and orientation
//!
//! The library is deliberately style-first. Paragraphs and runs may reference
//! styles, but direct visual formatting on document content is not exposed.
//! Formatting is defined through paragraph styles, character styles, document
//! defaults, and style properties.
//!
//! # Example
//!
//! ```no_run
//! use docx_basic::*;
//!
//! fn main() -> docx_basic::Result<()> {
//!     Docx::new()
//!         .paragraph("Hello, world!")
//!         .write_file("hello.docx")?;
//!
//!     Ok(())
//! }
//! ```
//!
//! # Validation
//!
//! Construction is generally infallible. Validation happens when a document is
//! built or written. In particular, style references are checked at write time,
//! style IDs must be unique across paragraph and character styles, and missing
//! or duplicate styles will cause validation and building to fail.
//!
//! ```no_run
//! # use docx_basic::*;
//! # fn main() -> docx_basic::Result<()> {
//! let doc = Docx::new()
//!     .paragraph(
//!         Paragraph::new()
//!             .style("missing-style")
//!             .push_text("This will fail validation."),
//!     );
//!
//! assert!(doc.validate().is_err());
//! # Ok(())
//! # }
//! ```
//!
//! # Measurement units
//!
//! The public API uses strongly typed measurement units such as [`Mm`],
//! [`Inches`], [`Points`], [`Twips`], and [`HalfPoints`].
//!
//! Conversions into native WordprocessingML units use [`From`] / [`Into`].
//! Values that are not meaningful document measurements, such as `NaN`
//! or infinity, will panic during conversion.

mod document;
mod docx;
mod error;
mod paragraph;
mod properties;
mod run;
mod section;
mod styles;
mod units;
mod xml_writer;

pub use crate::document::Block;
pub use crate::docx::Docx;
pub use crate::error::{DocxError, Result};
pub use crate::paragraph::Paragraph;
pub use crate::properties::*;
pub use crate::run::{Run, RunChild};
pub use crate::section::*;
pub use crate::styles::*;
pub use crate::units::*;
