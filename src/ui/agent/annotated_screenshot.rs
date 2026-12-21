//! A screenshot annotation block: numbered markers over an image, editable
//! annotation rows and an insert-into-input callback.

use std::time::Duration;

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::kbd::kbd;

const ROOT: &str = "flex w-full min-w-0 flex-col gap-2 font-mono text-foreground";
const IMAGE_BOX: &str = "relative w-fit max-w-full self-center overflow-hidden \
    border border-border bg-secondary";
const IMAGE: &str = "block h-auto max-h-[360px] w-auto max-w-full";
const PLACE_OVERLAY: &str = "absolute inset-0 z-0 cursor-crosshair border border-primary \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const MARKER: &str = "absolute z-10 flex size-5 cursor-pointer items-center justify-center \
    border border-background bg-primary font-mono text-[11px] font-bold text-primary-foreground \
    hover:border-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const MARKER_SELECTED: &str = "absolute z-10 flex size-5 cursor-pointer items-center justify-center \
    border border-foreground bg-foreground font-mono text-[11px] font-bold text-background \
    hover:border-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const PLACE_HINT: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 font-mono \
    text-[11px] font-bold text-accent-foreground";
const LIST: &str = "flex w-full min-w-0 flex-col";
const ROW: &str = "flex min-h-9 min-w-0 flex-row items-center gap-2 border-b border-border \
    px-0.5 py-1 last:border-b-0";
const ROW_SELECTED: &str = "bg-secondary";
const NUMBER: &str = "inline-flex size-5 shrink-0 cursor-pointer items-center justify-center \
    border border-border bg-card font-mono text-[11px] font-bold text-foreground \
    hover:border-primary hover:text-accent-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const NUMBER_SELECTED: &str = "inline-flex size-5 shrink-0 cursor-pointer items-center justify-center \
    border border-primary bg-card font-mono text-[11px] font-bold text-accent-foreground \
    hover:border-primary hover:text-accent-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const INPUT: &str = "h-8 min-w-0 flex-1 border border-input bg-card px-2 font-mono text-[13px] \
    text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring";
const ROW_TEXT: &str = "min-w-0 flex-1 truncate font-mono text-[13px] text-foreground";
const ROW_TEXT_MUTED: &str = "min-w-0 flex-1 truncate font-mono text-[13px] text-muted-foreground";
const ACTIONS: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const STATUS_OK: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const STATUS_BAD: &str = "font-mono text-[11px] font-bold text-destructive";
const EMPTY_IMAGE: &str = "flex h-[180px] w-full flex-col items-center justify-center gap-1 \
    border border-border bg-secondary px-3 text-center font-mono text-muted-foreground";
const TUI_HEADER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 border border-border \
    bg-secondary px-2 py-1 font-mono text-[11px] text-secondary-foreground";
const TUI_TAG: &str = "shrink-0 font-mono text-[11px] font-bold text-accent-foreground";

/// One numbered annotation placed on a screenshot with normalized coordinates
/// from 0 to 1.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ScreenshotAnnotation {
    /// Stable identifier.
    pub id: SharedString,
    /// Horizontal position, 0 at the left edge and 1 at the right.
    pub x: f32,
    /// Vertical position, 0 at the top edge and 1 at the bottom.
    pub y: f32,
    /// Editable note text.
    pub text: SharedString,
}

impl ScreenshotAnnotation {
    /// An annotation at normalized `(x, y)`.
    pub fn new(id: impl Into<SharedString>, x: f32, y: f32, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            x,
            y,
            text: text.into(),
        }
    }
}

/// Props for [`AnnotatedScreenshot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AnnotatedScreenshotProps {
    /// The screenshot; `None` renders nothing and takes no space.
    pub src: Prop<Option<ImageSrc>>,
    /// Spoken description of the image.
    pub alt: Prop<Option<SharedString>>,
    /// Short image label used in the TUI header and placeholders.
    pub name: Prop<Option<SharedString>>,
    /// Controlled annotation list.
    pub annotations: Prop<Option<Vec<ScreenshotAnnotation>>>,
    /// Initial annotations when uncontrolled.
    #[prop(default)]
    pub default_annotations: Prop<Vec<ScreenshotAnnotation>>,
    /// Keeps the screenshot and notes visible but hides editing controls.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Why the image cannot be used (`Too large`, `Unsupported format`).
    pub error: Prop<Option<SharedString>>,
    /// Insert button copy.
    pub insert_label: Prop<Option<SharedString>>,
    /// Add button copy.
    pub add_label: Prop<Option<SharedString>>,
    /// Spoken block label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`AnnotatedScreenshot`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AnnotatedScreenshotEvent {
    /// The annotation list changed (add, edit, delete).
    #[args(annotations)]
    AnnotationsChange(Vec<ScreenshotAnnotation>),
    /// Insert into input was pressed with the complete image and annotations.
    #[args(image, annotations)]
    Insert(ImageSrc, Vec<ScreenshotAnnotation>),
}

/// A screenshot with numbered annotation markers, editable notes and insert.
#[component]
pub fn AnnotatedScreenshot(
    props: AnnotatedScreenshotProps,
    cx: Scope<AnnotatedScreenshotEvent>,
) -> impl IntoElement {
    let own_annotations = signal(props.default_annotations.get_untracked());
    let annotations = computed(move || {
        props
            .annotations
            .get()
            .unwrap_or_else(|| own_annotations.get())
    });
    let placing = signal(false);
    let selected = signal(None::<SharedString>);
    let image_size = signal((0.0f32, 0.0f32));
    let next_id = signal(annotations.get_untracked().len() as u32 + 1);
    let focus_seq = signal(0u32);
    let inserted_tick = signal(0u32);
    let inserted = signal(false);
    let last_input = element_ref();
    effect(move || {
        let seq = focus_seq.get();
        let _ = annotations.get().len();
        if seq > 0 {
            nsh_core::element::after_render(move || last_input.focus());
        }
    });
    effect(move || {
        if inserted_tick.get() == 0 {
            return;
        }
        untracked(|| inserted.set(true));
        let task = set_timeout(Duration::from_millis(2000), move || {
            untracked(|| inserted.set(false));
        });
        cleanup(move || task.cancel());
    });
    let commit = move |next: Vec<ScreenshotAnnotation>| {
        if props.annotations.get_untracked().is_none() {
            untracked(|| own_annotations.set(next.clone()));
        }
        cx.emit(AnnotatedScreenshotEvent::AnnotationsChange(next));
    };
    let place = move |nx: f32, ny: f32| {
        if props.readonly.get_untracked() || props.error.get_untracked().is_some() {
            return;
        }
        let id_number = untracked(|| {
            let existing = annotations.get();
            let mut candidate = next_id.get();
            while existing
                .iter()
                .any(|item| item.id.as_str() == format!("a{candidate}"))
            {
                candidate += 1;
            }
            next_id.set(candidate + 1);
            candidate
        });
        let annotation = ScreenshotAnnotation::new(
            format!("a{id_number}"),
            nx.clamp(0.03, 0.97),
            ny.clamp(0.04, 0.96),
            "",
        );
        let mut next = untracked(|| annotations.get());
        next.push(annotation.clone());
        untracked(|| {
            selected.set(Some(annotation.id.clone()));
            placing.set(false);
            focus_seq.update(|value| *value = value.wrapping_add(1));
        });
        commit(next);
    };
    let clear_annotations = move || {
        if props.readonly.get_untracked() {
            return;
        }
        untracked(|| {
            selected.set(None);
            placing.set(false);
        });
        commit(Vec::new());
    };
    let src_missing = computed(move || props.src.get().is_none());
    view()
        .role(AccessibilityRole::Group)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| SharedString::from("Annotated screenshot"))
        })
        .app_class(Some(SharedString::from("flex w-full min-w-0")))
        .style_when(move || src_missing.get(), |style| style.hidden())
        .on_key_down(move |event: &KeyEvent| {
            if !event.is_composing && event.key.as_str() == "Escape" {
                untracked(|| placing.set(false));
            }
        })
        .child(dynamic(move || {
            let src = props.src.get()?;
            let name = props
                .name
                .get()
                .unwrap_or_else(|| SharedString::from("screenshot"));
            let alt = props
                .alt
                .get()
                .unwrap_or_else(|| SharedString::from("Screenshot"));
            let items = annotations.get();
            let error = props.error.get();
            let readonly = props.readonly.get() || error.is_some();
            let is_placing = placing.get();
            let terminal = !Dialect::current().has_pixel();
            let cx_annotations = cx;
            let add_action = move || {
                if props.readonly.get_untracked() || props.error.get_untracked().is_some() {
                    return;
                }
                if !Dialect::current().has_pixel() {
                    place(0.5, 0.5);
                } else {
                    untracked(|| placing.update(|value| *value = !*value));
                }
            };
            let mut root = view().app_class(Some(SharedString::from(ROOT)));
            if terminal {
                root = root.child(
                    view()
                        .app_class(Some(SharedString::from(TUI_HEADER)))
                        .child(text("[IMG]").app_class(Some(SharedString::from(TUI_TAG))))
                        .child(text(format!("{name} · {} annotations", items.len()))),
                );
            } else if let Some(error) = error.clone() {
                root = root.child(
                    view().app_class(Some(SharedString::from(EMPTY_IMAGE))).child(
                        text(format!("[!] {error}"))
                            .app_class(Some(SharedString::from(STATUS_BAD))),
                    ),
                );
            } else {
                let marker_items = items.clone();
                let marker_selected = selected;
                let overlay = when(move || is_placing && !readonly, move || {
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Place annotation on image")
                        .focusable(true)
                        .app_class(Some(SharedString::from(PLACE_OVERLAY)))
                        .on_press(move |event: &PressEvent| {
                            let (width, height) = untracked(|| image_size.get());
                            let nx = if width > 0.0 {
                                event.position.x.0 / width
                            } else {
                                0.5
                            };
                            let ny = if height > 0.0 {
                                event.position.y.0 / height
                            } else {
                                0.5
                            };
                            // A keyboard activation (clicks == 0) has no pointer position.
                            let (nx, ny) = if event.clicks == 0 {
                                (0.5, 0.5)
                            } else {
                                (nx, ny)
                            };
                            place(nx, ny);
                        })
                });
                let markers = dynamic(move || {
                    let (width, height) = image_size.get();
                    let mut layer = view();
                    for (index, annotation) in marker_items.iter().enumerate() {
                        let left = (annotation.x.clamp(0.0, 1.0) * width - 10.0).max(0.0);
                        let top = (annotation.y.clamp(0.0, 1.0) * height - 10.0).max(0.0);
                        let id = annotation.id.clone();
                        let is_selected = marker_selected.get().as_deref() == Some(id.as_str());
                        let label = if annotation.text.trim().is_empty() {
                            format!("Annotation {}", index + 1)
                        } else {
                            format!("Annotation {}: {}", index + 1, annotation.text)
                        };
                        layer = layer.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(label)
                                .focusable(true)
                                .absolute()
                                .left(px(left))
                                .top(px(top))
                                .app_class(Some(SharedString::from(if is_selected {
                                    MARKER_SELECTED
                                } else {
                                    MARKER
                                })))
                                .on_press(move |_: &()| {
                                    untracked(|| marker_selected.set(Some(id.clone())));
                                })
                                .child(text(format!("{}", index + 1))),
                        );
                    }
                    Some(layer.into_element())
                });
                let mut box_view = view()
                    .app_class(Some(SharedString::from(IMAGE_BOX)))
                    .on_layout(move |frame: &Bounds<Points>| {
                        untracked(|| {
                            image_size.set((frame.size.width.0, frame.size.height.0));
                        });
                    });
                box_view = box_view.child(
                    image(src.clone())
                        .role(AccessibilityRole::Image)
                        .accessible(true)
                        .label(alt.clone())
                        .app_class(Some(SharedString::from(IMAGE))),
                );
                box_view = box_view.child(overlay).child(markers);
                root = root.child(box_view);
            }
            if is_placing && !terminal && !readonly {
                root = root.child(
                    view()
                        .app_class(Some(SharedString::from(PLACE_HINT)))
                        .child(text("[i] Click image to place annotation"))
                        .child(kbd().label(Some(SharedString::from("Esc"))))
                        .child(text("exit")),
                );
            }
            if !items.is_empty() {
                let total = items.len();
                let mut list = view().app_class(Some(SharedString::from(LIST)));
                for (index, annotation) in items.clone().into_iter().enumerate() {
                    let id = annotation.id.clone();
                    let is_selected = selected.get().as_deref() == Some(id.as_str());
                    let number = index + 1;
                    let number_button = view()
                        .role(AccessibilityRole::Button)
                        .label(format!("Select annotation {number}"))
                        .focusable(true)
                        .app_class(Some(SharedString::from(if is_selected {
                            NUMBER_SELECTED
                        } else {
                            NUMBER
                        })))
                        .on_press({
                            let id = id.clone();
                            move |_: &()| {
                                untracked(|| selected.set(Some(id.clone())));
                            }
                        })
                        .child(text(format!("{number}")));
                    let mut row = view()
                        .app_class(Some(cn([
                            ROW,
                            if is_selected { ROW_SELECTED } else { "" },
                        ])))
                        .child(number_button);
                    if readonly {
                        let shown = if annotation.text.trim().is_empty() {
                            SharedString::from("—")
                        } else {
                            annotation.text.clone()
                        };
                        row = row.child(text(shown).app_class(Some(SharedString::from(
                            if annotation.text.trim().is_empty() {
                                ROW_TEXT_MUTED
                            } else {
                                ROW_TEXT
                            },
                        ))));
                    } else {
                        let edit_id = id.clone();
                        let items_for_edit = items.clone();
                        let cx_edit = cx;
                        let mut field = nsh_base::input()
                            .value({
                                let text = annotation.text.clone();
                                move || text.to_string()
                            })
                            .placeholder(|| "Describe this annotation...".to_owned())
                            .label(SharedString::from(format!(
                                "Annotation {number} text"
                            )))
                            .app_class(Some(SharedString::from(INPUT)))
                            .on_change(move |value: &str| {
                                let mut next = items_for_edit.clone();
                                if let Some(item) =
                                    next.iter_mut().find(|item| item.id == edit_id)
                                {
                                    item.text = SharedString::from(value.to_owned());
                                }
                                if props.annotations.get_untracked().is_none() {
                                    untracked(|| own_annotations.set(next.clone()));
                                }
                                cx_edit.emit(AnnotatedScreenshotEvent::AnnotationsChange(next));
                            });
                        if index + 1 == total {
                            field = field.element_ref(&last_input);
                        }
                        row = row.child(field);
                        let remove_id = id.clone();
                        let items_for_remove = items.clone();
                        row = row.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(format!("Delete annotation {number}"))
                                .focusable(true)
                                .app_class(Some(SharedString::from(
                                    "flex size-7 shrink-0 cursor-pointer items-center justify-center \
                                     border-0 bg-transparent text-muted-foreground \
                                     hover:bg-secondary hover:text-foreground \
                                     focus-visible:outline-none focus-visible:ring-2 \
                                     focus-visible:ring-ring",
                                )))
                                .on_press(move |_: &()| {
                                    if props.readonly.get_untracked() {
                                        return;
                                    }
                                    let next: Vec<ScreenshotAnnotation> = items_for_remove
                                        .iter()
                                        .filter(|item| item.id != remove_id)
                                        .cloned()
                                        .collect();
                                    if untracked(|| selected.get()).as_deref()
                                        == Some(remove_id.as_str())
                                    {
                                        untracked(|| selected.set(None));
                                    }
                                    if props.annotations.get_untracked().is_none() {
                                        untracked(|| own_annotations.set(next.clone()));
                                    }
                                    cx_annotations
                                        .emit(AnnotatedScreenshotEvent::AnnotationsChange(next));
                                })
                                .child(if terminal {
                                    text("×").into_element()
                                } else {
                                    pixel_icon_inline(
                                        "trash",
                                        PixelIconSize::Xs,
                                        PixelIconTone::Muted,
                                    )
                                }),
                        );
                    }
                    list = list.child(row);
                }
                root = root.child(list);
            }
            let mut actions = view().app_class(Some(SharedString::from(ACTIONS)));
            if !readonly {
                let add_label = if is_placing {
                    SharedString::from("Cancel placement")
                } else {
                    props
                        .add_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("Add annotation"))
                };
                actions = actions.child(
                    button()
                        .label(Some(add_label))
                        .icon(Some(SharedString::from(if is_placing {
                            "close"
                        } else {
                            "plus"
                        })))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .disabled(error.is_some())
                        .accessibility_label(Some(SharedString::from(if is_placing {
                            "Cancel annotation placement"
                        } else {
                            "Add annotation"
                        })))
                        .on_press(add_action),
                );
                if !items.is_empty() {
                    actions = actions.child(
                        button()
                            .label(Some(SharedString::from("Clear")))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .accessibility_label(Some(SharedString::from(
                                "Clear all annotations",
                            )))
                            .on_press(clear_annotations),
                    );
                }
            }
            let insert_label = props
                .insert_label
                .get()
                .unwrap_or_else(|| SharedString::from("Insert into input"));
            let cx_insert = cx;
            let insert_src = props.src.get_untracked();
            actions = actions.child(
                button()
                    .label(Some(SharedString::from(if terminal {
                        format!("↵ {insert_label}")
                    } else {
                        insert_label.to_string()
                    })))
                    .icon(if terminal {
                        None
                    } else {
                        Some(SharedString::from("corner-down-left"))
                    })
                    .variant(ButtonVariant::Default)
                    .size(ButtonSize::Sm)
                    .disabled(error.is_some())
                    .accessibility_label(Some(SharedString::from(
                        "Insert screenshot and annotations into the input",
                    )))
                    .on_press(move || {
                        if let Some(src) = insert_src.clone() {
                            let current = untracked(|| annotations.get());
                            cx_insert.emit(AnnotatedScreenshotEvent::Insert(src, current));
                            untracked(|| {
                                inserted_tick.update(|value| *value = value.wrapping_add(1));
                            });
                        }
                    }),
            );
            root = root.child(actions);
            if inserted.get() {
                root = root.child(
                    text("[OK] Inserted into input")
                        .app_class(Some(SharedString::from(STATUS_OK))),
                );
            }
            if terminal
                && let Some(error) = error
            {
                root = root.child(
                    text(format!("[!] {error}"))
                        .app_class(Some(SharedString::from(STATUS_BAD))),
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
    registry.register::<AnnotatedScreenshot>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            IMAGE_BOX,
            IMAGE,
            PLACE_OVERLAY,
            MARKER,
            MARKER_SELECTED,
            PLACE_HINT,
            LIST,
            ROW,
            ROW_SELECTED,
            NUMBER,
            NUMBER_SELECTED,
            INPUT,
            ROW_TEXT,
            ROW_TEXT_MUTED,
            ACTIONS,
            STATUS_OK,
            STATUS_BAD,
            EMPTY_IMAGE,
            TUI_HEADER,
            TUI_TAG,
            "flex size-7 shrink-0 cursor-pointer items-center justify-center \
             border-0 bg-transparent text-muted-foreground \
             hover:bg-secondary hover:text-foreground \
             focus-visible:outline-none focus-visible:ring-2 \
             focus-visible:ring-ring",
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
