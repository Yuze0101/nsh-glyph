//! A hard-edged content card.

use crate::ui::foundation::style::sx;
use nsh_core::prelude::*;

const BASE: &str = sx![
    "flex flex-col overflow-hidden",
    square,
    "border",
    line,
    card_bg,
    mono,
    card_ink
];
const HEADER: &str = sx!["flex flex-col gap-1 border-b", line, card_bg, "px-5 py-4"];
const HEADER_TEXT: &str = "flex min-w-0 flex-col gap-1";
const PARTS_HEADER: &str = sx![
    "flex flex-row items-start gap-3 border-b",
    line,
    card_bg,
    "px-5 py-4"
];
const EYEBROW: &str = sx![mono, meta, "font-medium", muted_ink];
const TITLE: &str = "text-base font-semibold leading-none";
const DESCRIPTION: &str = sx![body, "leading-relaxed", muted_ink];
const ACTION: &str = "ml-auto shrink-0";
const CONTENT: &str = "flex flex-col gap-3 p-5";
const FOOTER: &str = sx![
    "flex flex-wrap items-center gap-2 border-t",
    line,
    "px-5 py-3"
];

/// Props for [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// A short label above the title.
    pub eyebrow: Prop<Option<SharedString>>,
    /// The card title.
    pub title: Prop<Option<SharedString>>,
    /// The card content.
    pub children: Prop<Children>,
}

/// Props for [`CardHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardHeaderProps {
    /// Content aligned at the header's trailing edge.
    pub action: Prop<Option<Slot>>,
    /// The header's content.
    pub children: Prop<Children>,
}

/// Props for content-only card parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardPartProps {
    /// The part's content.
    pub children: Prop<Children>,
}

/// Props for [`CardTitle`] and [`CardDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardTextProps {
    /// The text.
    pub text: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// A square, two-point bordered content surface with optional terminal header.
#[component]
pub fn Card(props: CardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let eyebrow = props.eyebrow;
    let title = props.title;
    view()
        .app_class(Some(SharedString::from(BASE)))
        .child(dynamic(move || {
            let eyebrow = eyebrow.get();
            let title = title.get();
            if eyebrow.is_none() && title.is_none() {
                return None;
            }
            Some(
                view()
                    .app_class(Some(SharedString::from(HEADER)))
                    .child(
                        view()
                            .app_class(Some(SharedString::from(HEADER_TEXT)))
                            .child(dynamic(move || {
                                eyebrow.as_ref().map(|label| {
                                    text(label.clone())
                                        .app_class(Some(SharedString::from(EYEBROW)))
                                        .into_element()
                                })
                            }))
                            .child(dynamic(move || {
                                title.as_ref().map(|label| {
                                    text(label.clone())
                                        .app_class(Some(SharedString::from(TITLE)))
                                        .into_element()
                                })
                            })),
                    )
                    .into_element(),
            )
        }))
        .child(
            view()
                .app_class(Some(SharedString::from("p-5")))
                .child(props.children),
        )
}

/// A card's header row, with an optional trailing action.
#[component]
pub fn CardHeader(props: CardHeaderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let action = props.action;
    view()
        .app_class(Some(SharedString::from(PARTS_HEADER)))
        .child(view().flex_col().flex_1().child(props.children))
        .child(action.place(|slot| slot))
}

/// A card title.
#[component]
pub fn CardTitle(props: CardTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.text;
    view()
        .app_class(Some(SharedString::from(TITLE)))
        .child(dynamic(move || {
            title.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Muted text under a card title.
#[component]
pub fn CardDescription(props: CardTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let description = props.text;
    view()
        .app_class(Some(SharedString::from(DESCRIPTION)))
        .child(dynamic(move || {
            description.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// A trailing action inside a card header.
#[component]
pub fn CardAction(props: CardPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(ACTION)))
        .child(props.children)
}

/// A card's body.
#[component]
pub fn CardContent(props: CardPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(CONTENT)))
        .child(props.children)
}

/// A card's action row.
#[component]
pub fn CardFooter(props: CardPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Card>();
    registry.register::<CardHeader>();
    registry.register::<CardTitle>();
    registry.register::<CardDescription>();
    registry.register::<CardAction>();
    registry.register::<CardContent>();
    registry.register::<CardFooter>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{} {} {} {} {} {} {} {} {} {}",
            super::BASE,
            super::HEADER,
            super::HEADER_TEXT,
            super::PARTS_HEADER,
            super::EYEBROW,
            super::TITLE,
            super::DESCRIPTION,
            super::ACTION,
            super::CONTENT,
            super::FOOTER
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn inner_dividers_are_one_point_of_muted_ink() {
        for part in [super::HEADER, super::PARTS_HEADER, super::FOOTER] {
            assert!(
                part.contains("border-b border-border") || part.contains("border-t border-border"),
                "an inner divider is one point of muted ink: {part}"
            );
        }
        assert!(super::BASE.contains("border border-border"));
    }
}
