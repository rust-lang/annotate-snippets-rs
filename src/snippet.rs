//! Structures used as an input for the library.

use alloc::borrow::{Cow, ToOwned};
use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::{vec, vec::Vec};
use core::borrow::Borrow;
use core::fmt::{self, Debug, Display, Formatter};
use core::ops::Range;
use core::panic::RefUnwindSafe;
use core::panic::UnwindSafe;

use crate::Level;

pub(crate) const ERROR_TXT: &str = "error";
pub(crate) const HELP_TXT: &str = "help";
pub(crate) const INFO_TXT: &str = "info";
pub(crate) const NOTE_TXT: &str = "note";
pub(crate) const WARNING_TXT: &str = "warning";

/// A [diagnostic message][Title] and any associated [context][Element] to help users
/// understand it
///
/// The first [`Group`] is the ["primary" group][Level::primary_title], ie it contains the diagnostic
/// message.
///
/// All subsequent [`Group`]s are for distinct pieces of [context][Level::secondary_title].
/// The primary group will be visually distinguished to help tell them apart.
pub type Report<'a> = &'a [Group<'a>];

#[derive(Clone, Debug, Default)]
pub(crate) struct Id<'a> {
    pub(crate) id: Option<Cow<'a, str>>,
    pub(crate) url: Option<Cow<'a, str>>,
}

/// A [`Title`] with supporting [context][Element] within a [`Report`]
///
/// [Decor][crate::renderer::DecorStyle] is used to visually connect [`Element`]s of a `Group`.
///
/// Generally, you will create separate group's for:
/// - New [`Snippet`]s, especially if they need their own [`AnnotationKind::Primary`]
/// - Each logically distinct set of [suggestions][Patch`]
///
/// # Example
///
/// ```rust
/// # #[allow(clippy::needless_doctest_main)]
#[doc = include_str!("../examples/highlight_message.rs")]
/// ```
#[doc = include_str!("../examples/highlight_message.svg")]
#[derive(Clone, Debug)]
pub struct Group<'a> {
    pub(crate) primary_level: Level<'a>,
    pub(crate) title: Option<Title<'a>>,
    pub(crate) elements: Vec<Element<'a>>,
}

impl<'a> Group<'a> {
    /// Create group with a [`Title`], deriving [`AnnotationKind::Primary`] from its [`Level`]
    pub fn with_title(title: Title<'a>) -> Self {
        let level = title.level.clone();
        let mut x = Self::with_level(level);
        x.title = Some(title);
        x
    }

    /// Create a title-less group with a primary [`Level`] for [`AnnotationKind::Primary`]
    ///
    /// # Example
    ///
    /// ```rust
    /// # #[allow(clippy::needless_doctest_main)]
    #[doc = include_str!("../examples/elide_header.rs")]
    /// ```
    #[doc = include_str!("../examples/elide_header.svg")]
    pub fn with_level(level: Level<'a>) -> Self {
        Self {
            primary_level: level,
            title: None,
            elements: vec![],
        }
    }

    /// Append an [`Element`] that adds context to the [`Title`]
    pub fn element(mut self, section: impl Into<Element<'a>>) -> Self {
        self.elements.push(section.into());
        self
    }

    /// Append [`Element`]s that adds context to the [`Title`]
    pub fn elements(mut self, sections: impl IntoIterator<Item = impl Into<Element<'a>>>) -> Self {
        self.elements.extend(sections.into_iter().map(Into::into));
        self
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty() && self.title.is_none()
    }
}

/// A section of content within a [`Group`]
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Element<'a> {
    Message(Message<'a>),
    Cause(Snippet<'a, Annotation<'a>>),
    Suggestion(Snippet<'a, Patch<'a>>),
    Origin(Origin<'a>),
    Padding(Padding),
}

impl<'a> From<Message<'a>> for Element<'a> {
    fn from(value: Message<'a>) -> Self {
        Element::Message(value)
    }
}

impl<'a> From<Snippet<'a, Annotation<'a>>> for Element<'a> {
    fn from(value: Snippet<'a, Annotation<'a>>) -> Self {
        Element::Cause(value)
    }
}

impl<'a> From<Snippet<'a, Patch<'a>>> for Element<'a> {
    fn from(value: Snippet<'a, Patch<'a>>) -> Self {
        Element::Suggestion(value)
    }
}

impl<'a> From<Origin<'a>> for Element<'a> {
    fn from(value: Origin<'a>) -> Self {
        Element::Origin(value)
    }
}

impl From<Padding> for Element<'_> {
    fn from(value: Padding) -> Self {
        Self::Padding(value)
    }
}

/// A whitespace [`Element`] in a [`Group`]
#[derive(Clone, Debug)]
pub struct Padding;

/// A title that introduces a [`Group`], describing the main point
///
/// To create a `Title`, see [`Level::primary_title`] or [`Level::secondary_title`].
///
/// # Example
///
/// ```rust
/// # use annotate_snippets::*;
/// let report = &[
///     Group::with_title(
///         Level::ERROR.primary_title("mismatched types").id("E0308")
///     ),
///     Group::with_title(
///         Level::HELP.secondary_title("function defined here")
///     ),
/// ];
/// ```
#[derive(Clone, Debug)]
pub struct Title<'a> {
    pub(crate) level: Level<'a>,
    pub(crate) id: Option<Id<'a>>,
    pub(crate) footnote_marker: Option<Cow<'a, str>>,
    pub(crate) text: Cow<'a, str>,
    pub(crate) allows_styling: bool,
}

impl<'a> Title<'a> {
    /// The category for this [`Report`]
    ///
    /// Useful for looking searching for more information to resolve the diagnostic.
    ///
    /// <div class="warning">
    ///
    /// Text passed to this function is considered "untrusted input", as such
    /// all text is passed through a normalization function. Styled text is
    /// not allowed to be passed to this function.
    ///
    /// </div>
    pub fn id(mut self, id: impl Into<Cow<'a, str>>) -> Self {
        self.id.get_or_insert(Id::default()).id = Some(id.into());
        self
    }

    /// Provide a URL for [`Title::id`] for more information on this diagnostic
    ///
    /// <div class="warning">
    ///
    /// This is only relevant if `id` is present
    ///
    /// </div>
    pub fn id_url(mut self, url: impl Into<Cow<'a, str>>) -> Self {
        self.id.get_or_insert(Id::default()).url = Some(url.into());
        self
    }

    /// Append a footnote marker to the title
    ///
    /// The caller is responsible for rendering the footnote.
    ///
    /// <div class="warning">
    ///
    /// Text passed to this function is considered "untrusted input", as such
    /// all text is passed through a normalization function. Styled text is
    /// not allowed to be passed to this function.
    ///
    /// </div>
    pub fn footnote(mut self, marker: impl Into<OptionCow<'a>>) -> Self {
        self.footnote_marker = marker.into().0;
        self
    }

    /// Append an [`Element`] that adds context to the [`Title`]
    pub fn element(self, section: impl Into<Element<'a>>) -> Group<'a> {
        Group::with_title(self).element(section)
    }

    /// Append [`Element`]s that adds context to the [`Title`]
    pub fn elements(self, sections: impl IntoIterator<Item = impl Into<Element<'a>>>) -> Group<'a> {
        Group::with_title(self).elements(sections)
    }
}

/// A text [`Element`] in a [`Group`]
///
/// See [`Level::message`] to create this.
#[derive(Clone, Debug)]
pub struct Message<'a> {
    pub(crate) level: Level<'a>,
    pub(crate) text: Cow<'a, str>,
}

/// A source view [`Element`] in a [`Group`]
///
/// If you do not have [source][Snippet::source] available, see instead [`Origin`]
///
/// `Snippet`s come in the following styles (`T`):
/// - With [`Annotation`]s, see [`Snippet::annotation`]
/// - With [`Patch`]s, see [`Snippet::patch`]
#[derive(Clone, Debug)]
pub struct Snippet<'a, T> {
    pub(crate) path: Option<Cow<'a, str>>,
    pub(crate) section: Option<Cow<'a, str>>,
    pub(crate) line_start: usize,
    pub(crate) source: Cow<'a, str>,
    pub(crate) markers: Vec<T>,
    pub(crate) url: Option<UrlProviderWrapper>,
    pub(crate) line_numbering: bool,
    pub(crate) fold: bool,
}

impl<'a, T: Clone> Snippet<'a, T> {
    /// The source code to be rendered
    ///
    /// <div class="warning">
    ///
    /// Text passed to this function is considered "untrusted input", as such
    /// all text is passed through a normalization function. Pre-styled text is
    /// not allowed to be passed to this function.
    ///
    /// </div>
    pub fn source(source: impl Into<Cow<'a, str>>) -> Self {
        Self {
            path: None,
            section: None,
            line_start: 1,
            source: source.into(),
            markers: vec![],
            url: None,
            line_numbering: true,
            fold: true,
        }
    }

    /// Whether to show the line number for each line (default: `true`)
    ///
    /// The default is `line_numbering(true)`, showing line numbers
    pub fn line_numbering(mut self, yes: bool) -> Self {
        self.line_numbering = yes;
        self
    }

    /// When manually [`fold`][Self::fold]ing,
    /// the [`source`][Self::source]s line offset from the original start
    pub fn line_start(mut self, line_start: usize) -> Self {
        self.line_start = line_start;
        self
    }

    /// The location of the [`source`][Self::source] (e.g. a path)
    ///
    /// <div class="warning">
    ///
    /// Text passed to this function is considered "untrusted input", as such
    /// all text is passed through a normalization function. Pre-styled text is
    /// not allowed to be passed to this function.
    ///
    /// </div>
    pub fn path(mut self, path: impl Into<OptionCow<'a>>) -> Self {
        self.path = path.into().0;
        self
    }

    /// The URL to the [`source`][Self::source].
    ///
    /// Make sure to follow [the OSC 8 reference document][OSC-8], and in
    /// particular the [`file://` URIs and the hostname][OSC-8-file-URIs] when
    /// generating a `file://` URL.
    ///
    /// This function accepts two different kinds of arguments:
    ///
    /// - Some kind of string (`&str`, `String` or `Cow<str>`), used as is as a
    ///   URL.
    /// - An `impl Fn(SourceLocation) -> String` that returns a URL from the path, line
    ///   and column determined by `annotate_snippets`.
    ///
    /// The following two snippets render the same:
    ///
    /// ```
    /// # use annotate_snippets::{AnnotationKind, Group, Level, Renderer, Snippet, SourceLocation};
    /// #
    /// # const HOSTNAME: &str = "sample_hostname";
    /// const SOURCE: &str = "hello; world!";
    ///
    /// let string_snippet = Snippet::source(SOURCE)
    ///     .path("file.txt")
    ///     .url(format!("file://{HOSTNAME}/path/to/file.txt:1"))
    ///     .annotation(AnnotationKind::Primary.span(5..5).label("expected `,`"));
    ///
    /// let formatter_snippet = Snippet::source(SOURCE)
    ///     .path("file.txt")
    ///     .url(|loc: SourceLocation<'_>| format!("file://{HOSTNAME}/path/to/file.txt:{}", loc.line.unwrap()))
    ///     .annotation(AnnotationKind::Primary.span(5..5).label("expected `,`"));
    /// #
    /// # let string_report = [
    /// #     Group::with_level(Level::ERROR)
    /// #         .element(string_snippet)
    /// # ];
    /// # let formatter_report = [
    /// #     Group::with_level(Level::ERROR)
    /// #         .element(formatter_snippet)
    /// # ];
    /// # let renderer = Renderer::plain();
    /// # let string_render = renderer.render(&string_report);
    /// # let formatter_render = renderer.render(&formatter_report);
    /// # assert_eq!(string_render, formatter_render);
    /// ```
    ///
    /// One can design reusable formatters using the following pattern:
    ///
    /// ```
    /// # use annotate_snippets::{AnnotationKind, Group, Level, Renderer, Snippet, SourceLocation};
    /// #
    /// # const HOSTNAME: &str = "sample_hostname";
    /// # const SOURCE: &str = "";
    /// #
    /// let url_provider = |scheme| {
    ///     move |loc: SourceLocation<'_>| format!("{scheme}://{HOSTNAME}/{0}:{1}", loc.path.unwrap(), loc.line.unwrap())
    /// };
    ///
    /// let snippet = Snippet::source(SOURCE)
    ///     .path("foo.txt")
    ///     .url(url_provider("path"));
    /// #
    /// # let snippet: Snippet<()> = snippet;
    /// ```
    ///
    /// [OSC-8]: https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda
    /// [OSC-8-file-URIs]: https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda#file-uris-and-the-hostname
    pub fn url(mut self, url: impl Into<OptionUrlProvider>) -> Self {
        self.url = url.into().0.map(UrlProviderWrapper);
        self
    }

    /// A named section that [`Origin::line`] is relative to within a container format
    ///
    /// e.g. Jupyter cells can be `"cell 1"`
    pub fn section(mut self, section: impl Into<OptionCow<'a>>) -> Self {
        self.section = section.into().0;
        self
    }

    /// Control whether lines without [`Annotation`]s are shown
    ///
    /// The default is `fold(true)`, collapsing uninteresting lines.
    ///
    /// See [`AnnotationKind::Visible`] to force specific spans to be shown.
    pub fn fold(mut self, fold: bool) -> Self {
        self.fold = fold;
        self
    }

    pub(crate) fn to_origin(&self) -> Option<Origin<'_>> {
        if self.path.is_none() && self.section.is_none() {
            return None;
        }
        Some(Origin {
            path: self.path.clone(),
            section: self.section.clone(),
            line: None,
            char_column: None,
            url: None,
        })
    }
}

impl<'a> Snippet<'a, Annotation<'a>> {
    /// Highlight and describe a span of text within the [`source`][Self::source]
    pub fn annotation(mut self, annotation: Annotation<'a>) -> Self {
        self.markers.push(annotation);
        self
    }

    /// Highlight and describe spans of text within the [`source`][Self::source]
    pub fn annotations(mut self, annotation: impl IntoIterator<Item = Annotation<'a>>) -> Self {
        self.markers.extend(annotation);
        self
    }

    pub(crate) fn primary_span(&self) -> Option<Range<usize>> {
        self.markers
            .iter()
            .find_map(|marker| marker.kind.is_primary().then(|| marker.span.clone()))
    }
}

impl<'a> Snippet<'a, Patch<'a>> {
    /// Suggest to the user an edit to the [`source`][Self::source]
    pub fn patch(mut self, patch: Patch<'a>) -> Self {
        self.markers.push(patch);
        self
    }

    /// Suggest to the user edits to the [`source`][Self::source]
    pub fn patches(mut self, patches: impl IntoIterator<Item = Patch<'a>>) -> Self {
        self.markers.extend(patches);
        self
    }
}

/// Highlight and describe a span of text within a [`Snippet`]
///
/// See [`AnnotationKind`] to create an annotation.
///
/// # Example
///
/// ```rust
/// # #[allow(clippy::needless_doctest_main)]
#[doc = include_str!("../examples/expected_type.rs")]
/// ```
///
#[doc = include_str!("../examples/expected_type.svg")]
#[derive(Clone, Debug)]
pub struct Annotation<'a> {
    pub(crate) span: Range<usize>,
    pub(crate) label: Option<Cow<'a, str>>,
    pub(crate) kind: AnnotationKind,
    pub(crate) highlight_source: bool,
}

impl<'a> Annotation<'a> {
    /// Describe the reason the span is highlighted
    ///
    /// This will be styled according to the [`AnnotationKind`]
    ///
    /// <div class="warning">
    ///
    /// Text passed to this function is considered "untrusted input", as such
    /// all text is passed through a normalization function. Pre-styled text is
    /// not allowed to be passed to this function.
    ///
    /// </div>
    pub fn label(mut self, label: impl Into<OptionCow<'a>>) -> Self {
        self.label = label.into().0;
        self
    }

    /// Style the source according to the [`AnnotationKind`]
    ///
    /// This gives extra emphasis to this annotation
    pub fn highlight_source(mut self, highlight_source: bool) -> Self {
        self.highlight_source = highlight_source;
        self
    }
}

/// The type of [`Annotation`] being applied to a [`Snippet`]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum AnnotationKind {
    /// For showing the source that the [Group's Title][Group::with_title] references
    ///
    /// For [`Title`]-less groups, see [`Group::with_level`]
    Primary,
    /// Additional context to better understand the [`Primary`][Self::Primary]
    /// [`Annotation`]
    ///
    /// See also [`Renderer::context`].
    ///
    /// [`Renderer::context`]: crate::renderer::Renderer
    Context,
    /// Prevents the annotated text from getting [folded][Snippet::fold]
    ///
    /// By default, [`Snippet`]s will [fold][`Snippet::fold`] (remove) lines
    /// that do not contain any annotations. [`Visible`][Self::Visible] makes
    /// it possible to selectively prevent this behavior for specific text,
    /// allowing context to be preserved without adding any annotation
    /// characters.
    ///
    /// # Example
    ///
    /// ```rust
    /// # #[allow(clippy::needless_doctest_main)]
    #[doc = include_str!("../examples/struct_name_as_context.rs")]
    /// ```
    ///
    #[doc = include_str!("../examples/struct_name_as_context.svg")]
    ///
    Visible,
}

impl AnnotationKind {
    /// Annotate a byte span within [`Snippet`]
    pub fn span<'a>(self, span: Range<usize>) -> Annotation<'a> {
        Annotation {
            span,
            label: None,
            kind: self,
            highlight_source: false,
        }
    }

    pub(crate) fn is_primary(&self) -> bool {
        matches!(self, Self::Primary)
    }
}

/// Suggested edit to the [`Snippet`]
///
/// See [`Snippet::patch`]
///
/// # Example
///
/// ```rust
/// # #[allow(clippy::needless_doctest_main)]
#[doc = include_str!("../examples/multi_suggestion.rs")]
/// ```
///
#[doc = include_str!("../examples/multi_suggestion.svg")]
#[derive(Clone, Debug)]
pub struct Patch<'a> {
    pub(crate) span: Range<usize>,
    pub(crate) replacement: Cow<'a, str>,
}

impl<'a> Patch<'a> {
    /// Splice `replacement` into the [`Snippet`] at the specified byte span
    ///
    /// <div class="warning">
    ///
    /// Text passed to this function is considered "untrusted input", as such
    /// all text is passed through a normalization function. Pre-styled text is
    /// not allowed to be passed to this function.
    ///
    /// </div>
    pub fn new(span: Range<usize>, replacement: impl Into<Cow<'a, str>>) -> Self {
        Self {
            span,
            replacement: replacement.into(),
        }
    }
}

/// A source location [`Element`] in a [`Group`]
///
/// If you have source available, see instead [`Snippet`]
///
/// # Example
///
/// ```rust
/// # use annotate_snippets::{Group, Snippet, AnnotationKind, Level, Origin};
/// let report = &[
///     Level::ERROR.primary_title("mismatched types").id("E0308")
///         .element(
///             Origin::path("$DIR/mismatched-types.rs")
///         )
/// ];
/// ```
#[derive(Clone, Debug)]
pub struct Origin<'a> {
    pub(crate) path: Option<Cow<'a, str>>,
    pub(crate) section: Option<Cow<'a, str>>,
    pub(crate) line: Option<usize>,
    pub(crate) char_column: Option<usize>,
    pub(crate) url: Option<Cow<'a, str>>,
}

impl<'a> Origin<'a> {
    /// <div class="warning">
    ///
    /// Text passed to this function is considered "untrusted input", as such
    /// all text is passed through a normalization function. Pre-styled text is
    /// not allowed to be passed to this function.
    ///
    /// </div>
    pub fn path(path: impl Into<Cow<'a, str>>) -> Self {
        Self {
            path: Some(path.into()),
            section: None,
            line: None,
            char_column: None,
            url: None,
        }
    }

    /// A named section that [`Origin::line`] is relative to within a container format
    ///
    /// e.g. Jupyter cells can be `"cell 1"`
    pub fn section(mut self, section: impl Into<OptionCow<'a>>) -> Self {
        self.section = section.into().0;
        self
    }

    /// Set the default line number to display
    pub fn line(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }

    /// Set the default column to display
    ///
    /// <div class="warning">
    ///
    /// `char_column` is only be respected if [`Origin::line`] is also set.
    ///
    /// </div>
    pub fn char_column(mut self, char_column: usize) -> Self {
        self.char_column = Some(char_column);
        self
    }

    /// The URL to the origin.
    ///
    /// Make sure to follow [the OSC 8 reference document][OSC-8], and in
    /// particular the [`file://` URIs and the hostname][OSC-8-file-URIs] when
    /// generating a `file://` URL.
    ///
    /// [OSC-8]: https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda
    /// [OSC-8-file-URIs]: https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda#file-uris-and-the-hostname
    pub fn path_url(mut self, url: impl Into<Cow<'a, str>>) -> Self {
        self.url = Some(url.into());
        self
    }
}

impl<'a> From<Cow<'a, str>> for Origin<'a> {
    fn from(origin: Cow<'a, str>) -> Self {
        Self::path(origin)
    }
}

#[derive(Debug)]
pub struct OptionCow<'a>(pub(crate) Option<Cow<'a, str>>);

impl<'a, T: Into<Cow<'a, str>>> From<Option<T>> for OptionCow<'a> {
    fn from(value: Option<T>) -> Self {
        Self(value.map(Into::into))
    }
}

impl<'a> From<&'a Cow<'a, str>> for OptionCow<'a> {
    fn from(value: &'a Cow<'a, str>) -> Self {
        Self(Some(Cow::Borrowed(value)))
    }
}

impl<'a> From<Cow<'a, str>> for OptionCow<'a> {
    fn from(value: Cow<'a, str>) -> Self {
        Self(Some(value))
    }
}

impl<'a> From<&'a str> for OptionCow<'a> {
    fn from(value: &'a str) -> Self {
        Self(Some(Cow::Borrowed(value)))
    }
}
impl<'a> From<String> for OptionCow<'a> {
    fn from(value: String) -> Self {
        Self(Some(Cow::Owned(value)))
    }
}

impl<'a> From<&'a String> for OptionCow<'a> {
    fn from(value: &'a String) -> Self {
        Self(Some(Cow::Borrowed(value.as_str())))
    }
}

/// A location in the source used for URL creation.
///
/// Because different editors index column numbers in various ways (e.g. UTF-8 code unit, UTF-16 code unit, graphmeme cluster),
/// only a `&str` is provided to the caller with the characters in the line before the location, this to allow the caller to calculate the index themselves.
///
/// For example, if we have the following string, in a file with the path `example.txt`:
/// ```
/// # use annotate_snippets::{SourceLocation, Group, Level, Renderer, Snippet, AnnotationKind};
/// const SOURCE: &str = "the quick brown 🦊 jumps over the lazy 🐶";
/// //                                       ^^^^^^^^^^^^^^^^^^^
///
/// let loc = SourceLocation {
///     path: Some(&"example.txt"),
///     section: None,
///     line: Some(1),
///     before_in_line: Some(&"the quick brown 🦊 ")
/// };
///
/// # let report = [Group::with_level(Level::ERROR).element(
/// #     Snippet::source(SOURCE)
/// #         .path("example.txt")
/// #         .url(move |actual_loc: SourceLocation<'_>| {assert_eq!(actual_loc, loc); "".into()})
/// #         .annotation(AnnotationKind::Primary.span(21..40).label("expected `,`")),
/// # )];
/// #
/// # Renderer::plain().render(&report);
/// ```
///
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SourceLocation<'a> {
    pub path: Option<&'a str>,
    pub section: Option<&'a str>,
    pub line: Option<usize>,
    pub before_in_line: Option<&'a str>,
}

// Wrapper over `Box<dyn UrlProvider>` that implements both `Clone` and `Debug`.
pub(crate) struct UrlProviderWrapper(pub(crate) Box<dyn UrlProvider>);

impl Debug for UrlProviderWrapper {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        debug_path_url_formatter(&self.0).fmt(f)
    }
}

impl Clone for UrlProviderWrapper {
    fn clone(&self) -> Self {
        Self(self.0.dyn_clone())
    }
}

pub struct OptionUrlProvider(pub(crate) Option<Box<dyn UrlProvider>>);

impl Debug for OptionUrlProvider {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.as_ref().map(debug_path_url_formatter).fmt(f)
    }
}
impl Clone for OptionUrlProvider {
    fn clone(&self) -> Self {
        Self(self.0.as_ref().map(|f| f.dyn_clone()))
    }
}

// Workaround edge cases in `clippy::needless_lifetime::needless_lifetimes`.
// https://github.com/rust-lang/rust-clippy/issues/10495
// https://github.com/rust-lang/rust-clippy/issues/12908
#[allow(
    clippy::needless_lifetimes,
    reason = "Workaround edge cases in `clippy::needless_lifetime::needless_lifetimes`"
)]
// FIXME: when MSRV is bumped to >= 1.93.0, replace this with `std::fmt::from_fn`.
fn debug_path_url_formatter<'a>(formatter: &'a impl Borrow<dyn UrlProvider + 'a>) -> impl Debug {
    struct D<'a>(&'a dyn UrlProvider);

    impl<'a> Debug for D<'a> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            match self.0.debug_literal() {
                Some(str) => Debug::fmt(str, f),
                None => Display::fmt("dyn UrlProvider", f),
            }
        }
    }

    D(formatter.borrow())
}

impl OptionUrlProvider {
    fn some(value: impl UrlProvider + 'static) -> Self {
        Self(Some(Box::new(value)))
    }

    fn none() -> Self {
        Self(None)
    }
}

pub trait UrlProvider: Send + Sync + UnwindSafe + RefUnwindSafe {
    fn format_url<'a>(&self, location: SourceLocation<'a>) -> String;

    #[doc(hidden)]
    fn dyn_clone<'a>(&self) -> Box<dyn UrlProvider + 'a>
    where
        Self: 'a;

    // Allows to provide a consistent `Debug` implementation for `String`,
    // `&str` and `Cow<str>`. Not exposed to the user.
    #[doc(hidden)]
    fn debug_literal(&self) -> Option<&str> {
        None
    }
}

impl UrlProvider for UrlProviderWrapper {
    fn format_url<'a>(&self, location: SourceLocation<'a>) -> String {
        self.0.format_url(location)
    }

    #[doc(hidden)]
    fn debug_literal(&self) -> Option<&str> {
        self.0.debug_literal()
    }

    #[doc(hidden)]
    fn dyn_clone<'b>(&self) -> Box<dyn UrlProvider + 'b>
    where
        Self: 'b,
    {
        Box::new(self.clone())
    }
}

impl<'a> From<&'a str> for OptionUrlProvider {
    fn from(value: &'a str) -> Self {
        Self::some(value.to_owned())
    }
}

impl From<String> for OptionUrlProvider {
    fn from(value: String) -> Self {
        Self::some(value)
    }
}

impl<'a> From<Cow<'a, str>> for OptionUrlProvider {
    fn from(value: Cow<'a, str>) -> Self {
        Self::some(value.to_string())
    }
}

impl<T> From<T> for OptionUrlProvider
where
    T: Clone
        + for<'a> Fn(SourceLocation<'a>) -> String
        + 'static
        + RefUnwindSafe
        + UnwindSafe
        + Sync
        + Send,
{
    fn from(value: T) -> Self {
        Self::some(value)
    }
}

impl<T> From<Option<T>> for OptionUrlProvider
where
    T: Clone
        + for<'a> Fn(SourceLocation<'a>) -> String
        + 'static
        + RefUnwindSafe
        + UnwindSafe
        + Sync
        + Send,
{
    fn from(value: Option<T>) -> Self {
        match value {
            Some(value) => Self::some(value),
            None => Self::none(),
        }
    }
}

impl UrlProvider for &str {
    fn format_url<'a>(&self, _location: SourceLocation<'a>) -> String {
        self.to_string()
    }

    #[doc(hidden)]
    fn debug_literal(&self) -> Option<&str> {
        Some(self)
    }

    #[doc(hidden)]
    fn dyn_clone<'a>(&self) -> Box<dyn UrlProvider + 'a>
    where
        Self: 'a,
    {
        Box::new(*self)
    }
}

impl UrlProvider for String {
    fn format_url<'a>(&self, _location: SourceLocation<'a>) -> String {
        self.clone()
    }

    #[doc(hidden)]
    fn debug_literal(&self) -> Option<&str> {
        Some(self)
    }

    fn dyn_clone<'a>(&self) -> Box<dyn UrlProvider + 'a>
    where
        Self: 'a,
    {
        Box::new(self.clone())
    }
}

impl<'a> UrlProvider for Cow<'a, str> {
    fn format_url<'b>(&self, _location: SourceLocation<'b>) -> String {
        self.to_string()
    }

    #[doc(hidden)]
    fn debug_literal(&self) -> Option<&str> {
        Some(self)
    }

    fn dyn_clone<'b>(&self) -> Box<dyn UrlProvider + 'b>
    where
        Self: 'b,
    {
        Box::new(self.clone())
    }
}

impl<T> UrlProvider for T
where
    T: Clone
        + for<'a> Fn(SourceLocation<'a>) -> String
        + 'static
        + RefUnwindSafe
        + UnwindSafe
        + Sync
        + Send,
{
    fn format_url(&self, location: SourceLocation<'_>) -> String {
        self(location)
    }

    fn dyn_clone<'b>(&self) -> Box<dyn UrlProvider + 'b>
    where
        Self: 'b,
    {
        Box::new(self.clone())
    }
}
