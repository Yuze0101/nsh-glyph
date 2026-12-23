//! Document editors, diffs and rich text on `nsh/base`.

pub mod code_block;
pub mod code_text;
mod diff_patch;
pub mod diff_view;
pub mod editor;
pub mod rich_editor;
pub mod text_view;

pub use code_block::{
    CodeBlockActions, CodeBlockActionsElement, CodeBlockContent, CodeBlockContentElement,
    CodeBlockContentProps, CodeBlockCopyButton, CodeBlockCopyButtonElement,
    CodeBlockCopyButtonEvent, CodeBlockCopyButtonProps, CodeBlockFooter, CodeBlockFooterElement,
    CodeBlockHeader, CodeBlockHeaderElement, CodeBlockLine, CodeBlockLineElement,
    CodeBlockLineProps, CodeBlockLineVariant, CodeBlockPartProps, CodeBlockProps, CodeBlockSize,
    CodeBlockTitle, CodeBlockTitleElement, CodeBlockTitleProps, CodeBlockVariant, CodeBlockView,
    CodeBlockViewElement,
};
pub use code_text::{CodeText, CodeTextElement, CodeTextProps};
pub use diff_view::*;
pub use editor::*;
pub use rich_editor::*;
pub use text_view::*;

/// An unlabelled code block surface.
pub fn code_block() -> CodeBlockViewElement {
    code_block::code_block_view()
}

/// The header row of a [`CodeBlockView`].
pub fn code_block_header() -> CodeBlockHeaderElement {
    code_block::code_block_header()
}

/// A title in a [`CodeBlockHeader`].
pub fn code_block_title() -> CodeBlockTitleElement {
    code_block::code_block_title()
}

/// The actions in a [`CodeBlockHeader`].
pub fn code_block_actions() -> CodeBlockActionsElement {
    code_block::code_block_actions()
}

/// The copy action of a [`CodeBlockView`].
pub fn code_block_copy_button() -> CodeBlockCopyButtonElement {
    code_block::code_block_copy_button()
}

/// The code area of a [`CodeBlockView`].
pub fn code_block_content() -> CodeBlockContentElement {
    code_block::code_block_content()
}

/// One app-drawn line of a [`CodeBlockView`].
pub fn code_block_line() -> CodeBlockLineElement {
    code_block::code_block_line()
}

/// The footer row of a [`CodeBlockView`].
pub fn code_block_footer() -> CodeBlockFooterElement {
    code_block::code_block_footer()
}

/// Selectable code or output text that preserves leading whitespace.
pub fn code_text() -> CodeTextElement {
    code_text::code_text()
}

#[cfg(test)]
use nsh_core::element::Registry;

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    code_block::register(registry);
    code_text::register(registry);
    diff_view::register(registry);
    editor::register(registry);
    rich_editor::register(registry);
    text_view::register(registry);
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::element::{ComponentSpec, PropKind, Registry};

    type Surface = (Vec<(String, bool, PropKind)>, Vec<(String, String, String)>);

    fn surface(registry: &Registry, export: &str) -> Surface {
        let spec: ComponentSpec = registry
            .specs()
            .into_iter()
            .find(|spec| spec.export == export)
            .unwrap_or_else(|| panic!("missing {export}"))
            .as_ref()
            .clone();
        let props = spec
            .props
            .into_iter()
            .map(|prop| (prop.name.to_owned(), prop.optional, prop.kind))
            .collect();
        let events = spec
            .events
            .into_iter()
            .map(|event| (event.name.to_owned(), event.arg.to_owned(), event.data))
            .collect();
        (props, events)
    }

    #[test]
    fn the_native_set_exports_the_document_family() {
        let mut registry = Registry::ui_set("nsh-glyph");
        register(&mut registry);
        let mut names: Vec<_> = registry
            .specs()
            .into_iter()
            .map(|spec| spec.export.clone())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "CodeBlockActions",
                "CodeBlockContent",
                "CodeBlockCopyButton",
                "CodeBlockFooter",
                "CodeBlockHeader",
                "CodeBlockLine",
                "CodeBlockTitle",
                "CodeBlockView",
                "CodeText",
                "DiffView",
                "Editor",
                "RichEditor",
                "TextView",
            ]
        );
    }

    #[test]
    fn wrappers_keep_the_upstream_prop_and_event_surface() {
        let mut ours = Registry::ui_set("nsh-glyph");
        register(&mut ours);

        let mut upstream = Registry::ui_set("nsh/base");
        upstream
            .register::<nsh_base::DiffView>()
            .register::<nsh_base::Editor>()
            .register::<nsh_base::rich_editor::view::RichEditor>()
            .register::<nsh_base::TextView>();

        let expected = [
            ("Editor", 39, 18),
            ("RichEditor", 24, 11),
            ("TextView", 24, 6),
        ];
        for (export, props, events) in expected {
            let spec = ours
                .specs()
                .into_iter()
                .find(|spec| spec.export == export)
                .expect("the wrapper");
            assert_eq!((spec.props.len(), spec.events.len()), (props, events));
            if export != "TextView" {
                assert_eq!(
                    surface(&ours, export),
                    surface(&upstream, export),
                    "{export} differs from nsh/base"
                );
            }
        }

        let (ours_props, ours_events) = surface(&ours, "TextView");
        let (upstream_props, upstream_events) = surface(&upstream, "TextView");
        assert_eq!(
            ours_props[..upstream_props.len()],
            upstream_props[..],
            "TextView's upstream props changed"
        );
        assert_eq!(
            ours_props[upstream_props.len()..]
                .iter()
                .map(|prop| prop.0.as_str())
                .collect::<Vec<_>>(),
            vec!["tableLayout"],
            "TextView adds only tableLayout"
        );
        assert_eq!(ours_events, upstream_events);

        let (ours_props, ours_events) = surface(&ours, "DiffView");
        let (upstream_props, upstream_events) = surface(&upstream, "DiffView");
        assert_eq!(
            ours_props[..upstream_props.len()],
            upstream_props[..],
            "DiffView's upstream props changed"
        );
        let added_props: Vec<&str> = ours_props[upstream_props.len()..]
            .iter()
            .map(|prop| prop.0.as_str())
            .collect();
        assert_eq!(
            added_props,
            vec![
                "maxHeight",
                "toolbarTabs",
                "activeTab",
                "defaultTab",
                "reviewedFiles",
                "defaultReviewedFiles",
                "showReviewed",
                "showHunkActions",
                "acceptLabel",
                "rejectLabel",
                "summaryStrip"
            ],
            "DiffView adds its bounded viewport, toolbar and review props"
        );
        assert_eq!(
            ours_events[..upstream_events.len()],
            upstream_events[..],
            "DiffView's upstream events changed"
        );
        let added_events: Vec<&str> = ours_events[upstream_events.len()..]
            .iter()
            .map(|event| event.0.as_str())
            .collect();
        assert_eq!(
            added_events,
            vec![
                "parseError",
                "scopeChange",
                "reviewChange",
                "hunkAccept",
                "hunkReject"
            ],
            "DiffView adds parse, scope and review events"
        );
    }

    #[test]
    fn the_crate_root_reexports_the_document_types() {
        let _: Option<crate::DiffViewProps> = None;
        let _: Option<crate::DiffViewEvent> = None;
        let _: Option<crate::EditorProps> = None;
        let _: Option<crate::EditorEvent> = None;
        let _: Option<crate::RichEditorProps> = None;
        let _: Option<crate::RichEditorEvent> = None;
        let _: Option<crate::TextViewProps> = None;
        let _: Option<crate::TextViewEvent> = None;
        let _: Option<crate::DiffViewClasses> = None;
        let _: Option<crate::EditorClasses> = None;
        let _: Option<crate::RichEditorClasses> = None;
        let _: Option<crate::TextViewClasses> = None;
    }
}
