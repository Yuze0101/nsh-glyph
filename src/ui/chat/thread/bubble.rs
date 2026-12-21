//! Chat bubbles, after shadcn/ui's `bubble.tsx`.

use nsh_core::prelude::*;

use super::message::MessageContext;
use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;

/// How a bubble looks: shadcn's `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BubbleVariant {
    /// The quiet surface fill: the user's own messages.
    #[default]
    Default,
    /// The secondary fill.
    Secondary,
    /// The muted fill: the other side's messages.
    Muted,
    /// A soft tint of the primary color.
    Tinted,
    /// A border on the background.
    Outline,
    /// No frame and the full width: an assistant's text.
    Ghost,
    /// An error.
    Destructive,
}

/// Which side a bubble is on: shadcn's `align`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BubbleAlign {
    /// The start.
    #[default]
    Start,
    /// The end.
    End,
}

/// Which edge of its bubble the reactions sit on: shadcn's `side`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BubbleReactionsSide {
    /// Over the top edge.
    Top,
    /// Over the bottom edge.
    #[default]
    Bottom,
}

/// Which corner the reactions sit at: shadcn's `align`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BubbleReactionsAlign {
    /// The left corner.
    Start,
    /// The right corner.
    #[default]
    End,
}

const GROUP: &str = "flex min-w-0 flex-col gap-2";
const BUBBLE: &str = "group/bubble relative flex w-fit max-w-[72%] min-w-0 flex-col gap-1 \
    group-data-align-end/message:self-end data-align-end:self-end data-variant-ghost:max-w-full";
const BUBBLE_TERMINAL: &str = "group/bubble relative flex w-fit max-w-full min-w-0 flex-col gap-1 \
    group-data-align-end/message:self-end data-align-end:self-end data-variant-ghost:max-w-full";
const CONTENT: &str = "w-fit max-w-full min-w-0 overflow-hidden rounded-none border \
    border-transparent px-3 py-2 font-mono text-[13px] leading-relaxed \
    group-data-align-end/bubble:self-end";
const CONTENT_PRESSABLE: &str = "cursor-pointer text-left outline-none \
    focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring";
const REACTIONS: &str = "absolute z-10 flex w-fit shrink-0 items-center justify-center gap-1 \
    rounded-none border border-border bg-secondary px-1.5 py-0.5 font-mono text-[13px] \
    text-foreground";

impl BubbleVariant {
    fn bubble_classes(self) -> &'static str {
        match self {
            BubbleVariant::Ghost => "border-none",
            _ => "",
        }
    }

    fn content_classes(self) -> &'static str {
        match self {
            BubbleVariant::Default => "border-border bg-secondary text-foreground",
            BubbleVariant::Secondary => "bg-secondary text-secondary-foreground",
            BubbleVariant::Muted => "bg-muted text-foreground",
            BubbleVariant::Tinted => "bg-accent text-accent-foreground",
            BubbleVariant::Outline => "border-border bg-background",
            BubbleVariant::Ghost => "rounded-none bg-transparent p-0",
            BubbleVariant::Destructive => "border-destructive bg-background text-destructive",
        }
    }

    fn hover_classes(self) -> &'static str {
        match self {
            BubbleVariant::Default | BubbleVariant::Outline | BubbleVariant::Ghost => {
                "hover:bg-muted hover:text-foreground"
            }
            BubbleVariant::Destructive => "hover:bg-muted hover:text-destructive",
            BubbleVariant::Secondary | BubbleVariant::Muted | BubbleVariant::Tinted => "",
        }
    }
}

fn content_classes(variant: Option<BubbleVariant>, pressable: bool) -> SharedString {
    let variant_classes = variant
        .map(BubbleVariant::content_classes)
        .unwrap_or_default();
    let (pressable_classes, hover) = match (pressable, variant) {
        (true, Some(v)) => (CONTENT_PRESSABLE, v.hover_classes()),
        (true, None) => (CONTENT_PRESSABLE, ""),
        (false, _) => ("", ""),
    };
    cn([CONTENT, pressable_classes, variant_classes, hover])
}

fn reactions_classes(
    side: BubbleReactionsSide,
    align: BubbleReactionsAlign,
    has_button: bool,
) -> SharedString {
    cn([
        REACTIONS,
        if has_button { "p-0" } else { "" },
        match side {
            BubbleReactionsSide::Top => "-top-3",
            BubbleReactionsSide::Bottom => "-bottom-3",
        },
        match align {
            BubbleReactionsAlign::Start => "left-3",
            BubbleReactionsAlign::End => "right-3",
        },
    ])
}

#[derive(Clone, Copy)]
struct BubbleContext {
    variant: Prop<BubbleVariant>,
}

/// Props for [`BubbleGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BubbleGroupProps {
    /// The [`Bubble`]s, one under the other.
    pub children: Prop<Children>,
}

/// Bubbles sent one after the other, closer together.
#[component]
pub fn BubbleGroup(props: BubbleGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(GROUP)))
        .child(props.children)
}

/// Props for [`Bubble`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BubbleProps {
    /// `default`, `secondary`, `muted`, `tinted`, `outline`, `ghost` or
    /// `destructive`.
    #[prop(default)]
    pub variant: Prop<BubbleVariant>,
    /// `start` or `end`; in a [`super::Message::Message`] aligned to the
    /// end, it goes to the end either way.
    #[prop(default)]
    pub align: Prop<BubbleAlign>,
    /// A [`BubbleContent`], and [`BubbleReactions`] over its edge.
    pub children: Prop<Children>,
}

/// A chat bubble: at most 72% of the width on desktop (a ghost bubble all
/// of it), full conversation width in the terminal so text wraps without
/// clipping; its look comes from its `variant`.
#[component]
pub fn Bubble(props: BubbleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(BubbleContext {
        variant: props.variant,
    });
    if let Some(message) = use_context::<MessageContext>() {
        message
            .ghosts
            .count_while(move || props.variant.get() == BubbleVariant::Ghost);
    }
    view()
        .group_named("bubble")
        .app_class(move || {
            let base = if !Dialect::current().has_pixel() {
                BUBBLE_TERMINAL
            } else {
                BUBBLE
            };
            Some(cn([base, props.variant.get().bubble_classes()]))
        })
        .project_data("align-end", move || props.align.get() == BubbleAlign::End)
        .project_data("variant-ghost", move || {
            props.variant.get() == BubbleVariant::Ghost
        })
        .child(props.children)
}

/// Props for [`BubbleContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BubbleContentProps {
    /// The message's text.
    pub text: Prop<Option<SharedString>>,
    /// Takes presses, as shadcn's `asChild` content that is a `<button>`.
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// What screen readers say for a pressable content, in place of its
    /// text.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Content after the text: rich text, markdown, a code block.
    pub children: Prop<Children>,
}

/// Events emitted by [`BubbleContent`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BubbleContentEvent {
    /// A pressable content was pressed.
    Press,
}

/// What a bubble shows: its text on the variant's fill.
#[component]
pub fn BubbleContent(props: BubbleContentProps, cx: Scope<BubbleContentEvent>) -> impl IntoElement {
    let variant = use_context::<BubbleContext>().map(|b| b.variant);
    let label = props.text;
    let pressable = props.pressable.get_untracked();
    let content = view()
        .app_class(move || Some(content_classes(variant.map(|v| v.get()), pressable)))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children);
    if !pressable {
        return content;
    }
    content
        .role(AccessibilityRole::Button)
        .optional_label(move || props.accessibility_label.get().or_else(|| label.get()))
        .on_press(move || cx.emit(BubbleContentEvent::Press))
}

/// Props for [`BubbleReactions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BubbleReactionsProps {
    /// `top` or `bottom`: the edge of the bubble it sits over.
    #[prop(default)]
    pub side: Prop<BubbleReactionsSide>,
    /// `start` (left) or `end` (right): the corner.
    #[prop(default)]
    pub align: Prop<BubbleReactionsAlign>,
    /// It holds a button (shadcn's `has-[button]:p-0`): no padding.
    #[prop(default)]
    pub has_button: Prop<bool>,
    /// What screen readers say: "Reactions: thumbs up".
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The reactions: emoji, a count, a button.
    pub children: Prop<Children>,
}

/// Reactions in a pill over the edge of their bubble.
#[component]
pub fn BubbleReactions(props: BubbleReactionsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(move || {
            Some(reactions_classes(
                props.side.get(),
                props.align.get(),
                props.has_button.get(),
            ))
        })
        .optional_label(move || props.accessibility_label.get())
        .role(move || {
            if props.accessibility_label.get().is_some() {
                AccessibilityRole::Image
            } else {
                AccessibilityRole::None
            }
        })
        .child(props.children)
}

impl BubbleElement {
    /// `.variant(BubbleVariant::Secondary)`.
    pub fn secondary(self) -> Self {
        self.variant(BubbleVariant::Secondary)
    }

    /// `.variant(BubbleVariant::Muted)`.
    pub fn muted(self) -> Self {
        self.variant(BubbleVariant::Muted)
    }

    /// `.variant(BubbleVariant::Tinted)`.
    pub fn tinted(self) -> Self {
        self.variant(BubbleVariant::Tinted)
    }

    /// `.variant(BubbleVariant::Outline)`.
    pub fn outline(self) -> Self {
        self.variant(BubbleVariant::Outline)
    }

    /// `.variant(BubbleVariant::Ghost)`.
    pub fn ghost(self) -> Self {
        self.variant(BubbleVariant::Ghost)
    }

    /// `.variant(BubbleVariant::Destructive)`.
    pub fn destructive(self) -> Self {
        self.variant(BubbleVariant::Destructive)
    }

    /// `.align(BubbleAlign::End)`.
    pub fn end(self) -> Self {
        self.align(BubbleAlign::End)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Bubble>();
    registry.register::<BubbleContent>();
    registry.register::<BubbleGroup>();
    registry.register::<BubbleReactions>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = vec![cn([
            GROUP,
            BUBBLE,
            BUBBLE_TERMINAL,
            CONTENT,
            CONTENT_PRESSABLE,
            REACTIONS,
        ])];
        for variant in [
            BubbleVariant::Default,
            BubbleVariant::Secondary,
            BubbleVariant::Muted,
            BubbleVariant::Tinted,
            BubbleVariant::Outline,
            BubbleVariant::Ghost,
            BubbleVariant::Destructive,
        ] {
            all.push(SharedString::from(variant.bubble_classes()));
            all.push(SharedString::from(variant.content_classes()));
            all.push(SharedString::from(variant.hover_classes()));
        }
        for side in [BubbleReactionsSide::Top, BubbleReactionsSide::Bottom] {
            for align in [BubbleReactionsAlign::Start, BubbleReactionsAlign::End] {
                for button in [false, true] {
                    all.push(reactions_classes(side, align, button));
                }
            }
        }
        for classes in all {
            let unknown = crate::cn::unknown_classes(classes.as_ref());
            assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
        }
    }
}
