use annotate_snippets::{
    AnnotationKind, Level, Renderer, Snippet, SourceLocation, renderer::DecorStyle,
};
use snapbox::{assert_data_eq, file};

const SOURCE: &str = r#"                annotations: vec![SourceAnnotation {
                label: "expected struct `annotate_snippets::snippet::Slice`, found reference"
                    ,
                range: <22, 25>,"#;

#[test]
fn with_formatter() {
    let report = &[
        Level::ERROR
            .primary_title("expected expression, found `<`")
            .element(
                Snippet::source(SOURCE)
                    .line_start(26)
                    .path("bad_expression.rs")
                    .url(|loc: SourceLocation<'_>| {
                        let line = loc.line;
                        format!(
                            "file://sample_hostname/home/user/footer.rs:{}",
                            line.unwrap()
                        )
                    })
                    .annotation(
                        AnnotationKind::Primary
                            .span(192..193)
                            .label("expected expression, found `<`"),
                    ),
            ),
        Level::ERROR
            .primary_title("expected expression, found `<`")
            .element(
                Snippet::source(SOURCE)
                    .line_start(26)
                    .section("example.ipynb")
                    .url(|loc: SourceLocation<'_>| {
                        format!("file://example.ipynb:{}", loc.section.unwrap())
                    })
                    .annotation(
                        AnnotationKind::Primary
                            .span(192..193)
                            .label("expected expression, found `<`"),
                    ),
            ),
    ];

    let expected_ascii = file!["hyperlink_with_formatter.ascii.term.svg": TermSvg];
    let renderer_ascii = Renderer::styled().decor_style(DecorStyle::Ascii);
    assert_data_eq!(renderer_ascii.render(report), expected_ascii);

    let expected_no_graphics = file!["hyperlink_with_formatter.no_graphics.term.svg": TermSvg];
    let renderer_no_graphics = renderer_ascii.no_graphics(true);
    assert_data_eq!(renderer_no_graphics.render(report), expected_no_graphics);
}
