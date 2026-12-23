//! A composed chat message with avatar, header, content and footer, after
//! shadcn/ui's `message.tsx`.

use std::cell::Cell;
use std::rc::Rc;

use crate::ui::foundation::style::sx;
use nsh_core::prelude::*;

/// What a message knows of the parts inside it, for the classes shadcn
/// writes with `has-*`.
#[derive(Clone, Copy)]
pub(crate) struct MessageContext {
    /// How many [`MessageFooter`]s it holds.
    pub(crate) footers: Counter,
    /// How many ghost bubbles it holds.
    pub(crate) ghosts: Counter,
}

/// A count of parts inside a part, which shadcn's `has-*` variants ask
/// about.
#[derive(Clone, Copy)]
pub(crate) struct Counter(Signal<u32>);

impl Counter {
    pub(crate) fn new() -> Self {
        Counter(signal(0))
    }

    /// At least one part is counted.
    pub(crate) fn any(self) -> bool {
        self.0.get() > 0
    }

    /// Counts the component being made while `on` holds, until it goes.
    pub(crate) fn count_while(self, on: impl Fn() -> bool + 'static) {
        let counted = Rc::new(Cell::new(false));
        {
            let counted = counted.clone();
            effect(move || {
                let on = on();
                if on != counted.get() {
                    counted.set(on);
                    untracked(|| {
                        self.0.update(|n| {
                            if on {
                                *n += 1
                            } else {
                                *n = n.saturating_sub(1)
                            }
                        })
                    });
                }
            });
        }
        cleanup(move || {
            if counted.get() {
                untracked(|| self.0.update(|n| *n = n.saturating_sub(1)));
            }
        });
    }
}

/// Which side a message is on: shadcn's `align`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MessageAlign {
    /// The start (left, right to left: right): the other side's messages.
    #[default]
    Start,
    /// The end: the user's own messages, avatar after the content.
    End,
}

const GROUP: &str = "flex min-w-0 flex-col gap-2";
const MESSAGE: &str = sx![
    "group/message relative flex w-full min-w-0 gap-2",
    mono,
    body,
    "data-align-end:flex-row-reverse",
];
const AVATAR: &str = sx![
    "flex w-fit min-w-8 shrink-0 items-center justify-center self-start overflow-hidden",
    muted_bg
];
const CONTENT: &str = "flex w-full min-w-0 flex-col gap-2 group-data-align-end/message:items-end";
const HEADER: &str = sx![
    "flex max-w-full min-w-0 items-center px-3",
    meta,
    "font-medium",
    muted_ink,
    "group-data-has-ghost/message:px-0",
];
const FOOTER: &str = sx![
    "flex max-w-full min-w-0 items-center px-3",
    meta,
    "font-medium",
    muted_ink,
    "group-data-has-ghost/message:px-0 group-data-align-end/message:justify-end",
];

/// Props for [`MessageGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageGroupProps {
    /// The [`Message`]s, one after the other.
    pub children: Prop<Children>,
}

/// Consecutive messages of one sender, closer together than the turns of
/// a conversation.
#[component]
pub fn MessageGroup(props: MessageGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(GROUP)))
        .child(props.children)
}

/// Props for [`Message`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageProps {
    /// `start` (the other side's) or `end` (the user's own).
    #[prop(default)]
    pub align: Prop<MessageAlign>,
    /// A [`MessageAvatar`] and a [`MessageContent`].
    pub children: Prop<Children>,
}

/// One message of a conversation: an avatar beside its content, on the
/// start or the end side.
#[component]
pub fn Message(props: MessageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context = MessageContext {
        footers: Counter::new(),
        ghosts: Counter::new(),
    };
    provide_context(context);
    view()
        .group_named("message")
        .app_class(Some(SharedString::from(MESSAGE)))
        .project_data("align-end", move || props.align.get() == MessageAlign::End)
        .project_data("has-footer", move || context.footers.any())
        .project_data("has-ghost", move || context.ghosts.any())
        .child(props.children)
}

impl MessageElement {
    /// `.align(MessageAlign::End)`.
    pub fn end(self) -> Self {
        self.align(MessageAlign::End)
    }

    /// `.align(MessageAlign::Start)`.
    pub fn start(self) -> Self {
        self.align(MessageAlign::Start)
    }
}

/// Props for [`MessageAvatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageAvatarProps {
    /// The avatar; empty, it keeps the avatar's width so grouped messages
    /// line up.
    pub children: Prop<Children>,
}

/// The sender's avatar, at the start of the message beside its content.
#[component]
pub fn MessageAvatar(props: MessageAvatarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(AVATAR)))
        .child(props.children)
}

/// Props for [`MessageContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageContentProps {
    /// The message's parts: a header, bubbles, attachments, a footer.
    pub children: Prop<Children>,
}

/// The column of a message's parts, at the message's side.
#[component]
pub fn MessageContent(props: MessageContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(CONTENT)))
        .child(props.children)
}

/// Props for [`MessageHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageHeaderProps {
    /// The text: the sender's name.
    pub text: Prop<Option<SharedString>>,
    /// Content after the text.
    pub children: Prop<Children>,
}

/// A line above a message's bubbles: who sent it.
#[component]
pub fn MessageHeader(props: MessageHeaderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(dynamic(move || {
            props.text.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Props for [`MessageFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageFooterProps {
    /// The text: "Delivered", "Read".
    pub text: Prop<Option<SharedString>>,
    /// Content after the text: actions, a status.
    pub children: Prop<Children>,
}

/// A line under a message's bubbles: its status or its actions.
#[component]
pub fn MessageFooter(props: MessageFooterProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    if let Some(message) = use_context::<MessageContext>() {
        message.footers.count_while(|| true);
    }
    view()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(dynamic(move || {
            props.text.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Message>();
    registry.register::<MessageAvatar>();
    registry.register::<MessageContent>();
    registry.register::<MessageHeader>();
    registry.register::<MessageFooter>();
    registry.register::<MessageGroup>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([GROUP, MESSAGE, AVATAR, CONTENT, HEADER, FOOTER]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
