//! A square terminal text view on `nsh/base`.

use std::borrow::Cow;

#[cfg(test)]
use nsh_core::element::Registry;
use nsh_core::element::{Component, Element, IntoElement, Prop, Scope, SharedString};

pub use nsh_base::text_view::{
    Alert as TextViewAlert, Block, CodeBlock, CodeHighlighter, ColumnAlign, CustomNode, Document,
    Footnote, Image, ImageLength, Inline, ListItem, MarkdownExtension, MarkdownOptions,
    MarkdownPlugin, MarkdownPlugins, MarkdownStream, PartStyle, Table as TextViewTable,
    TableCell as TextViewTableCell, TextSelectionFormat, TextSelectionOptions, TextView,
    TextViewApi, TextViewClasses, TextViewCodeAction, TextViewCodeActionEvent,
    TextViewContextMenuSelectEvent, TextViewElement, TextViewEvent, TextViewImageContext,
    TextViewImageLink, TextViewLinkPressEvent, TextViewLinks, TextViewMath, TextViewMenuItem,
    TextViewPart, TextViewParts, TextViewProps, TextViewSelectionEvent, TextViewStyles,
    TextViewTaskPressEvent,
};

const ROOT: &str = "w-full min-w-0 rounded-none bg-transparent p-0 \
    font-mono text-sm text-foreground";

/// A Markdown or HTML text view on a flat, borderless surface by default.
pub fn text_view() -> TextViewElement {
    nsh_base::text_view().app_class(Some(SharedString::from(ROOT)))
}

pub(crate) mod native {
    use super::*;

    #[derive(Debug, Default, Clone, Copy)]
    pub(crate) struct TextView;

    impl Component for TextView {
        type Props = TextViewProps;
        type Event = TextViewEvent;

        const DOC: &'static str = "A square terminal Markdown and HTML text view with the parsing, \
             selection, links and accessibility behavior of nsh/base.";

        fn view(mut props: Self::Props, cx: Scope<Self::Event>) -> impl IntoElement {
            let markdown = props.markdown;
            props.markdown = Prop::bind(move || {
                markdown
                    .get()
                    .map(|text| match normalize_direct_environments(text.as_ref()) {
                        Cow::Borrowed(_) => text,
                        Cow::Owned(out) => SharedString::from(out),
                    })
            });
            <nsh_base::TextView as Component>::element(props)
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
