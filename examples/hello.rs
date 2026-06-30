use docx_basic::Docx;

fn main() -> docx_basic::Result<()> {
    std::fs::create_dir_all("target/docx-basic-output")?;

    Docx::new()
        .paragraph("Hello from docx-basic.")
        .write_file("target/docx-basic-output/hello.docx")?;

    Ok(())
}
