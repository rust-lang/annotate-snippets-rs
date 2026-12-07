use annotate_snippets::{AnnotationKind, Level, Renderer, Snippet, renderer::DecorStyle};
use snapbox::{assert_data_eq, file};

const SOURCE: &str = r#"                annotations: vec![SourceAnnotation {
                label: "expected struct `annotate_snippets::snippet::Slice`, found reference"
                    ,
                range: <22, 25>,"#;

#[test]
fn hardcoded() {
    let report = &[
        Level::ERROR
            .primary_title("expected type, found `22`")
            .element(
                Snippet::source(SOURCE)
                    .line_start(26)
                    .path("footer.rs")
                    .url("file://sample_hostname/home/user/footer.rs:28")
                    .annotation(AnnotationKind::Primary.span(193..195).label(
                        "expected struct `annotate_snippets::snippet::Slice`, found reference",
                    ))
                    .annotation(
                        AnnotationKind::Context
                            .span(34..50)
                            .label("while parsing this struct"),
                    ),
            ),
        Level::ERROR
            .primary_title("expected type, found `22`")
            .element(
                Snippet::source(SOURCE)
                    .line_start(26)
                    .section("cell 1")
                    .url("file:///example.ipynb")
                    .annotation(AnnotationKind::Primary.span(0..1)),
            ),
    ];

    let expected_ascii = file!["hyperlink_hardcoded.ascii.term.svg": TermSvg];
    let renderer_ascii = Renderer::styled().decor_style(DecorStyle::Ascii);
    assert_data_eq!(renderer_ascii.render(report), expected_ascii);

    let expected_no_graphics = file!["hyperlink_hardcoded.no_graphics.term.svg": TermSvg];
    let renderer_no_graphics = renderer_ascii.no_graphics(true);
    assert_data_eq!(renderer_no_graphics.render(report), expected_no_graphics);
}
