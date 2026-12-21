//! A hard-edged file attachment card.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const BASE: &str =
    "flex w-full flex-row items-center gap-3 rounded-none border bg-background p-3 font-mono";
const BASE_VERTICAL: &str = "flex w-40 flex-col items-start gap-2 rounded-none border \
    bg-background p-2 font-mono";
const GLYPH: &str = "flex h-10 w-12 shrink-0 items-center justify-center border \
    font-mono text-[11px] font-bold";
const CONTENT: &str = "flex min-w-0 flex-1 flex-col gap-1";
const NAME: &str = "truncate font-mono text-[13px] font-bold";
const META: &str = "truncate font-mono text-[11px] text-muted-foreground";
const STATUS: &str = "font-mono text-[11px] font-bold";
const ACTIONS: &str = "flex shrink-0 flex-row items-center gap-2";
const FOCUS: &str = "cursor-pointer focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";

/// The lifecycle state of an [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AttachmentStatus {
    /// The file is available.
    #[default]
    Ready,
    /// The file is still being transferred.
    Uploading,
    /// The transfer failed.
    Error,
}

/// The layout of an [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AttachmentOrientation {
    /// A file row: media, content and actions in one line.
    #[default]
    Horizontal,
    /// A media tile with its name underneath.
    Vertical,
}

/// The size of an [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AttachmentSize {
    /// The standard file row.
    #[default]
    Default,
    /// A compact file row.
    Sm,
    /// A dense file row for narrow chat surfaces.
    Xs,
}

impl AttachmentStatus {
    fn classes(self) -> (&'static str, &'static str, &'static str) {
        match self {
            AttachmentStatus::Ready => (
                "border-foreground",
                "border-foreground bg-foreground text-background",
                "text-muted-foreground",
            ),
            AttachmentStatus::Uploading => (
                "border-primary",
                "border-primary bg-secondary text-accent-foreground",
                "text-accent-foreground",
            ),
            AttachmentStatus::Error => (
                "border-destructive",
                "border-destructive bg-destructive text-background",
                "text-destructive",
            ),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            AttachmentStatus::Ready => "file",
            AttachmentStatus::Uploading => "upload",
            AttachmentStatus::Error => "warning-diamond",
        }
    }

    fn label(self) -> &'static str {
        match self {
            AttachmentStatus::Ready => "ready",
            AttachmentStatus::Uploading => "uploading",
            AttachmentStatus::Error => "error",
        }
    }
}

/// Props for [`Attachment`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentProps {
    /// The file name.
    pub name: Prop<Option<SharedString>>,
    /// Size, type or timestamp shown below the name.
    pub meta: Prop<Option<SharedString>>,
    /// A short printable-ASCII glyph; `FILE` by default.
    pub glyph: Prop<Option<SharedString>>,
    /// The attachment state.
    #[prop(default)]
    pub status: Prop<AttachmentStatus>,
    /// The attachment layout.
    #[prop(default)]
    pub orientation: Prop<AttachmentOrientation>,
    /// The attachment size.
    #[prop(default)]
    pub size: Prop<AttachmentSize>,
    /// A custom structured body: media, content and actions.
    pub body: Prop<Option<Slot>>,
    /// The name spoken by screen readers, when the visible name is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional trailing actions.
    pub children: Prop<Children>,
}

/// A file attachment row with name, metadata, ASCII glyph and state.
#[component]
pub fn Attachment(props: AttachmentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let name = props.name;
    let meta = props.meta;
    let glyph = props.glyph;
    let structured = props.body.get_untracked().is_some() || name.get_untracked().is_none();
    view()
        .role(AccessibilityRole::Group)
        .label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| name.get())
                .unwrap_or_default()
        })
        .app_class(move || {
            let (border, _, _) = props.status.get().classes();
            let base = match props.orientation.get() {
                AttachmentOrientation::Horizontal => BASE,
                AttachmentOrientation::Vertical => BASE_VERTICAL,
            };
            Some(cn([
                base,
                border,
                match props.size.get() {
                    AttachmentSize::Default => "",
                    AttachmentSize::Sm => "gap-2 p-2 text-[13px]",
                    AttachmentSize::Xs => "gap-1.5 p-1.5 text-[11px]",
                },
            ]))
        })
        .child(props.body.place(|slot| slot))
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .gap_3()
                .style_when(structured, |style| style.hidden())
                .child(
                    view()
                        .app_class(move || {
                            let (_, glyph_cls, _) = props.status.get().classes();
                            Some(cn([GLYPH, glyph_cls]))
                        })
                        .child(dynamic(move || match glyph.get() {
                            Some(value) => text(value).into_element(),
                            None => pixel_icon_inline(
                                props.status.get().icon(),
                                PixelIconSize::Sm,
                                PixelIconTone::Inherit,
                            )
                            .into_element(),
                        })),
                )
                .child(
                    view()
                        .app_class(Some(SharedString::from(CONTENT)))
                        .child(dynamic(move || {
                            name.get().map(|name| {
                                text(name)
                                    .app_class(Some(SharedString::from(NAME)))
                                    .into_element()
                            })
                        }))
                        .child(dynamic(move || {
                            meta.get().map(|meta| {
                                text(meta)
                                    .app_class(Some(SharedString::from(META)))
                                    .into_element()
                            })
                        }))
                        .child(text(move || props.status.get().label()).app_class(move || {
                            let (_, _, status) = props.status.get().classes();
                            Some(cn([STATUS, status]))
                        })),
                )
                .child(
                    view()
                        .app_class(Some(SharedString::from(ACTIONS)))
                        .child(props.children),
                ),
        )
}

/// Props for content-only attachment parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentPartProps {
    /// The part's content.
    pub children: Prop<Children>,
}

/// Props for a structured attachment's media.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentMediaProps {
    /// A short glyph when no custom content is supplied.
    pub glyph: Prop<Option<SharedString>>,
    /// The image URL or data URI.
    pub src: Prop<Option<ImageSrc>>,
    /// The spoken description of the image.
    pub alt: Prop<Option<SharedString>>,
    /// A custom icon or preview.
    pub children: Prop<Children>,
}

/// Props for an attachment's text parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentTextProps {
    /// Visible text.
    pub text: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// A custom file glyph or preview at the attachment's start.
#[component]
pub fn AttachmentMedia(props: AttachmentMediaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let glyph = props.glyph;
    let src = props.src;
    let alt = props.alt;
    view()
        .app_class(Some(SharedString::from(GLYPH)))
        .child(dynamic(move || {
            let alt = alt.get();
            src.get().map(|src| {
                image(src)
                    .size_full()
                    .accessible(alt.is_some())
                    .optional_label(alt)
                    .app_class(Some(SharedString::from("object-cover")))
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            glyph.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// The attachment's name and metadata column.
#[component]
pub fn AttachmentContent(props: AttachmentPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(CONTENT)))
        .child(props.children)
}

/// The attachment's primary name.
#[component]
pub fn AttachmentTitle(props: AttachmentTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let text_value = props.text;
    view()
        .app_class(Some(SharedString::from(NAME)))
        .child(dynamic(move || {
            text_value.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// The attachment's kind, size or upload state.
#[component]
pub fn AttachmentDescription(props: AttachmentTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let text_value = props.text;
    view()
        .app_class(Some(SharedString::from(META)))
        .child(dynamic(move || {
            text_value.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Trailing attachment actions.
#[component]
pub fn AttachmentActions(props: AttachmentPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(ACTIONS)))
        .child(props.children)
}

/// One action on an attachment.
#[component]
pub fn AttachmentAction(props: AttachmentPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .app_class(Some(SharedString::from(FOCUS)))
        .child(props.children)
}

/// Makes the whole attachment pressable.
#[component]
pub fn AttachmentTrigger(props: AttachmentPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Button)
        .focusable(true)
        .app_class(Some(SharedString::from(FOCUS)))
        .child(props.children)
}

/// A row of attachments that scrolls sideways.
#[component]
pub fn AttachmentGroup(props: AttachmentPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    scroll()
        .horizontal()
        .scrollbar(false)
        .app_class(Some(SharedString::from("flex w-full flex-row gap-2")))
        .child(props.children)
}

impl AttachmentElement {
    /// `.status(AttachmentStatus::Uploading)`.
    pub fn uploading(self) -> Self {
        self.status(AttachmentStatus::Uploading)
    }

    /// `.status(AttachmentStatus::Error)`.
    pub fn error(self) -> Self {
        self.status(AttachmentStatus::Error)
    }

    /// `.orientation(AttachmentOrientation::Vertical)`.
    pub fn vertical(self) -> Self {
        self.orientation(AttachmentOrientation::Vertical)
    }

    /// `.size(AttachmentSize::Sm)`.
    pub fn sm(self) -> Self {
        self.size(AttachmentSize::Sm)
    }

    /// `.size(AttachmentSize::Xs)`.
    pub fn xs(self) -> Self {
        self.size(AttachmentSize::Xs)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Attachment>();
    registry.register::<AttachmentMedia>();
    registry.register::<AttachmentContent>();
    registry.register::<AttachmentTitle>();
    registry.register::<AttachmentDescription>();
    registry.register::<AttachmentActions>();
    registry.register::<AttachmentAction>();
    registry.register::<AttachmentTrigger>();
    registry.register::<AttachmentGroup>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut unknown = Vec::new();
        for status in [
            AttachmentStatus::Ready,
            AttachmentStatus::Uploading,
            AttachmentStatus::Error,
        ] {
            let (border, glyph, label) = status.classes();
            let all = cn([
                BASE,
                BASE_VERTICAL,
                GLYPH,
                CONTENT,
                NAME,
                META,
                STATUS,
                ACTIONS,
                FOCUS,
                border,
                glyph,
                label,
                "gap-2 p-2 text-[13px]",
                "gap-1.5 p-1.5 text-[11px]",
            ]);
            unknown.extend(crate::cn::unknown_classes(all.as_ref()));
        }
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
