//! A square terminal text view on `nsh/base`.

use std::borrow::Cow;

use crate::ui::foundation::style::sx;
use nsh_base::text_view::TextViewRange;
#[cfg(test)]
use nsh_core::element::Registry;
use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;

pub use native::TextView;
pub use nsh_base::text_view::{
    Alert as TextViewAlert, Block, CodeBlock, CodeHighlighter, ColumnAlign, CustomNode, Document,
    Footnote, Image, ImageLength, Inline, ListItem, MarkdownExtension, MarkdownOptions,
    MarkdownPlugin, MarkdownPlugins, MarkdownStream, PartStyle, Table as TextViewTable,
    TableCell as TextViewTableCell, TextSelectionFormat, TextSelectionOptions, TextViewApi,
    TextViewClasses, TextViewCodeAction, TextViewCodeActionEvent, TextViewContextMenuSelectEvent,
    TextViewElement, TextViewEvent, TextViewImageContext, TextViewImageLink,
    TextViewLinkPressEvent, TextViewLinks, TextViewMath, TextViewMenuItem, TextViewPart,
    TextViewParts, TextViewSelectionEvent, TextViewStyles, TextViewTaskPressEvent,
};

const ROOT: &str = sx![
    "w-full min-w-0",
    square,
    clear_bg,
    "p-0",
    mono,
    "text-sm",
    ink
];

const FIT_TABLE_GRID: &str = "min-w-0 grid-cols-none auto-cols-fr";
const FIT_TABLE_CELL: &str = "min-w-0";
const FIT_TABLE_HEADER_CELL: &str = sx![muted_bg];

/// How a [`TextView`] lays out a table wider than the view.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TextViewTableLayout {
    /// Keep nsh/base's column floors and scroll horizontally past them.
    #[default]
    Scroll,
    /// Share the view's width between each table's columns and wrap their
    /// cells; headers keep their background on the cells. On the desktop
    /// this also disables the row-chunk streaming cache for tables only
    /// (text, code, lists, math and caret streaming stay incremental).
    Fit,
}

fn default_context_menu() -> Vec<TextViewMenuItem> {
    vec![
        TextViewMenuItem::new(TextViewMenuItem::OPEN_LINK),
        TextViewMenuItem::new(TextViewMenuItem::COPY_LINK),
    ]
}

/// The props of [`TextView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TextViewProps {
    /// The document as Markdown. A reply streamed by an AI model can be
    /// passed as it grows (with `options={{ streaming: true }}`).
    pub markdown: Prop<Option<SharedString>>,
    /// The document as HTML, when `markdown` is not given.
    pub html: Prop<Option<SharedString>>,
    /// The document as blocks, when neither `markdown` nor `html` is given.
    pub document: Prop<Option<Document>>,
    /// The Markdown syntax read beyond CommonMark and GitHub's.
    #[prop(default)]
    pub options: Prop<MarkdownOptions>,
    /// Syntax of the app's that becomes custom nodes, shown by `renderCustom`.
    #[prop(default)]
    pub extensions: Prop<Vec<MarkdownExtension>>,
    /// Tailwind classes by part, after the part's own styles.
    #[prop(default)]
    pub classes: Prop<TextViewClasses>,
    /// Inline styles by part, over their classes.
    #[prop(default)]
    pub styles: Prop<TextViewStyles>,
    /// Its texts can be selected and copied.
    #[prop(default)]
    pub selectable: Prop<bool>,
    /// Ranges of its plain text to show as search matches.
    #[prop(default)]
    pub search_matches: Prop<Vec<TextViewRange>>,
    /// The search match the find is on.
    pub current_search_match: Prop<Option<u32>>,
    /// What a press on a link does: `"report"` reports it and opens nothing;
    /// `"open"` also opens an external link through the platform's safe
    /// opener; anchors in the document are only reported.
    #[prop(default)]
    pub links: Prop<TextViewLinks>,
    /// The items of the desktop right-click menu, in order.
    #[prop(default = default_context_menu())]
    pub context_menu: Prop<Vec<TextViewMenuItem>>,
    /// Whether code blocks show the scroll indicator of their horizontal
    /// scroll view (default true).
    #[prop(default = true)]
    pub code_block_scrollbar: Prop<bool>,
    /// Whether code blocks name their language where the view shows it.
    #[prop(default = true)]
    pub code_block_language_label: Prop<bool>,
    /// Whether tables show the scroll indicator of their horizontal scroll
    /// view (default true).
    #[prop(default = true)]
    pub table_scrollbar: Prop<bool>,
    /// Shown inline at the end of the last block (a streaming reply's caret).
    pub streaming_caret: Prop<Option<Slot>>,
    /// Shows a custom node.
    pub render_custom: Prop<Option<Renderer<CustomNode>>>,
    /// Shows a code block in place of the default.
    pub render_code_block: Prop<Option<Renderer<CodeBlock>>>,
    /// The icon of a code block action.
    pub render_code_block_action: Prop<Option<Renderer<TextViewCodeAction>>>,
    /// The buttons over each code block's top right corner; `{ id: "copy" }`
    /// is built in.
    #[prop(default)]
    pub code_block_actions: Prop<Vec<TextViewCodeAction>>,
    /// Content of the app's above each table (a copy or export button).
    pub render_table_actions: Prop<Option<Renderer<TextViewTable>>>,
    /// Shows a formula (`$…$` in text, `$$…$$` blocks).
    pub render_math: Prop<Option<Renderer<TextViewMath>>>,
    /// Shows an image in place of the default.
    pub render_image: Prop<Option<Renderer<InContext<Image, TextViewImageContext>>>>,
    /// How tables wider than the view lay out: `"scroll"` (the default
    /// nsh/base floors) or `"fit"` (responsive columns that wrap cells,
    /// keeping headers readable in narrow chat columns).
    #[prop(default)]
    pub table_layout: Prop<TextViewTableLayout>,
}

fn append_class(slot: &mut Option<SharedString>, extra: &str) {
    let combined = match slot.as_deref() {
        Some(existing) if !existing.is_empty() => format!("{existing} {extra}"),
        _ => extra.to_owned(),
    };
    *slot = Some(SharedString::from(combined));
}

fn prepend_class(slot: &mut Option<SharedString>, extra: &str) {
    let combined = match slot.as_deref() {
        Some(existing) if !existing.is_empty() => format!("{extra} {existing}"),
        _ => extra.to_owned(),
    };
    *slot = Some(SharedString::from(combined));
}

/// A Markdown or HTML text view on a flat, borderless surface by default.
pub fn text_view() -> TextViewElement {
    nsh_base::text_view().app_class(Some(SharedString::from(ROOT)))
}

pub(crate) mod native {
    use super::*;

    #[derive(Debug, Default, Clone, Copy)]
    pub struct TextView;

    impl Component for TextView {
        type Props = TextViewProps;
        type Event = TextViewEvent;

        const DOC: &'static str = "A square terminal Markdown and HTML text view with the parsing, \
             selection, links and accessibility behavior of nsh/base.";

        fn view(props: Self::Props, cx: Scope<Self::Event>) -> impl IntoElement {
            let markdown = props.markdown;
            let classes = props.classes;
            let table_actions = props.render_table_actions;
            let table_layout = props.table_layout;
            let mut base_props = nsh_base::TextViewProps {
                markdown: props.markdown,
                html: props.html,
                document: props.document,
                options: props.options,
                extensions: props.extensions,
                classes: props.classes,
                styles: props.styles,
                selectable: props.selectable,
                search_matches: props.search_matches,
                current_search_match: props.current_search_match,
                links: props.links,
                context_menu: props.context_menu,
                code_block_scrollbar: props.code_block_scrollbar,
                code_block_language_label: props.code_block_language_label,
                table_scrollbar: props.table_scrollbar,
                streaming_caret: props.streaming_caret,
                render_custom: props.render_custom,
                render_code_block: props.render_code_block,
                render_code_block_action: props.render_code_block_action,
                code_block_actions: props.code_block_actions,
                render_table_actions: props.render_table_actions,
                render_math: props.render_math,
                render_image: props.render_image,
            };
            base_props.markdown = Prop::bind(move || {
                markdown
                    .get()
                    .map(|text| match normalize_direct_environments(text.as_ref()) {
                        Cow::Borrowed(_) => text,
                        Cow::Owned(out) => SharedString::from(out),
                    })
            });
            if Dialect::current().has_pixel() {
                base_props.classes = Prop::bind(move || {
                    let mut classes = classes.get();
                    if table_layout.get() == TextViewTableLayout::Fit {
                        append_class(&mut classes.table_grid, FIT_TABLE_GRID);
                        append_class(&mut classes.table_cell, FIT_TABLE_CELL);
                        prepend_class(&mut classes.table_header_cell, FIT_TABLE_HEADER_CELL);
                    }
                    classes
                });
                let noop_actions = Renderer::new(|_: &TextViewTable| view());
                base_props.render_table_actions = Prop::bind(move || {
                    let action = table_actions.get();
                    if table_layout.get() == TextViewTableLayout::Fit {
                        action.or_else(|| Some(noop_actions.clone()))
                    } else {
                        action
                    }
                });
            }
            <nsh_base::TextView as Component>::element(base_props)
                .on_event(move |event: &TextViewEvent| cx.emit(event.clone()))
                .app_class(Some(SharedString::from(ROOT)))
        }
    }
}

/// Wraps bare LaTeX environments (`\begin{align}…\end{align}`) as `$$`
/// display math, leaving code fences and existing `$$` blocks alone.
/// Incomplete environments stay as written so streaming text never loses
/// them.
fn normalize_direct_environments(source: &str) -> Cow<'_, str> {
    if !source.contains("\\begin{") {
        return Cow::Borrowed(source);
    }
    let lines: Vec<&str> = source.split_inclusive('\n').collect();
    let mut out = String::with_capacity(source.len() + 32);
    let mut changed = false;
    let mut code_fence: Option<(char, usize)> = None;
    let mut math_fence = false;
    let mut i = 0;
    while i < lines.len() {
        let segment = lines[i];
        let line = segment.strip_suffix('\n').unwrap_or(segment);
        let trimmed = line.trim_start();
        if let Some((ch, len)) = code_fence {
            out.push_str(segment);
            if trimmed.chars().take_while(|&c| c == ch).count() >= len
                && trimmed.trim_start_matches(ch).trim().is_empty()
            {
                code_fence = None;
            }
            i += 1;
            continue;
        }
        if math_fence {
            out.push_str(segment);
            if trimmed.starts_with("$$") && !trimmed[2..].contains('$') {
                math_fence = false;
            }
            i += 1;
            continue;
        }
        if let Some((ch, len)) = fence_opening(trimmed) {
            code_fence = Some((ch, len));
            out.push_str(segment);
            i += 1;
            continue;
        }
        if trimmed.starts_with("$$") && !trimmed[2..].contains('$') {
            math_fence = true;
            out.push_str(segment);
            i += 1;
            continue;
        }
        if let Some((environment, indent)) = direct_environment(line, trimmed)
            && let Some(end) = (i..lines.len()).find(|&j| {
                lines[j]
                    .strip_suffix('\n')
                    .unwrap_or(lines[j])
                    .contains(&format!("\\end{{{environment}}}"))
            })
        {
            changed = true;
            out.push_str(indent);
            out.push_str("$$\n");
            for &inner in &lines[i..=end] {
                out.push_str(inner);
            }
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(indent);
            out.push_str("$$\n");
            i = end + 1;
            continue;
        }
        out.push_str(segment);
        i += 1;
    }
    if changed {
        if source.ends_with('\n') && !out.ends_with('\n') {
            out.push('\n');
        }
        Cow::Owned(out)
    } else {
        Cow::Borrowed(source)
    }
}

fn fence_opening(trimmed: &str) -> Option<(char, usize)> {
    for ch in ['`', '~'] {
        let run = trimmed.chars().take_while(|&c| c == ch).count();
        if run >= 3 {
            return Some((ch, run));
        }
    }
    None
}

fn direct_environment<'a>(line: &'a str, trimmed: &'a str) -> Option<(String, &'a str)> {
    let indent = &line[..line.len() - trimmed.len()];
    let rest = trimmed.strip_prefix("\\begin{")?;
    let close = rest.find('}')?;
    let environment = &rest[..close];
    if environment.is_empty()
        || !environment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '*')
    {
        return None;
    }
    Some((environment.to_owned(), indent))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<native::TextView>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(ROOT);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn fit_table_classes_are_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&format!(
            "{FIT_TABLE_GRID} {FIT_TABLE_CELL} {FIT_TABLE_HEADER_CELL}"
        ));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn default_root_is_flat_and_borderless() {
        assert!(!ROOT.contains("border"));
        assert!(!ROOT.contains("bg-card"));
        assert!(ROOT.contains("bg-transparent"));
        assert!(ROOT.contains("p-0"));
    }

    #[test]
    fn direct_environments_become_display_math_but_fences_stay_literal() {
        assert_eq!(
            normalize_direct_environments("\\begin{aligned}\na &= b\n\\end{aligned}\n"),
            "$$\n\\begin{aligned}\na &= b\n\\end{aligned}\n$$\n"
        );
        assert_eq!(
            normalize_direct_environments("```\n\\begin{aligned}\nx\n\\end{aligned}\n```\n"),
            "```\n\\begin{aligned}\nx\n\\end{aligned}\n```\n"
        );
        assert_eq!(
            normalize_direct_environments("$$\n\\begin{aligned}\nx\n\\end{aligned}\n$$\n"),
            "$$\n\\begin{aligned}\nx\n\\end{aligned}\n$$\n"
        );
        assert_eq!(
            normalize_direct_environments("\\begin{aligned}\nunfinished"),
            "\\begin{aligned}\nunfinished"
        );
    }

    #[test]
    fn markdown_parses_dollar_and_tex_delimiters_with_math_enabled() {
        assert!(!nsh_base::MATH_FONTS.is_empty());
        let doc = nsh_base::text_view::Parser::new()
            .markdown("Inline $x^2$ and \\(y^2\\).\n\n$$\nz^2\n$$\n\n\\[\nw^2\n\\]");
        let blocks = doc
            .blocks
            .iter()
            .filter(|block| matches!(block, Block::Math { .. }))
            .count();
        let inline = doc
            .blocks
            .iter()
            .filter_map(|block| match block {
                Block::Paragraph { content, .. } => Some(content),
                _ => None,
            })
            .flatten()
            .filter(|inline| matches!(inline, Inline::Math { .. }))
            .count();
        assert_eq!(blocks, 2);
        assert_eq!(inline, 2);

        let streaming = nsh_base::text_view::Parser::new()
            .options(MarkdownOptions {
                streaming: true,
                ..MarkdownOptions::default()
            })
            .markdown("Streaming \\(e^{i");
        let inline = streaming
            .blocks
            .iter()
            .filter_map(|block| match block {
                Block::Paragraph { content, .. } => Some(content),
                _ => None,
            })
            .flatten()
            .filter(|inline| matches!(inline, Inline::Math { .. }))
            .count();
        assert_eq!(inline, 1);
    }
}
