//! A page header that collapses from a tall visual band into a bar.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::style::sx;

const ROOT: &str = sx!["flex flex-col overflow-hidden", square, card_bg, mono, ink];
const BACKDROP: &str = sx![
    "relative flex shrink-0 flex-col overflow-hidden border-b",
    line,
    canvas_bg
];
const BACKDROP_OPEN: &str = "h-40";
const BACKDROP_COLLAPSED: &str = "h-12";
const BACKDROP_IMAGE: &str = "h-full w-full object-cover";
const BAR: &str = sx![
    "flex h-12 shrink-0 flex-row items-center gap-3",
    canvas_bg,
    "px-3"
];
const TITLE: &str = sx!["min-w-0 truncate", mono, "font-bold", ink];
const TITLE_OPEN: &str = "text-lg";
const TITLE_COLLAPSED: &str = sx![body];
const DESCRIPTION: &str = sx!["truncate px-3 py-1", mono, meta, muted_ink];

#[derive(Clone)]
struct CollapsingHeaderContext {
    collapsed: Memo<bool>,
}

fn collapsed_state() -> Memo<bool> {
    use_context::<CollapsingHeaderContext>()
        .map_or_else(|| computed(|| false), |context| context.collapsed)
}

fn backdrop_classes(collapsed: bool) -> SharedString {
    cn([
        BACKDROP,
        if collapsed {
            BACKDROP_COLLAPSED
        } else {
            BACKDROP_OPEN
        },
    ])
}

fn title_classes(collapsed: bool) -> SharedString {
    cn([
        TITLE,
        if collapsed {
            TITLE_COLLAPSED
        } else {
            TITLE_OPEN
        },
    ])
}

/// Props for [`CollapsingHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsingHeaderProps {
    /// Collapses the backdrop to a bar and hides the description.
    #[prop(default)]
    pub collapsed: Prop<bool>,
    /// The backdrop, description and bar parts.
    pub children: Prop<Children>,
}

/// The root of a collapsing header.
///
/// The reference drives the header from an `AnimatedValue` fed by the page's
/// scroll view. Rust exposes a simpler, faithful API: a single `collapsed`
/// boolean that the app switches from its own scroll or scroll-position
/// logic, instead of an animated interpolation. The parts still share one
/// state, so the backdrop, description and title collapse together.
#[component]
pub fn CollapsingHeader(props: CollapsingHeaderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(CollapsingHeaderContext {
        collapsed: computed(move || props.collapsed.get()),
    });
    view()
        .role(AccessibilityRole::Group)
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// Props for [`CollapsingHeaderBackdrop`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsingHeaderBackdropProps {
    /// An image URL, asset URI or data URI drawn full-bleed behind the title.
    pub src: Prop<Option<ImageSrc>>,
    /// The image's spoken label; without it the backdrop is decorative.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Additional content over the band, such as ASCII art.
    pub children: Prop<Children>,
}

/// The full-bleed visual band behind the bar. It shrinks from `h-40` to
/// `h-12` when the header collapses.
#[component]
pub fn CollapsingHeaderBackdrop(
    props: CollapsingHeaderBackdropProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let collapsed = collapsed_state();
    let src = props.src;
    view()
        .app_class(move || Some(backdrop_classes(collapsed.get())))
        .child(dynamic(move || {
            let label = props.accessibility_label.get();
            src.get().map(|src| {
                image(src)
                    .size_full()
                    .accessible(label.is_some())
                    .optional_label(label)
                    .app_class(Some(SharedString::from(BACKDROP_IMAGE)))
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props for [`CollapsingHeaderBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsingHeaderBarProps {
    /// The bar's content, usually a [`CollapsingHeaderTitle`].
    pub children: Prop<Children>,
}

/// The bar at the header's foot that stays as the backdrop collapses.
#[component]
pub fn CollapsingHeaderBar(
    props: CollapsingHeaderBarProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(BAR)))
        .child(props.children)
}

/// Props for [`CollapsingHeaderTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsingHeaderTitleProps {
    /// The title text.
    pub text: Prop<Option<SharedString>>,
    /// Additional content after the text.
    pub children: Prop<Children>,
}

/// The page title, shrinking from `text-lg` to `text-[13px]` as the header
/// collapses. It is a level-2 heading for screen readers.
#[component]
pub fn CollapsingHeaderTitle(
    props: CollapsingHeaderTitleProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let collapsed = collapsed_state();
    let value = props.text;
    view()
        .app_class(Some(SharedString::from("min-w-0 flex-1")))
        .child(dynamic(move || {
            let classes = title_classes(collapsed.get());
            value.get().map(|value| {
                text(value)
                    .role(AccessibilityRole::Header)
                    .accessibility_level(2)
                    .app_class(Some(classes))
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props for [`CollapsingHeaderDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsingHeaderDescriptionProps {
    /// The description line.
    pub text: Prop<Option<SharedString>>,
    /// Additional content instead of the text.
    pub children: Prop<Children>,
}

/// A line over the bar that hides when the header collapses.
#[component]
pub fn CollapsingHeaderDescription(
    props: CollapsingHeaderDescriptionProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let collapsed = collapsed_state();
    let value = props.text;
    view()
        .accessibility_elements_hidden(move || collapsed.get())
        .style_when(move || collapsed.get(), |style| style.hidden())
        .app_class(Some(SharedString::from(DESCRIPTION)))
        .child(dynamic(move || {
            value.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<CollapsingHeader>();
    registry.register::<CollapsingHeaderBackdrop>();
    registry.register::<CollapsingHeaderBar>();
    registry.register::<CollapsingHeaderTitle>();
    registry.register::<CollapsingHeaderDescription>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let classes = format!(
            "{ROOT} {BACKDROP} {BACKDROP_OPEN} {BACKDROP_COLLAPSED} {BACKDROP_IMAGE} \
             {BAR} {TITLE} {TITLE_OPEN} {TITLE_COLLAPSED} {DESCRIPTION} \
             {} {}",
            backdrop_classes(false),
            backdrop_classes(true),
        );
        let unknown = crate::cn::unknown_classes(&classes);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn the_backdrop_shrinks_and_the_title_scales() {
        let open = backdrop_classes(false);
        let collapsed = backdrop_classes(true);
        assert!(
            open.split_whitespace().any(|class| class == "h-40"),
            "the open backdrop keeps its tall band: {open}"
        );
        assert!(
            collapsed.split_whitespace().any(|class| class == "h-12"),
            "the collapsed backdrop shrinks to the bar height: {collapsed}"
        );
        assert!(
            title_classes(true)
                .split_whitespace()
                .any(|class| class == "text-[13px]"),
            "the collapsed title scales down"
        );
    }
}
