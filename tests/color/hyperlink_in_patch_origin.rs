use annotate_snippets::{Level, Patch, Renderer, Snippet, renderer::DecorStyle};
use snapbox::{assert_data_eq, file};

#[test]
fn in_patch_origin() {
    let report = &[
        Level::ERROR
            .primary_title("<sample error message>")
            .element(
                Snippet::source(
                    "\t\t\tts.into_iter().map(|t| {\n\t\t\t\t(is_true, t)\n\t\t\t}).flatten()\n",
                )
                .line_start(6)
                .path("issue_371.rs")
                .url("file://sample_hostname/home/user/issue_371.rs:6")
                .patch(Patch::new(17..50, "")),
            ),
        Level::ERROR
            .primary_title("<sample error message>")
            .element(
                Snippet::source(
                    "\t\t\tts.into_iter().map(|t| {\n\t\t\t\t(is_true, t)\n\t\t\t}).flatten()\n",
                )
                .line_start(6)
                .section("cell 1")
                .url("file:///example.ipynb")
                .patch(Patch::new(17..50, "")),
            ),
    ];

    let expected_ascii = file!["hyperlink_in_patch_origin.ascii.term.svg": TermSvg];
    let renderer_ascii = Renderer::styled().decor_style(DecorStyle::Ascii);
    assert_data_eq!(renderer_ascii.render(report), expected_ascii);

    let expected_no_graphics = file!["hyperlink_in_patch_origin.no_graphics.term.svg": TermSvg];
    let renderer_no_graphics = renderer_ascii.no_graphics(true);
    assert_data_eq!(renderer_no_graphics.render(report), expected_no_graphics);
}
