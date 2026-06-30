use docx_basic::Docx;

// This example demonstrates a validation failure when writing a docx file.
// Because it applies an `h1` style that doesn't exist in the document,
// the writer will fail with an `UndeclaredParagraphStyle` error.

fn main() -> docx_basic::Result<()> {
    std::fs::create_dir_all("target/docx-basic-output")?;

    let result = Docx::new()
        .title("Example: Hello with styles")
        .creator("docx_basic")
        .paragraph_with(|p| p.push_text("Hello from docx_basic").style("h1"))
        .write_file("target/docx-basic-output/hello_styles.docx");

    assert!(matches!(
        result,
        Err(docx_basic::DocxError::UndeclaredParagraphStyle(_))
    ));

    Ok(())
}
