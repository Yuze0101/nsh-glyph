//! A square dockable workspace on `nsh/base`.

use crate::ui::foundation::style::sx;
use nsh_base::ResizeHandleContext;
#[cfg(test)]
use nsh_core::element::Registry;
use nsh_core::element::{Component, Element, IntoElement, Prop, Renderer, Scope, SharedString};

use crate::cn::cn;

pub use nsh_base::dock::{
    Dock, DockArea, DockAreaApi, DockAreaElement, DockAreaEvent, DockAreaLayout, DockAreaProps,
    DockAreaState, DockDropIndicator, DockInfo, DockLayout, DockNode, DockPanel, DockPanelOptions,
    DockPlacement, DockRegion, DockSizing, DockState, DockTab, DockTarget, DropPlaceholderBounds,
    EditResult, InsertTarget, NodeId, PaneNode, PaneRef, PaneTree, PanelBuilder, PanelId,
    PanelInfo, PanelKeys, PanelSource, PanelState, RootKind,
};

const ROOT: &str = sx![
    "relative flex h-full min-h-48 w-full overflow-hidden",
    square,
    "border",
    line,
    canvas_bg,
    mono,
    ink,
];
const GROUP: &str = sx!["flex flex-col overflow-hidden", card_bg];
const DOCK: &str = sx!["flex flex-col overflow-hidden", card_bg];
const TAB_BAR: &str = sx![
    "flex h-9 w-full items-center gap-1 border-b",
    line,
    canvas_bg,
    "px-1"
];
const TAB: &str = sx![
    "relative flex h-8 shrink-0 cursor-pointer items-center gap-2 border",
    clear_line,
    "px-2.5",
    mono,
    meta,
    "font-bold",
    muted_ink,
    hover_accent,
    focus_ring,
    "selected:border-b-2 selected:border-b-primary selected:bg-accent selected:text-accent-foreground",
];
const CONTENT: &str = sx!["relative min-h-0 w-full flex-1 overflow-hidden", card_bg];
const HANDLE: &str = sx![
    "flex items-center justify-center",
    line_bg,
    "group-hover:bg-primary group-active:bg-primary"
];
const DROP_INDICATOR: &str = sx!["border-2", signal_line, accent_bg];
const DRAWER: &str = sx!["border", line, card_bg];
const SHEET: &str = sx!["border-t", line, card_bg];
const BACKDROP: &str = "bg-background/70";

fn with_default(
    field: Prop<Option<SharedString>>,
    default: &'static str,
) -> Prop<Option<SharedString>> {
    Prop::bind(move || {
        let extra = field.get();
        Some(cn([default, extra.as_deref().unwrap_or("")]))
    })
}

/// A dockable workspace with a square terminal-paper frame.
pub fn dock_area() -> DockAreaElement {
    nsh_base::dock_area().app_class(Some(SharedString::from(ROOT)))
}

pub(crate) mod native {
    use super::*;

    #[derive(Debug, Default, Clone, Copy)]
    pub(crate) struct DockArea;

    impl Component for DockArea {
        type Props = DockAreaProps;
        type Event = DockAreaEvent;

        const DOC: &'static str = "A square terminal dockable workspace with the layout, \
            drag, resize, compact and accessibility behavior of nsh/base.";

        fn view(mut props: DockAreaProps, cx: Scope<Self::Event>) -> impl IntoElement {
            props.group_class = with_default(props.group_class, GROUP);
            props.dock_class = with_default(props.dock_class, DOCK);
            props.tab_bar_class = with_default(props.tab_bar_class, TAB_BAR);
            props.tab_class = with_default(props.tab_class, TAB);
            props.content_class = with_default(props.content_class, CONTENT);
            props.handle_class = with_default(props.handle_class, HANDLE);
            props.render_handle = Prop::bind(move || {
                let render_handle = props.render_handle.get();
                render_handle.or_else(|| {
                    Some(Renderer::new(|context: &ResizeHandleContext| {
                        crate::ui::layout_adv::resizable::matrix_grip(context.axis)
                    }))
                })
            });
            props.drop_indicator_class = with_default(props.drop_indicator_class, DROP_INDICATOR);
            props.drawer_class = with_default(props.drawer_class, DRAWER);
            props.sheet_class = with_default(props.sheet_class, SHEET);
            props.backdrop_class = with_default(props.backdrop_class, BACKDROP);
            <nsh_base::DockArea as Component>::element(props)
                .on_event(move |event: &DockAreaEvent| cx.emit(event.clone()))
                .app_class(Some(SharedString::from(ROOT)))
        }
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<native::DockArea>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            GROUP,
            DOCK,
            TAB_BAR,
            TAB,
            CONTENT,
            HANDLE,
            DROP_INDICATOR,
            DRAWER,
            SHEET,
            BACKDROP,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn selected_tab_keeps_a_rule_and_the_drop_indicator_is_solid() {
        assert!(TAB.contains("selected:border-b-2"));
        assert!(TAB.contains("selected:border-b-primary"));
        assert!(TAB.contains("selected:bg-accent"));
        assert!(DROP_INDICATOR.contains("bg-accent"));
        assert!(!DROP_INDICATOR.contains("bg-accent/60"));
    }
}
