//! A workspace layout bar: edit/split/full segmented mode plus bottom-panel
//! and terminal toggles with shortcut key caps.

use nsh_core::prelude::*;

use crate::ui::actions::{ToggleGroupType, toggle_group, toggle_group_item};
use crate::ui::forms_ext::toggle::{ToggleSize, ToggleVariant, toggle};
use crate::ui::kbd::kbd;

const ROOT: &str = "flex w-full min-w-0 flex-row flex-wrap items-center gap-2 border-y \
    border-border bg-background px-2 py-1.5 font-mono text-foreground";
const GROUP: &str = "shrink-0";
const TOGGLES: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const STATE: &str = "min-w-0 truncate font-mono text-[10px] text-muted-foreground";
const DISABLED_REASON: &str = "min-w-0 basis-full font-mono text-[11px] text-muted-foreground";
const KBD_ROW: &str = "inline-flex items-center";

/// The workspace layout mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum LayoutMode {
    /// Current mode.
    #[default]
    Edit,
    /// Edit plus the preview split.
    Split,
    /// Full-pane preview; the host may mark it unavailable on TUI.
    Full,
}

impl LayoutMode {
    fn id(self) -> &'static str {
        match self {
            LayoutMode::Edit => "edit",
            LayoutMode::Split => "split",
            LayoutMode::Full => "full",
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        match id {
            "edit" => Some(LayoutMode::Edit),
            "split" => Some(LayoutMode::Split),
            "full" => Some(LayoutMode::Full),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            LayoutMode::Edit => "Edit",
            LayoutMode::Split => "Split",
            LayoutMode::Full => "Full",
        }
    }
}

/// Props for [`LayoutSwitcher`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LayoutSwitcherProps {
    /// Controlled active layout.
    #[prop(default)]
    pub layout: Prop<LayoutMode>,
    /// Controlled bottom-panel visibility.
    #[prop(default)]
    pub bottom_panel: Prop<bool>,
    /// Controlled terminal-drawer visibility.
    #[prop(default)]
    pub terminal: Prop<bool>,
    /// Whether the Full layout can be selected; the host sets false on TUI.
    #[prop(default = true)]
    pub full_available: Prop<bool>,
    /// Why Full is unavailable.
    pub full_unavailable_reason: Prop<Option<SharedString>>,
    /// Disables the whole bar.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Why the whole bar is disabled.
    pub disabled_reason: Prop<Option<SharedString>>,
    /// Key label for the bottom-panel toggle; defaults to `Ctrl+J`.
    pub panel_shortcut: Prop<Option<SharedString>>,
    /// Key label for the terminal toggle; defaults to `` Ctrl+` ``.
    pub terminal_shortcut: Prop<Option<SharedString>>,
    /// Spoken bar label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`LayoutSwitcher`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LayoutSwitcherEvent {
    /// One of the three layout modes was selected.
    #[args(layout)]
    LayoutChange(LayoutMode),
    /// The bottom panel was toggled.
    #[args(open)]
    BottomPanelChange(bool),
    /// The terminal drawer was toggled.
    #[args(open)]
    TerminalChange(bool),
}

/// A layout switcher with Edit / Split / Full and panel shortcuts.
#[component]
pub fn LayoutSwitcher(
    props: LayoutSwitcherProps,
    cx: Scope<LayoutSwitcherEvent>,
) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Toolbar)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| SharedString::from("Workspace layout"))
        })
        .app_class(Some(SharedString::from("flex w-full min-w-0")))
        .child(dynamic(move || {
            let layout = props.layout.get();
            let bottom_panel = props.bottom_panel.get();
            let terminal = props.terminal.get();
            let disabled = props.disabled.get();
            let full_available = props.full_available.get();
            let full_reason = props
                .full_unavailable_reason
                .get()
                .unwrap_or_else(|| SharedString::from("Full layout is not available here"));
            let cx_group = cx;
            let mut group = toggle_group(vec![])
                .r#type(ToggleGroupType::Single)
                .variant(ToggleVariant::Segmented)
                .size(ToggleSize::Sm)
                .disabled(disabled)
                .value(Some(vec![SharedString::from(layout.id())]))
                .on_value_change(move |values: &Vec<SharedString>| {
                    if let Some(next) = values.first().and_then(|id| LayoutMode::from_id(id)) {
                        cx_group.emit(LayoutSwitcherEvent::LayoutChange(next));
                    }
                })
                .app_class(Some(SharedString::from(GROUP)));
            let mut edit = toggle_group_item("edit", "Edit")
                .icon(Some(SharedString::from("pencil")))
                .accessibility_label(Some(SharedString::from("Edit layout")));
            let mut split = toggle_group_item("split", "Split")
                .icon(Some(SharedString::from("layout")))
                .accessibility_label(Some(SharedString::from("Split layout")));
            let mut full = toggle_group_item("full", "Full")
                .icon(Some(SharedString::from("expand")))
                .accessibility_label(Some(SharedString::from("Full layout")));
            if disabled {
                edit = edit.disabled(true);
                split = split.disabled(true);
                full = full.disabled(true);
            } else if !full_available {
                full = full.disabled(true).description(Some(full_reason.clone()));
            }
            group = group.child(edit).child(split).child(full);

            let panel_shortcut = props
                .panel_shortcut
                .get()
                .unwrap_or_else(|| SharedString::from("Ctrl+J"));
            let terminal_shortcut = props
                .terminal_shortcut
                .get()
                .unwrap_or_else(|| SharedString::from("Ctrl+`"));
            let cx_panel = cx;
            let panel = toggle()
                .label(Some(SharedString::from("Bottom panel")))
                .icon(Some(SharedString::from("arrow-bar-down")))
                .variant(ToggleVariant::Outline)
                .size(ToggleSize::Sm)
                .pressed(Some(bottom_panel))
                .disabled(disabled)
                .accessibility_label(Some(SharedString::from(format!(
                    "Bottom panel: {}",
                    if bottom_panel { "on" } else { "off" }
                ))))
                .on_pressed_change(move |next: &bool| {
                    cx_panel.emit(LayoutSwitcherEvent::BottomPanelChange(*next));
                })
                .child(
                    view()
                        .app_class(Some(SharedString::from(KBD_ROW)))
                        .child(kbd().label(Some(panel_shortcut.clone()))),
                );
            let cx_terminal = cx;
            let drawer = toggle()
                .label(Some(SharedString::from("Terminal")))
                .icon(Some(SharedString::from("terminal")))
                .variant(ToggleVariant::Outline)
                .size(ToggleSize::Sm)
                .pressed(Some(terminal))
                .disabled(disabled)
                .accessibility_label(Some(SharedString::from(format!(
                    "Terminal drawer: {}",
                    if terminal { "on" } else { "off" }
                ))))
                .on_pressed_change(move |next: &bool| {
                    cx_terminal.emit(LayoutSwitcherEvent::TerminalChange(*next));
                })
                .child(
                    view()
                        .app_class(Some(SharedString::from(KBD_ROW)))
                        .child(kbd().label(Some(terminal_shortcut.clone()))),
                );
            let mut root = view()
                .app_class(Some(SharedString::from(ROOT)))
                .child(group)
                .child(
                    view()
                        .app_class(Some(SharedString::from(TOGGLES)))
                        .child(panel)
                        .child(drawer),
                )
                .child(
                    text(format!(
                        ":: {} · panel {} · terminal {}",
                        layout.label(),
                        if bottom_panel { "on" } else { "off" },
                        if terminal { "on" } else { "off" }
                    ))
                    .app_class(Some(SharedString::from(STATE))),
                );
            if disabled {
                root = root.child(
                    text(format!(
                        "[!] {}",
                        props
                            .disabled_reason
                            .get()
                            .unwrap_or_else(|| SharedString::from("Layout is locked"))
                    ))
                    .app_class(Some(SharedString::from(DISABLED_REASON))),
                );
            }
            Some(root.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<LayoutSwitcher>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            GROUP,
            TOGGLES,
            STATE,
            DISABLED_REASON,
            KBD_ROW,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn layout_ids_round_trip() {
        for mode in [LayoutMode::Edit, LayoutMode::Split, LayoutMode::Full] {
            assert_eq!(LayoutMode::from_id(mode.id()), Some(mode));
        }
        assert_eq!(LayoutMode::from_id("other"), None);
    }
}
