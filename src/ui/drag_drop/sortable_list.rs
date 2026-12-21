//! A reorderable list on `nsh/core`'s native drag events.

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use nsh_core::element::ReadSignal;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Blink, Glow, Rung, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::layout_adv::resizable::matrix_grip;

use super::{SORTABLE_KIND, accepts, drag_payload, payload_id};

const ROOT: &str = "flex w-full flex-col border border-border bg-card font-mono text-foreground";
const ROW: &str = "relative flex flex-row items-center gap-3 border-b border-border \
    px-3 py-2 font-mono text-[13px] last:border-b-0 \
    data-dragging:border-dashed data-dragging:border-primary \
    data-dragging:bg-secondary data-dragging:text-foreground";
const ROW_REST: &str = "bg-background text-foreground hover:bg-accent hover:text-accent-foreground";
const ROW_DISABLED: &str = "bg-muted text-muted-foreground";
const INDEX: &str = "w-6 shrink-0 font-mono text-[11px] font-bold";
const GRIP: &str = "flex shrink-0 items-center";
const CONTENT: &str = "flex min-w-0 flex-1 flex-col gap-0.5";
const LABEL: &str = "truncate font-mono text-[13px] font-bold";
const DETAIL: &str = "truncate font-mono text-[11px]";
const ACTIONS: &str = "flex shrink-0 flex-row items-center gap-0.5";
const MOVE: &str = "flex size-6 shrink-0 cursor-pointer items-center justify-center \
    border border-transparent \
    hover:border-border hover:bg-card hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const MOVE_OFF: &str = "flex size-6 shrink-0 items-center justify-center \
    border border-transparent text-muted-foreground";
const LINE_TOP: &str = "pointer-events-none absolute left-0 right-0 top-0 h-[2px] bg-primary";
const LINE_BOTTOM: &str = "pointer-events-none absolute left-0 right-0 bottom-0 h-[2px] bg-primary";
const LINE_OFF: &str = "pointer-events-none absolute left-0 right-0 top-0 h-[2px] bg-transparent";
const PREVIEW: &str = "flex w-fit flex-row items-center gap-2 border border-primary \
    bg-background px-2.5 py-1.5 font-mono text-[13px] font-bold text-foreground";
const PREVIEW_INDEX: &str = "font-mono text-[11px] font-bold text-muted-foreground";
const EMPTY: &str = "flex min-h-16 w-full items-center justify-center p-4 \
    font-mono text-[11px] font-bold text-muted-foreground";

/// The classes of a row settled on its resting rung, or glowing through the
/// afterglow ladder.
fn row_state(rung: Rung) -> SharedString {
    if rung == Rung::Rest {
        SharedString::new_static(ROW_REST)
    } else {
        cn([rung.surface(), rung.ink()])
    }
}

/// The ink of a row child at `rung`: the ladder's ink while glowing, the
/// child's own quiet ink at rest.
fn ink(rung: Rung, quiet: &'static str) -> &'static str {
    if rung == Rung::Rest {
        quiet
    } else {
        rung.ink()
    }
}

/// One row of a [`SortableList`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct SortableItem {
    /// What identifies it in `onReorder`; must be unique in the list.
    pub id: SharedString,
    /// Its visible row label.
    pub label: SharedString,
    /// Optional secondary text under the label.
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
}

impl SortableItem {
    /// An item of `id`, labelled `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
        }
    }

    /// Adds a secondary line under the label.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// Props for [`SortableList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SortableListProps {
    /// The rows in their current order. The app updates this order from
    /// `onReorder`.
    #[prop(default)]
    pub items: Prop<Vec<SortableItem>>,
    /// Locks the list: no row drags and no move button acts.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken name for the list.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Shown while the list has no items. Defaults to `No items`.
    pub empty_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`SortableList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SortableListEvent {
    /// The rows moved: the new order of item ids, and the source and final
    /// index of the moved row. Emitted for pointer drags and for the
    /// keyboard move buttons.
    #[args(order, from, to)]
    Reorder(Vec<SharedString>, usize, usize),
}

fn next_order(ids: &[SharedString], from: usize, to: usize) -> Vec<SharedString> {
    let mut order = ids.to_vec();
    if from >= order.len() || to >= order.len() || from == to {
        return order;
    }
    let moved = order.remove(from);
    order.insert(to, moved);
    order
}

fn move_glyph(name: &'static str, glyph: &'static str) -> AnyElement {
    if Dialect::current().has_pixel() {
        pixel_icon_inline(name, PixelIconSize::Xs, PixelIconTone::Inherit)
    } else {
        text(glyph)
            .accessibility_elements_hidden(true)
            .into_element()
    }
}

/// The insertion line on this row when it is the drop target. It blinks on
/// the slow clock so the slot stays visible without sliding.
fn insertion_line(
    marker: Signal<Option<(usize, bool)>>,
    blink: Blink,
    index: ReadSignal<usize>,
    before: bool,
) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(true)
        .app_class(move || {
            let armed = marker.get() == Some((index.get(), before));
            let on = armed && blink.lit();
            Some(SharedString::from(if on {
                if before { LINE_TOP } else { LINE_BOTTOM }
            } else {
                LINE_OFF
            }))
        })
}

/// A vertical list whose rows reorder by drag or by their move buttons.
#[component]
pub fn SortableList(props: SortableListProps, cx: Scope<SortableListEvent>) -> impl IntoElement {
    let marker: Signal<Option<(usize, bool)>> = signal(None);
    let blink = Blink::new();
    let glow = Glow::new();
    let landed: Signal<Option<SharedString>> = signal(None);
    view()
        .role(AccessibilityRole::List)
        .optional_label(props.accessibility_label)
        .app_class(move || {
            Some(cn([
                ROOT,
                if props.disabled.get() {
                    ROW_DISABLED
                } else {
                    ""
                },
            ]))
        })
        .child(when(
            move || props.items.get().is_empty(),
            move || {
                text(move || {
                    let label = props
                        .empty_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("No items"));
                    format!("[ {} ]", label)
                })
                .app_class(Some(SharedString::from(EMPTY)))
            },
        ))
        .child(each(
            props.items,
            |item| item.id.clone(),
            move |entry, index| {
                let items = props.items;
                let disabled = props.disabled;
                let label = move || entry.get().label;
                let moved = move |from: usize, to: usize| {
                    let current = items.get_untracked();
                    let ids: Vec<SharedString> =
                        current.iter().map(|item| item.id.clone()).collect();
                    if from >= ids.len() || to >= ids.len() || from == to {
                        return;
                    }
                    let order = next_order(&ids, from, to);
                    landed.set(Some(ids[from].clone()));
                    glow.pulse(motion_active(true));
                    cx.emit(SortableListEvent::Reorder(order, from, to));
                };

                let aim = move |next: Option<(usize, bool)>| {
                    if marker.get_untracked() != next {
                        marker.set(next);
                        blink.arm(next.is_some(), true);
                    }
                };
                let set_target = move |event: &DragEvent| {
                    let before = event.position.y.0 < event.size.height.0 / 2.0;
                    aim(Some((index.get_untracked(), before)));
                };
                let clear_target = move |_: &DragEvent| {
                    if marker
                        .get_untracked()
                        .is_some_and(|(row, _)| row == index.get_untracked())
                    {
                        aim(None);
                    }
                };

                let row_rung = move || {
                    if disabled.get() {
                        return Rung::Rest;
                    }
                    let id = entry.get().id;
                    if landed.get().as_deref() == Some(id.as_str()) {
                        glow.rung()
                    } else {
                        Rung::Rest
                    }
                };

                let entry_preview = entry;
                let index_preview = index;
                let preview = view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(PREVIEW)))
                    .child(text("⠿").app_class(Some(SharedString::from(PREVIEW_INDEX))))
                    .child(text(move || format!("{:02}", index_preview.get() + 1)))
                    .child(text(move || entry_preview.get().label));

                let up_name = move || format!("Move {} up", entry.get().label);
                let down_name = move || format!("Move {} down", entry.get().label);

                let row_disabled = disabled.get_untracked();
                let mut row = view()
                    .role(AccessibilityRole::Group)
                    .app_class(move || {
                        let state = if disabled.get() {
                            SharedString::new_static(ROW_DISABLED)
                        } else {
                            row_state(row_rung())
                        };
                        Some(SharedString::from(format!("{ROW} {state}")))
                    })
                    .can_drop(CanDrop::new(move |value: &DragValue| {
                        if disabled.get_untracked() || !accepts(value, Some(SORTABLE_KIND)) {
                            return false;
                        }
                        let Some(id) = payload_id(value) else {
                            return false;
                        };
                        if id == entry.get_untracked().id {
                            return false;
                        }
                        items.get_untracked().iter().any(|item| item.id == id)
                    }))
                    .on_drag_enter(move |event: &DragEvent| set_target(event))
                    .on_drag_over(move |event: &DragEvent| set_target(event))
                    .on_drag_leave(move |event: &DragEvent| clear_target(event))
                    .on_drop(move |event: &DragEvent| {
                        aim(None);
                        if disabled.get_untracked() {
                            return;
                        }
                        let Some(dragged) = payload_id(&event.value) else {
                            return;
                        };
                        let current = items.get_untracked();
                        let Some(from) = current.iter().position(|item| item.id == dragged) else {
                            return;
                        };
                        let target = index.get_untracked();
                        let before = event.position.y.0 < event.size.height.0 / 2.0;
                        let mut slot = if before { target } else { target + 1 };
                        if slot > from {
                            slot -= 1;
                        }
                        if slot >= current.len() {
                            slot = current.len().saturating_sub(1);
                        }
                        moved(from, slot);
                    })
                    .child(
                        text(move || format!("{:02}", index.get() + 1)).app_class(move || {
                            Some(cn([INDEX, ink(row_rung(), "text-muted-foreground")]))
                        }),
                    )
                    .child(
                        view()
                            .accessibility_elements_hidden(true)
                            .app_class(Some(SharedString::from(GRIP)))
                            .child(matrix_grip(Axis::Vertical)),
                    )
                    .child(
                        view()
                            .app_class(Some(SharedString::from(CONTENT)))
                            .child(text(label()).app_class(move || {
                                let quiet = if disabled.get() {
                                    "text-muted-foreground"
                                } else {
                                    "text-foreground"
                                };
                                Some(cn([LABEL, ink(row_rung(), quiet)]))
                            }))
                            .child(dynamic(move || {
                                entry.get().detail.map(|detail| {
                                    text(detail)
                                        .app_class(move || {
                                            Some(cn([
                                                DETAIL,
                                                ink(row_rung(), "text-muted-foreground"),
                                            ]))
                                        })
                                        .into_element()
                                })
                            })),
                    )
                    .child(
                        view()
                            .app_class(Some(SharedString::from(ACTIONS)))
                            .child({
                                let can_up = move || index.get() > 0;
                                let mut button = view()
                                    .role(AccessibilityRole::Button)
                                    .label(up_name)
                                    .app_class(move || {
                                        let live = !disabled.get() && can_up();
                                        Some(cn([
                                            if live { MOVE } else { MOVE_OFF },
                                            ink(row_rung(), "text-muted-foreground"),
                                        ]))
                                    })
                                    .child(move_glyph("chevron-up", "↑"));
                                if !row_disabled && index.get_untracked() > 0 {
                                    button = button.on_press(move |_: &()| {
                                        if disabled.get_untracked() {
                                            return;
                                        }
                                        let current = index.get_untracked();
                                        if current > 0 {
                                            moved(current, current - 1);
                                        }
                                    });
                                } else {
                                    button = button.disabled(true);
                                }
                                button
                            })
                            .child({
                                let can_down = move || index.get() + 1 < items.get().len();
                                let mut button = view()
                                    .role(AccessibilityRole::Button)
                                    .label(down_name)
                                    .app_class(move || {
                                        let live = !disabled.get() && can_down();
                                        Some(cn([
                                            if live { MOVE } else { MOVE_OFF },
                                            ink(row_rung(), "text-muted-foreground"),
                                        ]))
                                    })
                                    .child(move_glyph("chevron-down", "↓"));
                                if !row_disabled && can_down() {
                                    button = button.on_press(move |_: &()| {
                                        if disabled.get_untracked() {
                                            return;
                                        }
                                        let current = index.get_untracked();
                                        if current + 1 < items.get_untracked().len() {
                                            moved(current, current + 1);
                                        }
                                    });
                                } else {
                                    button = button.disabled(true);
                                }
                                button
                            }),
                    )
                    .child(insertion_line(marker, blink, index, true))
                    .child(insertion_line(marker, blink, index, false));
                if !row_disabled {
                    row = row
                        .drag_value(move || {
                            DragValue::new(drag_payload(SORTABLE_KIND, entry.get().id.as_str()))
                        })
                        .drag_preview(preview.into_element());
                }
                row
            },
        ))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<SortableList>();
}

#[cfg(test)]
mod tests {
    use nsh_core::prelude::SharedString;

    use crate::ui::foundation::motion::Rung;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = [
            super::ROOT,
            super::ROW,
            super::ROW_REST,
            super::ROW_DISABLED,
            super::INDEX,
            super::GRIP,
            super::CONTENT,
            super::LABEL,
            super::DETAIL,
            super::ACTIONS,
            super::MOVE,
            super::MOVE_OFF,
            super::LINE_TOP,
            super::LINE_BOTTOM,
            super::LINE_OFF,
            super::PREVIEW,
            super::PREVIEW_INDEX,
            super::EMPTY,
            "text-foreground",
            "text-muted-foreground",
        ]
        .join(" ");
        for rung in [Rung::Hot, Rung::Lit, Rung::Cool, Rung::Rest] {
            all.push(' ');
            all.push_str(rung.cell());
            all.push(' ');
            all.push_str(rung.surface());
            all.push(' ');
            all.push_str(rung.ink());
        }
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn disabled_rows_and_move_buttons_use_readable_muted_tokens() {
        assert!(!super::ROW_DISABLED.contains("opacity"));
        assert!(super::ROW_DISABLED.contains("bg-muted"));
        assert!(super::ROW_DISABLED.contains("text-muted-foreground"));
        assert!(!super::MOVE_OFF.contains("opacity"));
        assert!(super::MOVE_OFF.contains("text-muted-foreground"));
        assert!(super::LINE_TOP.contains("bg-primary"));
        assert!(super::LINE_BOTTOM.contains("bg-primary"));
    }

    #[test]
    fn reorder_moves_the_source_row() {
        let ids: Vec<SharedString> = ["a", "b", "c"]
            .into_iter()
            .map(SharedString::from)
            .collect();
        let moved = super::next_order(&ids, 0, 2);
        assert_eq!(
            moved.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
            ["b", "c", "a"]
        );
        let same = super::next_order(&ids, 1, 1);
        assert_eq!(
            same.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
    }
}
