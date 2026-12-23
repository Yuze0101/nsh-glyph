//! [`Empty`] and its parts, after shadcn/ui's `empty.tsx`.
//!
//! NSH keeps its square corners and uses Pixelarticons for the media icon.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon};
use crate::ui::foundation::style::sx;

const EMPTY: &str = sx![
    "flex min-w-0 flex-1 flex-col items-center justify-center gap-6",
    square,
    "p-6 text-center text-balance md:p-12",
    body,
];
const HEADER: &str = "flex max-w-sm flex-col items-center gap-2 text-center";
const HEADER_TERMINAL: &str = "flex w-full max-w-sm flex-col items-center gap-2 text-center";
const MEDIA: &str = "mb-2 flex shrink-0 items-center justify-center";
const TITLE: &str = "text-lg font-medium";
const DESCRIPTION: &str = sx![body, "leading-relaxed", muted_ink];
const CONTENT: &str = sx![
    "flex w-full max-w-sm min-w-0 flex-col items-center gap-4",
    body,
    "text-balance"
];

/// How an empty view's media looks: shadcn's `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum EmptyMediaVariant {
    /// The media as it is (an avatar, an image).
    #[default]
    Default,
    /// A 24-point icon on a muted 40-point tile.
    Icon,
}

impl EmptyMediaVariant {
    fn classes(self) -> &'static str {
        match self {
            EmptyMediaVariant::Default => sx![clear_bg],
            EmptyMediaVariant::Icon => {
                sx![
                    "flex size-10 shrink-0 items-center justify-center",
                    square,
                    muted_bg,
                    ink
                ]
            }
        }
    }

    fn icon_size(self) -> PixelIconSize {
        match self {
            EmptyMediaVariant::Default => PixelIconSize::Sm,
            EmptyMediaVariant::Icon => PixelIconSize::Lg,
        }
    }
}

/// Props for content-only [`Empty`] parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyPartProps {
    /// The part's content.
    pub children: Prop<Children>,
}

/// A centered empty view with media, title, description and actions.
#[component]
pub fn Empty(props: EmptyPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(EMPTY)))
        .child(props.children)
}

/// The media, title and description block of an [`Empty`].
#[component]
pub fn EmptyHeader(props: EmptyPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(
            if !Dialect::current().has_pixel() {
                HEADER_TERMINAL
            } else {
                HEADER
            },
        )))
        .child(props.children)
}

/// Props for [`EmptyMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyMediaProps {
    /// `default` or `icon` (a muted tile).
    #[prop(default)]
    pub variant: Prop<EmptyMediaVariant>,
    /// A Pixelarticons glyph: 24 points on the icon tile.
    pub icon: Prop<Option<SharedString>>,
    /// Other media: an avatar, an image.
    pub children: Prop<Children>,
}

/// The picture above an empty view's title.
#[component]
pub fn EmptyMedia(props: EmptyMediaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let variant = props.variant;
    let icon = props.icon;
    view()
        .app_class(move || Some(cn([MEDIA, variant.get().classes()])))
        .child(dynamic(move || {
            icon.get().map(|name| {
                pixel_icon()
                    .name(name)
                    .size(variant.get().icon_size())
                    .tone(PixelIconTone::Inherit)
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props for [`EmptyTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyTitleProps {
    /// The title.
    pub title: Prop<Option<SharedString>>,
    /// Content after the title.
    pub children: Prop<Children>,
}

/// The title of an empty view.
#[component]
pub fn EmptyTitle(props: EmptyTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    text(move || props.title.get().unwrap_or_default())
        .app_class(Some(SharedString::from(TITLE)))
        .child(props.children)
}

/// Props for [`EmptyDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyDescriptionProps {
    /// The description.
    pub description: Prop<Option<SharedString>>,
    /// Content after the description.
    pub children: Prop<Children>,
}

/// Supporting copy under an empty view's title.
#[component]
pub fn EmptyDescription(props: EmptyDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    text(move || props.description.get().unwrap_or_default())
        .app_class(Some(SharedString::from(DESCRIPTION)))
        .child(props.children)
}

/// The actions under an empty view's header.
#[component]
pub fn EmptyContent(props: EmptyPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(CONTENT)))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Empty>();
    registry.register::<EmptyHeader>();
    registry.register::<EmptyMedia>();
    registry.register::<EmptyTitle>();
    registry.register::<EmptyDescription>();
    registry.register::<EmptyContent>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = cn([
            EMPTY,
            HEADER,
            HEADER_TERMINAL,
            MEDIA,
            TITLE,
            DESCRIPTION,
            CONTENT,
        ])
        .to_string();
        for variant in [EmptyMediaVariant::Default, EmptyMediaVariant::Icon] {
            all.push(' ');
            all.push_str(variant.classes());
        }
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
