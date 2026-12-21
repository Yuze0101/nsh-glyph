//! A full-screen viewer for one image, over the page ground.
//!
//! The reference component pinches, pans and swipes the image away on the
//! native layer. The Rust component keeps the viewer's frame and dismissal:
//! the image is fitted over a dimmed ground, the caption is its `alt` text,
//! and a close control asks the app to close it. Escape and the back button
//! close it through the native modal layer; the ground closes it on press.

use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

use crate::ui::overlays::modal::OpenContext;

const BACKDROP: &str = "fixed inset-0 z-50 bg-background";
const CONTENT: &str = "fixed inset-0 z-50 flex flex-col items-center justify-center p-8";
const IMAGE: &str = "h-full w-full object-contain";
const CAPTION: &str = "pointer-events-none absolute inset-x-0 bottom-0 z-10 border-t \
    border-border bg-background px-6 py-3 text-center font-mono text-[11px] \
    text-muted-foreground";
const CLOSE: &str = "absolute right-4 top-4 z-10 inline-flex size-8 cursor-pointer \
    items-center justify-center border border-border bg-card font-mono text-[13px] \
    font-bold text-foreground hover:border-foreground hover:bg-secondary hover:text-foreground \
    active:translate-y-px focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";

/// Props for [`ImageViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageViewerProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Open at first when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// The image's address: a URL, a file path or an `asset:/` URI.
    pub src: Prop<Option<SharedString>>,
    /// What the image shows: it names the image for screen readers and is
    /// the caption.
    pub alt: Prop<Option<SharedString>>,
}

/// Events emitted by [`ImageViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageViewerEvent {
    /// The viewer asked to close: the close control, Escape or the back
    /// button, or a press on the ground. The app closes it by making `open`
    /// false.
    Close,
}

/// One image fitted over a dimmed full-screen ground.
///
/// The viewer is a modal on the native layer: Escape and the back button
/// emit [`ImageViewerEvent::Close`], and so do the `[x]` close control and a
/// press on the ground. The `alt` text names the image and draws as its
/// caption. The app closes the viewer by making `open` false.
#[component]
pub fn ImageViewer(props: ImageViewerProps, cx: Scope<ImageViewerEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |next| {
        if !next {
            cx.emit(ImageViewerEvent::Close);
        }
    });
    let src = props.src;
    let alt = props.alt;
    let shown = state.clone();
    view().child(when(
        move || shown.get(),
        move || {
            let title = alt;
            let cancel = state.clone();
            let backdrop_close = state.clone();
            let button_close = state.clone();
            nsh_base::dialog()
                .role(AccessibilityRole::Dialog)
                .animation(ModalAnimation::Fade)
                .label(move || {
                    title
                        .get()
                        .unwrap_or_else(|| SharedString::from("Image viewer"))
                })
                .on_cancel(move || cancel.set(false))
                .flex_1()
                .child(
                    view()
                        .accessibility_elements_hidden(true)
                        .focusable(false)
                        .app_class(Some(SharedString::from(BACKDROP)))
                        .on_press(move || backdrop_close.set(false)),
                )
                .child(
                    view()
                        .app_class(Some(SharedString::from(CONTENT)))
                        .pointer_events(PointerEvents::BoxNone)
                        .child(dynamic(move || {
                            src.get().map(|src| {
                                image(src)
                                    .role(AccessibilityRole::Image)
                                    .accessible(true)
                                    .optional_label(move || alt.get())
                                    .app_class(Some(SharedString::from(IMAGE)))
                                    .into_element()
                            })
                        }))
                        .child(when(
                            move || alt.get().is_some(),
                            move || {
                                view()
                                    .accessibility_elements_hidden(false)
                                    .pointer_events(PointerEvents::None)
                                    .app_class(Some(SharedString::from(CAPTION)))
                                    .child(dynamic(move || {
                                        alt.get().map(|value| text(value).into_element())
                                    }))
                            },
                        ))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Close")
                                .cursor_pointer()
                                .app_class(Some(SharedString::from(CLOSE)))
                                .on_press(move || button_close.set(false))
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
    registry.register::<ImageViewer>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown: Vec<String> = [BACKDROP, CONTENT, IMAGE, CAPTION, CLOSE]
            .into_iter()
            .flat_map(crate::cn::unknown_classes)
            .collect();
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
