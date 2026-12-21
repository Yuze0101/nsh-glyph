//! An inline chip for a long pasted block, with expandable raw text and removal.

use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex w-full min-w-0 flex-col items-start gap-1 font-mono text-foreground";
const CHIP_ROW: &str =
    "inline-flex max-w-full min-w-0 flex-row items-center bg-secondary text-[13px]";
const MAIN: &str = "flex min-w-0 cursor-pointer flex-row items-center gap-1.5 border-0 \
    bg-transparent px-2 py-1 text-left font-mono text-[13px] text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const HEADING: &str = "min-w-0 truncate";
const CHEVRON: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";
const REMOVE: &str = "flex h-6 w-6 shrink-0 cursor-pointer items-center justify-center \
    border-0 border-l border-border bg-transparent text-muted-foreground \
    hover:bg-secondary hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const RAW: &str = "flex w-full min-w-0 flex-col bg-secondary";
const RAW_HEADER: &str = "flex flex-row items-center justify-between gap-2 px-2 py-1";
const COLLAPSE: &str = "cursor-pointer border-0 bg-transparent p-0 font-mono text-[11px] \
    font-bold text-accent-foreground hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const RAW_COUNT: &str = "font-mono text-[11px] tabular-nums text-muted-foreground";
const RAW_SCROLL: &str = "max-h-64 w-full";
const RAW_LINES: &str = "flex w-full min-w-0 flex-col px-2 py-1";
const LINE: &str = "flex min-h-4 w-full min-w-0 flex-row items-baseline gap-3";
const LINE_NO: &str = "w-8 shrink-0 select-none text-right font-mono text-[11px] \
    tabular-nums text-muted-foreground";
const LINE_TEXT: &str = "min-w-0 flex-1 font-mono text-[13px] leading-relaxed text-foreground";

/// Props for [`PasteChip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PasteChipProps {
    /// Paste identity, shown as `#N`.
    pub id: Prop<SharedString>,
    /// Chip heading; `Pasted text` by default.
    pub label: Prop<Option<SharedString>>,
    /// Line count; derived from `text` when zero.
    #[prop(default)]
    pub lines: Prop<u32>,
    /// A short preview used for the accessible description.
    pub preview: Prop<Option<SharedString>>,
    /// The exact raw text restored when sent; never truncated by the component.
    pub text: Prop<SharedString>,
}

/// Events emitted by [`PasteChip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PasteChipEvent {
    /// The chip expanded or collapsed.
    #[args(expanded)]
    Expand(bool),
    /// The chip was removed by the × control or Backspace.
    Remove,
}

fn line_count(lines: u32, text: &str) -> u32 {
    if lines > 0 {
        lines
    } else if text.is_empty() {
        0
    } else {
        text.split('\n').count() as u32
    }
}

/// One pasted block: a one-line chip and an expandable raw source view.
#[component]
pub fn PasteChip(props: PasteChipProps, cx: Scope<PasteChipEvent>) -> impl IntoElement {
    let open = signal(false);
    let removed = signal(false);
    let last_id = stored(props.id.get_untracked());
    effect(move || {
        let next = props.id.get();
        if last_id.replace(next.clone()) != next {
            untracked(|| {
                open.set(false);
                removed.set(false);
            });
        }
    });
    let remove = move || {
        if !untracked(|| removed.get()) {
            untracked(|| removed.set(true));
            cx.emit(PasteChipEvent::Remove);
        }
    };
    view()
        .app_class(Some(SharedString::from(ROOT)))
        .style_when(move || removed.get(), |style| style.hidden())
        .on_key_down(move |event: &KeyEvent| {
            if !event.is_composing
                && event.key.as_str() == "Backspace"
                && !untracked(|| removed.get())
            {
                remove();
            }
        })
        .child(dynamic(move || {
            if removed.get() {
                return None;
            }
            let id = props.id.get();
            let label = props
                .label
                .get()
                .unwrap_or_else(|| SharedString::from("Pasted text"));
            let raw = props.text.get();
            let count = line_count(props.lines.get(), raw.as_str());
            let heading = if id.is_empty() {
                SharedString::from(format!("{label} · {count} lines"))
            } else {
                SharedString::from(format!("{label} #{id} · {count} lines"))
            };
            let expanded = open.get();
            let spoken = match props.preview.get() {
                Some(preview) => format!("{heading}. Preview: {preview}"),
                None => heading.to_string(),
            };
            let toggle = move || {
                let next = !open.get_untracked();
                untracked(|| open.set(next));
                cx.emit(PasteChipEvent::Expand(next));
            };
            let mut body = view().app_class(Some(SharedString::from(ROOT))).child(
                view()
                    .app_class(Some(SharedString::from(CHIP_ROW)))
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(spoken)
                            .focusable(true)
                            .accessibility_state(move || AccessibilityState {
                                expanded: Some(open.get()),
                                ..AccessibilityState::default()
                            })
                            .app_class(Some(SharedString::from(MAIN)))
                            .on_press(move |_: &()| toggle())
                            .child(text(heading).app_class(Some(SharedString::from(HEADING))))
                            .child(
                                text(if expanded { "▾" } else { "▸" })
                                    .app_class(Some(SharedString::from(CHEVRON))),
                            ),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!(
                                "Remove {}",
                                props
                                    .label
                                    .get_untracked()
                                    .unwrap_or_else(|| SharedString::from("pasted text"))
                            ))
                            .focusable(true)
                            .app_class(Some(SharedString::from(REMOVE)))
                            .on_press(move |_: &()| remove())
                            .child(pixel_icon_inline(
                                "close",
                                PixelIconSize::Xs,
                                PixelIconTone::Muted,
                            )),
                    ),
            );
            if expanded {
                let mut lines = view().app_class(Some(SharedString::from(RAW_LINES)));
                for (index, line) in raw.split('\n').enumerate() {
                    let content = if line.is_empty() {
                        SharedString::from(" ")
                    } else {
                        SharedString::from(line.to_owned())
                    };
                    lines = lines.child(
                        view()
                            .app_class(Some(SharedString::from(LINE)))
                            .child(
                                view()
                                    .accessibility_elements_hidden(true)
                                    .app_class(Some(SharedString::from(LINE_NO)))
                                    .child(text(format!("{}", index + 1))),
                            )
                            .child(text(content).app_class(Some(SharedString::from(LINE_TEXT)))),
                    );
                }
                body = body.child(
                    view()
                        .app_class(Some(SharedString::from(RAW)))
                        .child(
                            view()
                                .app_class(Some(SharedString::from(RAW_HEADER)))
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Collapse pasted text")
                                        .focusable(true)
                                        .app_class(Some(SharedString::from(COLLAPSE)))
                                        .on_press(move |_: &()| toggle())
                                        .child(text("Collapse")),
                                )
                                .child(
                                    text(format!("{count} lines"))
                                        .app_class(Some(SharedString::from(RAW_COUNT))),
                                ),
                        )
                        .child(
                            scroll()
                                .app_class(Some(SharedString::from(RAW_SCROLL)))
                                .child(lines),
                        ),
                );
            }
            Some(body.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<PasteChip>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn line_counts_include_trailing_rows() {
        assert_eq!(line_count(0, "a\nb\n"), 3);
        assert_eq!(line_count(0, ""), 0);
        assert_eq!(line_count(9, "a"), 9);
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT, CHIP_ROW, MAIN, HEADING, CHEVRON, REMOVE, RAW, RAW_HEADER, COLLAPSE, RAW_COUNT,
            RAW_SCROLL, RAW_LINES, LINE, LINE_NO, LINE_TEXT,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
