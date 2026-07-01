use docx_basic::{
    Alignment, Color, Docx, Inches, LineSpacing, PageMargins, Points, SectionProperties,
};

fn main() -> docx_basic::Result<()> {
    std::fs::create_dir_all("target/docx-basic-output")?;

    Docx::new()
        .title("Example: Hello with styles")
        .creator("docx_basic")
        .section(
            SectionProperties::new().page_margins(PageMargins::all(Inches(0.5)).top(Inches(1.5))),
        )
        .without_default_styles()
        .paragraph_style_with("Normal", |style| {
            style
                .name("Normal")
                .paragraph_properties_with(|props| props.alignment(Alignment::Justified))
                .run_properties_with(|props| props.font("Arial").color(Color::black()))
        })
        .paragraph_style_with("h1", |style| {
            style
                .name("Heading01")
                .based_on("Normal")
                .run_properties_with(|props| {
                    props.bold(true).size(Points(18.0)).color(Color::red())
                })
                .paragraph_properties_with(|props| {
                    props.spacing_with(|spacing| spacing.line_spacing(LineSpacing::multiple(1.8)))
                })
        })
        .paragraph_style_with("body", |style| {
            style
                .run_properties_with(|props| props.font("Times New Roman").size(Points(14.0)))
                .name("Body")
        })
        .character_style_with("italic", |style| {
            style
                .name("Italic")
                .run_properties_with(|props| props.italic(true))
        })
        .paragraph_with(|p| {
            p.style("h1")
                .run_with(|r| r.push_text("Hello from docx_basic"))
        })
        .paragraph_with(|p| {
            p.style("body")
                .run_with(|r| r.push_text("This is example content"))
        })
        .paragraph_with(|p| {
            p.style("Normal").run_with(|r| {
                r.push_text("This text should be styled with the document's 'Normal' style")
            })
        })
        .paragraph_with(|p| {
            p.style("body")
                .run_with(|r| r.style("italic").push_text("Hi there").tab())
                .run_with(|r| {
                    r.push_text("docx_basic")
                        .line_break()
                        .push_text("simple docx generator")
                })
                .push_text_with_breaks("Content\n\nMore content\n")
        })
        .write_file("target/docx-basic-output/hello_styles.docx")?;

    Ok(())
}
