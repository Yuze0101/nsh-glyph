//! A square thumbnail attachment card with size, status, preview and removal.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::ui::agent::attachment_strip::format_attachment_bytes;
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::display::skeleton as skeleton_element;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex min-w-0 max-w-[340px] flex-row items-start gap-3 bg-card p-2.5 \
    font-mono text-foreground";
const THUMB: &str = "relative flex h-16 w-16 shrink-0 items-center justify-center \
    overflow-hidden border border-border bg-secondary font-mono text-[11px] font-bold \
    text-muted-foreground";
const THUMB_IMAGE: &str = "h-full w-full object-cover";
const CONTENT: &str = "flex min-w-0 flex-1 flex-col gap-0.5";
const NAME: &str = "min-w-0 truncate font-mono text-[13px] font-bold text-foreground";
const META: &str = "min-w-0 truncate font-mono text-[11px] tabular-nums text-muted-foreground";
const STATUS_OK: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const STATUS_WARN: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const STATUS_MUTED: &str = "font-mono text-[11px] text-muted-foreground";
const STATUS_BAD: &str = "font-mono text-[11px] font-bold text-destructive";
const ACTIONS: &str = "flex shrink-0 flex-row items-center gap-1 self-center";
const ICON_ACTION: &str = "flex size-6 shrink-0 cursor-pointer items-center justify-center \
    border-0 bg-transparent text-muted-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const PREVIEW_BACKDROP: &str = "fixed inset-0 z-50 bg-background";
const PREVIEW_CONTENT: &str = "fixed inset-0 z-50 flex flex-col items-center \
    justify-center p-8";
const PREVIEW_IMAGE: &str = "h-full w-full object-contain";
const PREVIEW_CAPTION: &str = "pointer-events-none absolute inset-x-0 bottom-0 z-10 border-t \
    border-border bg-background px-6 py-3 text-center font-mono text-[13px] \
    text-muted-foreground";
const PREVIEW_CLOSE: &str = "absolute right-4 top-4 z-10 inline-flex size-8 cursor-pointer \
    items-center justify-center border border-border bg-card font-mono text-[13px] font-bold \
    text-foreground hover:border-foreground hover:bg-secondary hover:text-foreground \
    active:translate-y-px focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";

/// The lifecycle of an [`ImageAttachmentCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ImageAttachmentStatus {
    /// Ready to send.
    #[default]
    Ready,
    /// Still uploading or optimizing locally.
    Uploading,
    /// Optimized before send, with both sizes.
    Optimized,
    /// The upload or optimization failed.
    Failed,
    /// Exceeds the message budget.
    Oversized,
    /// A non-image text placeholder.
    Text,
    /// A non-image PDF placeholder.
    Pdf,
}

impl ImageAttachmentStatus {
    fn placeholder(self) -> &'static str {
        match self {
            ImageAttachmentStatus::Text => "[TXT]",
            ImageAttachmentStatus::Pdf => "[PDF]",
            _ => "[IMG]",
        }
    }

    fn status_text(self) -> (&'static str, &'static str) {
        match self {
            ImageAttachmentStatus::Ready => ("[OK] Ready", STATUS_OK),
            ImageAttachmentStatus::Uploading => ("[i] Uploading", STATUS_MUTED),
            ImageAttachmentStatus::Optimized => ("[OK] Optimized", STATUS_OK),
            ImageAttachmentStatus::Failed => ("[ERR] Upload failed", STATUS_BAD),
            ImageAttachmentStatus::Oversized => ("[~] Over budget", STATUS_WARN),
            ImageAttachmentStatus::Text => ("[OK] Text", STATUS_OK),
            ImageAttachmentStatus::Pdf => ("[OK] PDF", STATUS_OK),
        }
    }
}

/// Props for [`ImageAttachmentCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageAttachmentCardProps {
    /// File name.
    pub name: Prop<SharedString>,
    /// Dimensions such as `1280×800`.
    pub dimensions: Prop<Option<SharedString>>,
    /// Original byte size.
    #[prop(default)]
    pub bytes: Prop<f64>,
    /// Optimized byte size, when known.
    pub optimized_bytes: Prop<Option<f64>>,
    /// Image URL, file path, `asset:/` URI or imported image asset.
    pub thumbnail: Prop<Option<ImageSrc>>,
    /// Lifecycle state.
    #[prop(default)]
    pub status: Prop<ImageAttachmentStatus>,
}

/// Events emitted by [`ImageAttachmentCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageAttachmentCardEvent {
    /// Preview was requested, or the thumbnail opened.
    Preview,
    /// The attachment was removed.
    Remove,
    /// A failed upload asked to retry.
    Retry,
}

/// A square image attachment tile; it displays only and never writes to disk.
#[component]
pub fn ImageAttachmentCard(
    props: ImageAttachmentCardProps,
    cx: Scope<ImageAttachmentCardEvent>,
) -> impl IntoElement {
    let preview_open = signal(false);
    let preview_for_key = cx;
    view()
        .role(AccessibilityRole::Group)
        .label(move || SharedString::from(format!("Attachment {}", props.name.get())))
        .app_class(Some(SharedString::from(ROOT)))
        .on_key_down(move |event: &KeyEvent| {
            if !event.is_composing
                && (event.key.as_str() == "Delete" || event.key.as_str() == "Backspace")
            {
                preview_for_key.emit(ImageAttachmentCardEvent::Remove);
            }
        })
        .child(dynamic(move || {
            let name = props.name.get();
            let status = props.status.get();
            let thumbnail = props.thumbnail.get();
            let dimensions = props.dimensions.get();
            let bytes = props.bytes.get();
            let optimized = props.optimized_bytes.get();
            let placeholder = status.placeholder();
            let thumb_content = if status == ImageAttachmentStatus::Uploading {
                skeleton_element()
                    .app_class(Some(SharedString::from("h-16 w-16 shrink-0")))
                    .into_element()
            } else {
                let show_image = matches!(
                    status,
                    ImageAttachmentStatus::Ready
                        | ImageAttachmentStatus::Optimized
                        | ImageAttachmentStatus::Oversized
                );
                let thumb_src = thumbnail.clone();
                let has_pixel = Dialect::current().has_pixel();
                dynamic(move || {
                    if show_image
                        && has_pixel
                        && let Some(src) = thumb_src.clone()
                    {
                        return Some(
                            image(src)
                                .app_class(Some(SharedString::from(THUMB_IMAGE)))
                                .into_element(),
                        );
                    }
                    Some(text(placeholder).into_element())
                })
                .into_element()
            };
            let mut meta = Vec::new();
            if let Some(dimensions) = dimensions.clone() {
                meta.push(dimensions.to_string());
            }
            match optimized {
                Some(optimized) => meta.push(format!(
                    "{} → {}",
                    format_attachment_bytes(bytes),
                    format_attachment_bytes(optimized)
                )),
                None => meta.push(format_attachment_bytes(bytes)),
            }
            let (status_label, status_class) = status.status_text();
            let can_preview = !matches!(
                status,
                ImageAttachmentStatus::Uploading | ImageAttachmentStatus::Failed
            );
            let mut actions = view().app_class(Some(SharedString::from(ACTIONS)));
            if status == ImageAttachmentStatus::Failed {
                actions = actions.child(
                    button()
                        .label(Some(SharedString::from("Retry")))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .on_press(move || cx.emit(ImageAttachmentCardEvent::Retry)),
                );
            } else if can_preview {
                let preview_src = thumbnail.clone();
                actions = actions.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(format!("Preview {name}"))
                        .focusable(true)
                        .app_class(Some(SharedString::from(ICON_ACTION)))
                        .on_press(move |_: &()| {
                            if preview_src.is_some()
                                && matches!(
                                    status,
                                    ImageAttachmentStatus::Ready | ImageAttachmentStatus::Optimized
                                )
                            {
                                untracked(|| preview_open.set(true));
                            }
                            cx.emit(ImageAttachmentCardEvent::Preview);
                        })
                        .child(pixel_icon_inline(
                            "image",
                            PixelIconSize::Sm,
                            PixelIconTone::Muted,
                        )),
                );
            }
            actions = actions.child(
                view()
                    .role(AccessibilityRole::Button)
                    .label(format!("Remove {name}"))
                    .focusable(true)
                    .app_class(Some(SharedString::from(ICON_ACTION)))
                    .on_press(move |_: &()| cx.emit(ImageAttachmentCardEvent::Remove))
                    .child(pixel_icon_inline(
                        "close",
                        PixelIconSize::Xs,
                        PixelIconTone::Muted,
                    )),
            );
            view()
                .flex_row()
                .items_start()
                .gap_3()
                .child(
                    view()
                        .app_class(Some(SharedString::from(THUMB)))
                        .child(thumb_content),
                )
                .child(
                    view()
                        .app_class(Some(SharedString::from(CONTENT)))
                        .child(text(name).app_class(Some(SharedString::from(NAME))))
                        .child(text(meta.join(" · ")).app_class(Some(SharedString::from(META))))
                        .child(
                            text(status_label).app_class(Some(SharedString::from(status_class))),
                        ),
                )
                .child(actions)
                .into_element()
        }))
        .child(when(
            move || preview_open.get(),
            move || {
                let src = props.thumbnail.get();
                let name = props.name.get();
                let alt = name.clone();
                let backdrop_close = preview_open;
                let button_close = preview_open;
                let cancel_close = preview_open;
                nsh_base::dialog()
                    .role(AccessibilityRole::Dialog)
                    .animation(ModalAnimation::Fade)
                    .label(move || alt.clone())
                    .on_cancel(move || untracked(|| cancel_close.set(false)))
                    .flex_1()
                    .child(
                        view()
                            .accessibility_elements_hidden(true)
                            .focusable(false)
                            .app_class(Some(SharedString::from(PREVIEW_BACKDROP)))
                            .on_press(move || untracked(|| backdrop_close.set(false))),
                    )
                    .child(
                        view()
                            .app_class(Some(SharedString::from(PREVIEW_CONTENT)))
                            .pointer_events(PointerEvents::BoxNone)
                            .child(dynamic({
                                let src = src.clone();
                                move || {
                                    src.clone().map(|src| {
                                        if Dialect::current().has_pixel() {
                                            image(src)
                                                .role(AccessibilityRole::Image)
                                                .accessible(true)
                                                .label("Attachment preview")
                                                .app_class(Some(SharedString::from(PREVIEW_IMAGE)))
                                                .into_element()
                                        } else {
                                            text("[IMG] Attachment preview").into_element()
                                        }
                                    })
                                }
                            }))
                            .child(
                                view()
                                    .accessibility_elements_hidden(false)
                                    .pointer_events(PointerEvents::None)
                                    .app_class(Some(SharedString::from(PREVIEW_CAPTION)))
                                    .child(text(name)),
                            )
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Close preview")
                                    .focusable(true)
                                    .app_class(Some(SharedString::from(PREVIEW_CLOSE)))
                                    .on_press(move |_: &()| untracked(|| button_close.set(false)))
                                    .child(pixel_icon_inline(
                                        "close",
                                        PixelIconSize::Sm,
                                        PixelIconTone::Inherit,
                                    )),
                            ),
                    )
            },
        ))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ImageAttachmentCard>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_have_visible_placeholders_and_status_marks() {
        assert_eq!(ImageAttachmentStatus::Text.placeholder(), "[TXT]");
        assert_eq!(ImageAttachmentStatus::Pdf.placeholder(), "[PDF]");
        assert!(
            ImageAttachmentStatus::Failed
                .status_text()
                .0
                .contains("[ERR]")
        );
        assert!(
            ImageAttachmentStatus::Oversized
                .status_text()
                .0
                .contains("[~]")
        );
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = crate::cn::cn([
            ROOT,
            THUMB,
            THUMB_IMAGE,
            CONTENT,
            NAME,
            META,
            STATUS_OK,
            STATUS_WARN,
            STATUS_MUTED,
            STATUS_BAD,
            ACTIONS,
            ICON_ACTION,
            PREVIEW_BACKDROP,
            PREVIEW_CONTENT,
            PREVIEW_IMAGE,
            PREVIEW_CAPTION,
            PREVIEW_CLOSE,
            "h-16 w-16 shrink-0",
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
