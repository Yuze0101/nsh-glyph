//! [`Avatar`], [`AvatarBadge`], [`AvatarGroup`] and [`AvatarGroupCount`],
//! after shadcn/ui's avatar family.
//!
//! The square NSH surface keeps the image, fallback and group behavior on
//! `nsh_base`'s native avatar loading state.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::pixel_icon::{PixelIconTone, pixel_icon};
use crate::ui::foundation::style::sx;

const ROOT: &str = sx![
    "relative inline-flex shrink-0 overflow-hidden",
    square,
    mono,
    "font-bold select-none"
];
const IMAGE: &str = "aspect-square size-full object-cover";
const FALLBACK: &str = sx![
    "flex size-full items-center justify-center",
    muted_bg,
    body,
    muted_ink
];
const IN_GROUP: &str = sx!["ring-2", ring_canvas];
const BADGE: &str = sx![
    "absolute right-0 bottom-0 z-10 inline-flex items-center justify-center",
    square,
    signal_fill,
    "ring-2",
    ring_canvas,
    "select-none",
];
const GROUP: &str = "flex -space-x-2";
const GROUP_COUNT: &str = sx![
    "relative flex size-8 shrink-0 items-center justify-center",
    square,
    muted_bg,
    mono,
    body,
    "font-bold",
    muted_ink,
    "ring-2",
    ring_canvas,
];

/// The size of an [`Avatar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AvatarSize {
    /// 24 points square.
    Sm,
    /// 32 points square.
    #[default]
    Md,
    /// 40 points square.
    Lg,
}

impl AvatarSize {
    fn root_classes(self) -> &'static str {
        match self {
            AvatarSize::Sm => "size-6",
            AvatarSize::Md => "size-8",
            AvatarSize::Lg => "size-10",
        }
    }

    fn fallback_classes(self) -> &'static str {
        match self {
            AvatarSize::Sm => sx![meta],
            AvatarSize::Md | AvatarSize::Lg => "",
        }
    }

    fn badge_classes(self) -> &'static str {
        match self {
            AvatarSize::Sm => "size-2",
            AvatarSize::Md => "size-2.5",
            AvatarSize::Lg => "size-3",
        }
    }

    fn badge_icon_classes(self) -> &'static str {
        match self {
            AvatarSize::Sm => "hidden",
            AvatarSize::Md | AvatarSize::Lg => "size-2",
        }
    }

    fn count_classes(self) -> &'static str {
        match self {
            AvatarSize::Sm => sx!["size-6", meta],
            AvatarSize::Md => "",
            AvatarSize::Lg => "size-10",
        }
    }

    fn count_icon_classes(self) -> &'static str {
        match self {
            AvatarSize::Sm => "size-3",
            AvatarSize::Md => "size-4",
            AvatarSize::Lg => "size-5",
        }
    }
}

/// The avatar's size, shared with its [`AvatarBadge`].
#[derive(Clone, Copy)]
struct AvatarContext(Prop<AvatarSize>);

/// Marks an [`Avatar`] inside an [`AvatarGroup`].
#[derive(Clone, Copy)]
struct InAvatarGroup;

/// Props for [`Avatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// The picture: a URL, an `asset:/` URI or a `data:` URI.
    pub src: Prop<Option<ImageSrc>>,
    /// The person's name: what screen readers say.
    pub alt: Prop<Option<SharedString>>,
    /// The visible initials while loading, on error, or without a picture.
    pub fallback: Prop<Option<SharedString>>,
    /// The avatar size.
    #[prop(default)]
    pub size: Prop<AvatarSize>,
    /// Additional classes for the picture.
    pub image_class: Prop<Option<SharedString>>,
    /// Additional classes for the initials fallback.
    pub fallback_class: Prop<Option<SharedString>>,
    /// Content over the picture, such as an [`AvatarBadge`].
    pub children: Prop<Children>,
}

/// A square avatar that shows an image or an accessible initials fallback.
#[component]
pub fn Avatar(props: AvatarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let in_group = use_context::<InAvatarGroup>().is_some();
    let src = props.src;
    let alt = props.alt;
    let fallback = props.fallback;
    let size = props.size;
    let image_class = props.image_class;
    let fallback_class = props.fallback_class;
    let children = props.children;
    provide_context(AvatarContext(size));
    nsh_base::avatar()
        .src(src)
        .accessibility_label(alt)
        .app_class(move || {
            Some(cn([
                ROOT,
                size.get().root_classes(),
                if in_group { IN_GROUP } else { "" },
            ]))
        })
        .image_class(move || Some(cn([IMAGE, image_class.get().as_deref().unwrap_or("")])))
        .fallback_class(move || {
            Some(cn([
                FALLBACK,
                size.get().fallback_classes(),
                fallback_class.get().as_deref().unwrap_or(""),
            ]))
        })
        .fallback(text(move || fallback.get().unwrap_or_default()))
        .child(children)
}

impl AvatarElement {
    /// `.size(AvatarSize::Sm)`.
    pub fn sm(self) -> Self {
        self.size(AvatarSize::Sm)
    }

    /// `.size(AvatarSize::Lg)`.
    pub fn lg(self) -> Self {
        self.size(AvatarSize::Lg)
    }
}

/// Props for [`AvatarBadge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarBadgeProps {
    /// A Pixelarticons glyph in the badge.
    pub icon: Prop<Option<SharedString>>,
    /// Content of the badge.
    pub children: Prop<Children>,
}

/// A status badge anchored at the avatar's lower-right corner.
#[component]
pub fn AvatarBadge(props: AvatarBadgeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let size = use_context::<AvatarContext>().map(|context| context.0);
    let size = move || size.map(|value| value.get()).unwrap_or_default();
    let icon = props.icon;
    let children = props.children;
    view()
        .app_class(move || Some(cn([BADGE, size().badge_classes()])))
        .accessibility_elements_hidden(true)
        .child(dynamic(move || {
            icon.get().map(|name| {
                pixel_icon()
                    .name(name)
                    .tone(PixelIconTone::Inherit)
                    .app_class(Some(SharedString::from(size().badge_icon_classes())))
                    .into_element()
            })
        }))
        .child(children)
}

/// Props for [`AvatarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarGroupProps {
    /// What screen readers say of the group.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The avatars, followed by an optional [`AvatarGroupCount`].
    pub children: Prop<Children>,
}

/// A row of avatars overlapping in the background color gap.
#[component]
pub fn AvatarGroup(props: AvatarGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(InAvatarGroup);
    nsh_base::avatar_group()
        .limit(u32::MAX)
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(GROUP)))
        .child(props.children)
}

/// Props for [`AvatarGroupCount`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarGroupCountProps {
    /// The count, for example `+3`.
    pub count: Prop<Option<SharedString>>,
    /// The size matching the group's avatars.
    #[prop(default)]
    pub size: Prop<AvatarSize>,
    /// A Pixelarticons glyph in place of the count.
    pub icon: Prop<Option<SharedString>>,
    /// Content after the count.
    pub children: Prop<Children>,
}

/// The trailing count of an [`AvatarGroup`].
#[component]
pub fn AvatarGroupCount(props: AvatarGroupCountProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let count = props.count;
    let size = props.size;
    let icon = props.icon;
    let children = props.children;
    view()
        .app_class(move || Some(cn([GROUP_COUNT, size.get().count_classes()])))
        .child(dynamic(move || {
            icon.get().map(|name| {
                pixel_icon()
                    .name(name)
                    .tone(PixelIconTone::Inherit)
                    .app_class(Some(SharedString::from(size.get().count_icon_classes())))
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            count.get().map(|value| text(value).into_element())
        }))
        .child(children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Avatar>();
    registry.register::<AvatarBadge>();
    registry.register::<AvatarGroup>();
    registry.register::<AvatarGroupCount>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = cn([ROOT, IMAGE, FALLBACK, IN_GROUP, BADGE, GROUP, GROUP_COUNT]).to_string();
        for size in [AvatarSize::Sm, AvatarSize::Md, AvatarSize::Lg] {
            all.push(' ');
            all.push_str(&cn([
                size.root_classes(),
                size.fallback_classes(),
                size.badge_classes(),
                size.badge_icon_classes(),
                size.count_classes(),
                size.count_icon_classes(),
            ]));
        }
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
