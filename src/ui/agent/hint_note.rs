//! A non-blocking, dismissible note with numbered choices and a read state.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::kbd::kbd;

const ROOT: &str = "flex w-full min-w-0 flex-col border-l-2 border-l-primary bg-card \
    font-mono text-foreground";
const HEADER: &str = "flex min-w-0 flex-row items-center gap-2 px-3 pt-2.5";
const INFO: &str = "shrink-0 font-mono text-xs font-bold text-foreground";
const TITLE: &str = "min-w-0 flex-1 truncate font-mono text-xs font-bold text-foreground";
const COUNT: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const CLOSE: &str = "flex size-6 shrink-0 cursor-pointer items-center justify-center border-0 \
    bg-transparent font-mono text-xs text-muted-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const BODY_WRAP: &str = "flex min-w-0 flex-col px-3 pt-1.5";
const BODY: &str = "font-mono text-[13px] leading-relaxed text-muted-foreground";
const BODY_TOGGLE: &str = "cursor-pointer border-0 bg-transparent p-0 font-mono text-[11px] \
    font-bold text-primary hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const DETAILS: &str = "ml-3 border-l border-border pb-2 pl-3 font-mono text-[13px] \
    leading-relaxed text-muted-foreground";
const OPTIONS: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-3 py-2.5";
const OPTION: &str = "flex h-7 shrink-0 cursor-pointer flex-row items-center gap-1.5 border px-2 \
    font-mono text-[11px] font-bold focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-40";
const OPTION_PRIMARY: &str = "border-foreground bg-foreground text-background \
    hover:border-primary hover:bg-primary hover:text-primary-foreground";
const OPTION_OUTLINE: &str = "border-border bg-card text-foreground hover:bg-secondary \
    hover:text-foreground";
const OPTION_GHOST: &str = "border-transparent bg-transparent text-muted-foreground \
    hover:border-border hover:bg-secondary hover:text-foreground";
const COLLAPSED: &str = "flex min-h-8 w-full cursor-pointer flex-row items-center gap-2 \
    border-0 bg-transparent px-3 py-2 font-mono text-xs font-bold text-primary \
    hover:bg-secondary hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const READ_ACTION: &str = "cursor-pointer border-0 bg-transparent p-0 font-mono text-[11px] \
    font-bold text-muted-foreground hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";

const MAX_BODY_CHARS: usize = 96;

/// The treatment of a [`HintOption`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum HintOptionKind {
    /// The primary action, drawn on ink.
    Primary,
    /// A bordered secondary action.
    #[default]
    Outline,
    /// A quiet text action.
    Ghost,
    /// Toggles an inline detail paragraph.
    Details,
    /// Marks the note read and collapses it.
    Read,
}

/// One numbered choice in a [`HintNote`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct HintOption {
    /// Stable identifier reported by the choice event.
    pub id: SharedString,
    /// Visible action label.
    pub label: SharedString,
    /// Visual treatment and behavior.
    #[prop(default)]
    pub kind: HintOptionKind,
    /// Detail text toggled by a `Details` choice.
    #[prop(skip_none)]
    pub details: Option<SharedString>,
}

impl HintOption {
    /// A plain outlined choice.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: HintOptionKind::Outline,
            details: None,
        }
    }

    /// Sets the choice treatment.
    pub fn kind(mut self, kind: HintOptionKind) -> Self {
        self.kind = kind;
        self
    }

    /// Adds inline details for a `Details` choice.
    pub fn details(mut self, details: impl Into<SharedString>) -> Self {
        self.details = Some(details.into());
        self
    }
}

/// Props for [`HintNote`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HintNoteProps {
    /// Title line.
    pub title: Prop<Option<SharedString>>,
    /// Supporting copy.
    pub body: Prop<Option<SharedString>>,
    /// Numbered choices, up to nine.
    #[prop(default)]
    pub options: Prop<Vec<HintOption>>,
    /// Controlled read state.
    #[prop(default)]
    pub read: Prop<bool>,
}

/// Events emitted by [`HintNote`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HintNoteEvent {
    /// A choice was activated.
    #[args(id)]
    Choose(SharedString),
    /// The note was dismissed or Escape was pressed.
    Dismiss,
}

fn option_class(kind: HintOptionKind) -> &'static str {
    match kind {
        HintOptionKind::Primary => OPTION_PRIMARY,
        HintOptionKind::Outline | HintOptionKind::Details => OPTION_OUTLINE,
        HintOptionKind::Ghost | HintOptionKind::Read => OPTION_GHOST,
    }
}

/// A compact note with numbered options, inline details and a read collapse.
#[component]
pub fn HintNote(props: HintNoteProps, cx: Scope<HintNoteEvent>) -> impl IntoElement {
    let own_read = signal(false);
    let read = computed(move || props.read.get() || own_read.get());
    let dismissed = signal(false);
    let show_read = signal(false);
    let body_expanded = signal(false);
    let details_open = signal(false);
    let collapsed_ref = element_ref();
    let collapse_ref = element_ref();
    let was_expanded = stored(false);
    effect(move || {
        let expanded = show_read.get();
        let previous = was_expanded.replace(expanded);
        if expanded && !previous {
            nsh_core::element::after_render(move || collapse_ref.focus());
        } else if !expanded && previous {
            nsh_core::element::after_render(move || collapsed_ref.focus());
        }
    });
    let initial_read_label = props
        .options
        .get_untracked()
        .iter()
        .find(|option| option.kind == HintOptionKind::Read)
        .map(|option| option.label.clone())
        .unwrap_or_else(|| SharedString::from("Understood"));
    let read_label = signal(initial_read_label);
    let choose = Rc::new(move |option: HintOption| {
        match option.kind {
            HintOptionKind::Details => {
                untracked(|| details_open.update(|open| *open = !*open));
            }
            HintOptionKind::Read => {
                untracked(|| {
                    own_read.set(true);
                    show_read.set(false);
                    read_label.set(option.label.clone());
                });
            }
            HintOptionKind::Primary | HintOptionKind::Outline | HintOptionKind::Ghost => {}
        }
        cx.emit(HintNoteEvent::Choose(option.id));
    });
    let choose_for_keys = choose.clone();
    let dismiss = move || {
        untracked(|| dismissed.set(true));
        cx.emit(HintNoteEvent::Dismiss);
    };
    view()
        .role(AccessibilityRole::Status)
        .app_class(Some(SharedString::from(ROOT)))
        .style_when(move || dismissed.get(), |style| style.hidden())
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            if event.key.as_str() == "Escape" {
                dismiss();
                return;
            }
            if let Ok(digit) = event.key.as_str().parse::<usize>()
                && digit > 0
                && let Some(option) = props.options.get_untracked().into_iter().nth(digit - 1)
            {
                choose_for_keys(option);
            }
        })
        .child(dynamic(move || {
            if dismissed.get() {
                return None;
            }
            if read.get() && !show_read.get() {
                let label = read_label.get();
                return Some(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(format!("Read hint: {label}. Show again"))
                        .focusable(true)
                        .app_class(Some(SharedString::from(COLLAPSED)))
                        .element_ref(&collapsed_ref)
                        .on_press(move |_: &()| untracked(|| show_read.set(true)))
                        .child(text(format!("[OK] {label}")))
                        .into_element(),
                );
            }
            let options = props.options.get();
            let title = props
                .title
                .get()
                .unwrap_or_else(|| SharedString::from("Hint"));
            let body = props.body.get();
            let expanded = body_expanded.get();
            let (shown_body, can_expand) = match body.as_ref() {
                Some(value) if value.chars().count() > MAX_BODY_CHARS && !expanded => {
                    let shortened: String = value.chars().take(MAX_BODY_CHARS).collect();
                    (Some(SharedString::from(format!("{shortened}…"))), true)
                }
                Some(value) => (Some(value.clone()), value.chars().count() > MAX_BODY_CHARS),
                None => (None, false),
            };
            let mut header = view()
                .app_class(Some(SharedString::from(HEADER)))
                .child(
                    view()
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(INFO)))
                        .child(text("[i]")),
                )
                .child(text(title).app_class(Some(SharedString::from(TITLE))))
                .child(text("1/1").app_class(Some(SharedString::from(COUNT))));
            if read.get() {
                header = header.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Collapse read hint")
                        .focusable(true)
                        .app_class(Some(SharedString::from(READ_ACTION)))
                        .element_ref(&collapse_ref)
                        .on_press(move |_: &()| untracked(|| show_read.set(false)))
                        .child(text("Collapse")),
                );
            }
            header = header.child(
                view()
                    .role(AccessibilityRole::Button)
                    .label("Dismiss hint")
                    .focusable(true)
                    .app_class(Some(SharedString::from(CLOSE)))
                    .on_press(move |_: &()| dismiss())
                    .child(text("×")),
            );
            let mut content = view().flex_col().child(header);
            if let Some(body) = shown_body {
                let mut body_view = view()
                    .app_class(Some(SharedString::from(BODY_WRAP)))
                    .child(text(body).app_class(Some(SharedString::from(BODY))));
                if can_expand {
                    let toggle_label = if expanded { "Show less" } else { "Show more" };
                    body_view = body_view.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(toggle_label)
                            .focusable(true)
                            .app_class(Some(SharedString::from(BODY_TOGGLE)))
                            .on_press(move |_: &()| {
                                untracked(|| body_expanded.update(|open| *open = !*open))
                            })
                            .child(text(toggle_label)),
                    );
                }
                content = content.child(body_view);
            }
            if details_open.get()
                && let Some(details) = options
                    .iter()
                    .find(|option| option.kind == HintOptionKind::Details)
                    .and_then(|option| option.details.clone())
            {
                content = content.child(text(details).app_class(Some(SharedString::from(DETAILS))));
            }
            if !options.is_empty() {
                let mut row = view().app_class(Some(SharedString::from(OPTIONS)));
                for (index, option) in options.into_iter().take(9).enumerate() {
                    let id = option.id.clone();
                    let option_for_press = option.clone();
                    let choose = choose.clone();
                    let open_details = option.kind == HintOptionKind::Details;
                    row = row.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(option.label.clone())
                            .focusable(true)
                            .accessibility_state(move || AccessibilityState {
                                expanded: open_details.then(|| details_open.get()),
                                ..AccessibilityState::default()
                            })
                            .app_class(Some(cn([OPTION, option_class(option.kind)])))
                            .on_press(move |_: &()| choose(option_for_press.clone()))
                            .child(kbd().label(Some(SharedString::from(format!("{}", index + 1)))))
                            .child(text(option.label.clone())),
                    );
                    let _ = id;
                }
                content = content.child(row);
            }
            Some(content.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<HintNote>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            HEADER,
            INFO,
            TITLE,
            COUNT,
            CLOSE,
            BODY_WRAP,
            BODY,
            BODY_TOGGLE,
            DETAILS,
            OPTIONS,
            OPTION,
            OPTION_PRIMARY,
            OPTION_OUTLINE,
            OPTION_GHOST,
            COLLAPSED,
            READ_ACTION,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
