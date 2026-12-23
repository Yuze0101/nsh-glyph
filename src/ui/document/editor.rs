//! A square terminal code editor on `nsh/base`.

#[cfg(test)]
use nsh_core::element::Registry;
use nsh_core::element::{Component, Element, IntoElement, Scope, SharedString};

use crate::ui::base_component::base_component;

use crate::ui::foundation::style::sx;
pub use nsh_base::editor::{
    Editor, EditorApi, EditorBlock, EditorBlockPlacement, EditorBounds, EditorClasses,
    EditorCodeActionRequest, EditorCommand, EditorCompletionAcceptEvent, EditorCompletionItem,
    EditorCompletionKind, EditorCompletionRequest, EditorCompletionTrigger, EditorContextMenuEvent,
    EditorDecoration, EditorDefinitionRequest, EditorDefinitionTrigger, EditorDiagnostic,
    EditorDiagnosticCodeDescription, EditorDiagnosticRelatedInformation, EditorDiagnosticSeverity,
    EditorDiagnosticTag, EditorEdit, EditorElement, EditorEvent, EditorFoldRange, EditorGutterMark,
    EditorGutterPlacement, EditorHighlighter, EditorHoverEvent, EditorInlineCompletionRequest,
    EditorLanguage, EditorLocation, EditorOverviewRulerLane, EditorOverviewRulerMark, EditorPart,
    EditorPosition, EditorProps, EditorRange, EditorRect, EditorReplaceAll, EditorScrollBeyond,
    EditorSearch, EditorSearchResult, EditorSelection, EditorStyles, EditorText, EditorTextEdit,
    EditorTextPoint, EditorTextPressEvent, EditorToken, EditorTokens, register_highlighter,
    register_language,
};

const ROOT: &str = sx![
    "relative w-full min-h-48 overflow-hidden",
    square,
    "border",
    line,
    card_bg,
    mono,
    ink
];

/// A code editor with a square terminal-paper surface.
pub fn editor() -> EditorElement {
    nsh_base::editor().app_class(Some(SharedString::from(ROOT)))
}

pub(crate) mod native {
    use super::*;

    base_component!(
        Editor,
        nsh_base::Editor,
        EditorProps,
        EditorEvent,
        ROOT,
        "A square terminal code editor with the editing, highlighting, search, \
         diagnostics and accessibility behavior of nsh/base.",
    );
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<native::Editor>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(ROOT);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
