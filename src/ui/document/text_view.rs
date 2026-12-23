//! A square terminal text view on `nsh/base`.

#[cfg(test)]
use nsh_core::element::Registry;
use nsh_core::element::{Component, Element, IntoElement, Scope, SharedString};

use crate::ui::base_component::base_component;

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

    base_component!(
        TextView,
        nsh_base::TextView,
        TextViewProps,
        TextViewEvent,
        ROOT,
        "A square terminal Markdown and HTML text view with the parsing, \
         selection, links and accessibility behavior of nsh/base.",
    );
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
