//! ASCII carousel slides on `nsh/base`'s native swipe and keyboard behavior.

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::cn::cn;

const ROOT: &str = "relative flex flex-col gap-3";
const VIEWPORT: &str = "w-full overflow-hidden";
const CONTENT_HORIZONTAL: &str = "flex w-full -ml-4";
const CONTENT_VERTICAL: &str = "flex w-full -mt-4 flex-col";
const ITEM_HORIZONTAL: &str = "min-w-0 shrink-0 grow-0 basis-full pl-4";
const ITEM_VERTICAL: &str = "min-w-0 shrink-0 grow-0 basis-full pt-4";
const CONTROL: &str = "flex h-8 min-w-8 cursor-pointer items-center justify-center rounded-none \
    border border-border bg-card px-2 font-mono text-[13px] font-bold \
    text-foreground hover:border-foreground hover:bg-secondary hover:text-foreground \
    active:bg-secondary active:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground \
    disabled:border-border";
const PAGINATION: &str = "flex flex-row items-center justify-center gap-1";
const PAGINATION_ITEM: &str = "flex h-6 w-6 cursor-pointer items-center justify-center \
    rounded-none border border-border bg-card font-mono text-[11px] font-bold \
    text-foreground hover:border-foreground hover:bg-secondary hover:text-foreground \
    active:bg-secondary active:text-foreground selected:border-primary \
    selected:bg-primary selected:text-primary-foreground disabled:pointer-events-none \
    disabled:bg-muted disabled:text-muted-foreground disabled:border-border";

/// Direction of a `Carousel`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CarouselOrientation {
    /// Slides move left and right.
    #[default]
    Horizontal,
    /// Slides move up and down.
    Vertical,
}

impl CarouselOrientation {
    fn axis(self) -> Axis {
        match self {
            CarouselOrientation::Horizontal => Axis::Horizontal,
            CarouselOrientation::Vertical => Axis::Vertical,
        }
    }

    fn content(self) -> &'static str {
        match self {
            CarouselOrientation::Horizontal => CONTENT_HORIZONTAL,
            CarouselOrientation::Vertical => CONTENT_VERTICAL,
        }
    }

    fn item(self) -> &'static str {
        match self {
            CarouselOrientation::Horizontal => ITEM_HORIZONTAL,
            CarouselOrientation::Vertical => ITEM_VERTICAL,
        }
    }
}

#[derive(Clone, Copy)]
struct CarouselContext {
    orientation: CarouselOrientation,
}

/// Props for `Carousel`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// Controlled slide index from zero.
    pub index: Prop<Option<u32>>,
    /// Initial slide index when uncontrolled.
    #[prop(default)]
    pub default_index: Prop<u32>,
    /// Slide direction.
    #[prop(default)]
    pub orientation: Prop<CarouselOrientation>,
    /// Wraps past the ends.
    #[prop(default)]
    pub looping: Prop<bool>,
    /// Spoken region label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Slides and controls.
    pub children: Prop<Children>,
}

/// Events emitted by `Carousel`.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    /// The user moved to another slide.
    #[args(index)]
    Change(u32),
}

/// A hard-edged carousel with native swipe and keyboard movement.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let orientation = props.orientation.get_untracked();
    provide_context(CarouselContext { orientation });
    nsh_base::carousel()
        .index(props.index)
        .default_index(props.default_index)
        .axis(orientation.axis())
        .looping(props.looping)
        .accessibility_label(props.accessibility_label)
        .on_change(move |index: &u32| cx.emit(CarouselEvent::Change(*index)))
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// Props for `CarouselContent`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselContentProps {
    /// Extra classes on the scrolling track, such as its height in a vertical carousel.
    pub content_class: Prop<Option<SharedString>>,
    /// The slides.
    pub children: Prop<Children>,
}

/// The native scroll track of a carousel.
#[component]
pub fn CarouselContent(props: CarouselContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let orientation = use_context::<CarouselContext>()
        .map_or(CarouselOrientation::Horizontal, |context| {
            context.orientation
        });
    let extra = props.content_class;
    view().app_class(Some(SharedString::from(VIEWPORT))).child(
        nsh_base::carousel_content()
            .app_class(move || {
                Some(cn([
                    orientation.content(),
                    extra.get().as_deref().unwrap_or(""),
                ]))
            })
            .child(props.children),
    )
}

/// Props for `CarouselItem`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselItemProps {
    /// Spoken slide label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Slide content.
    pub children: Prop<Children>,
}

/// One carousel slide.
#[component]
pub fn CarouselItem(props: CarouselItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let orientation = use_context::<CarouselContext>()
        .map_or(CarouselOrientation::Horizontal, |context| {
            context.orientation
        });
    nsh_base::carousel_item()
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(orientation.item())))
        .child(props.children)
}

/// Props for the previous and next controls.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselControlProps {
    /// Spoken control label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Visible content.
    pub children: Prop<Children>,
}

/// Moves to the previous slide.
#[component]
pub fn CarouselPrevious(props: CarouselControlProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::carousel_previous()
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(CONTROL)))
        .child(props.children)
}

/// Moves to the next slide.
#[component]
pub fn CarouselNext(props: CarouselControlProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::carousel_next()
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(CONTROL)))
        .child(props.children)
}

/// Props for `CarouselPagination`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselPaginationProps {
    /// Spoken pagination label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Pagination items.
    pub children: Prop<Children>,
}

/// A row of slide selectors.
#[component]
pub fn CarouselPagination(props: CarouselPaginationProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::carousel_pagination()
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(PAGINATION)))
        .child(props.children)
}

/// Props for `CarouselPaginationItem`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselPaginationItemProps {
    /// Slide index from zero.
    pub index: Prop<u32>,
    /// Spoken selector label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Visible content.
    pub children: Prop<Children>,
}

/// One carousel pagination selector.
#[component]
pub fn CarouselPaginationItem(
    props: CarouselPaginationItemProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    nsh_base::carousel_pagination_item()
        .index(props.index)
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(PAGINATION_ITEM)))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Carousel>()
        .register::<CarouselContent>()
        .register::<CarouselItem>()
        .register::<CarouselPrevious>()
        .register::<CarouselNext>()
        .register::<CarouselPagination>()
        .register::<CarouselPaginationItem>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            VIEWPORT,
            CONTENT_HORIZONTAL,
            CONTENT_VERTICAL,
            ITEM_HORIZONTAL,
            ITEM_VERTICAL,
            CONTROL,
            PAGINATION,
            PAGINATION_ITEM,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
