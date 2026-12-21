//! A square-cornered button with dot-pixel spacing and optional ASCII chrome.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::actions::button_group::{ButtonGroupContext, joined_classes};
use crate::ui::display::SpinnerSize;
use crate::ui::foundation::motion::{Glow, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone};

const BASE: &str = "inline-flex select-none items-center justify-center gap-2 \
    whitespace-nowrap rounded-none border font-mono text-[13px] font-semibold \
    active:translate-y-px \
    focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none \
    disabled:border-border disabled:bg-muted disabled:text-muted-foreground";
const TRUNCATE_LABEL: &str = "min-w-0 shrink truncate text-left";

/// The visual treatment of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ButtonVariant {
    /// Inverted fill, the strongest action.
    #[default]
    Default,
    /// A bordered button on the page background.
    Outline,
    /// A dashed quiet frame, inverted on hover.
    Ghost,
    /// A destructive action.
    Destructive,
    /// A quieter fill.
    Secondary,
    /// Inline link styling.
    Link,
    /// Text-only ASCII chrome: `> LABEL_`.
    Ascii,
}

impl ButtonVariant {
    fn classes(self) -> &'static str {
        match self {
            ButtonVariant::Default => {
                "border-foreground bg-foreground text-background \
                 hover:border-primary hover:bg-primary hover:text-primary-foreground"
            }
            ButtonVariant::Outline => {
                "border-border bg-card text-foreground \
                 hover:border-foreground hover:bg-secondary hover:text-foreground"
            }
            ButtonVariant::Ghost => {
                "border-dashed border-border bg-transparent text-foreground \
                 hover:border-foreground hover:bg-secondary hover:text-foreground"
            }
            ButtonVariant::Destructive => {
                "border-destructive bg-destructive text-background \
                 hover:border-destructive hover:bg-card hover:text-destructive"
            }
            ButtonVariant::Secondary => {
                "border-border bg-secondary text-secondary-foreground \
                 hover:border-foreground hover:bg-card hover:text-foreground"
            }
            ButtonVariant::Link => {
                "border-transparent bg-transparent px-0 text-accent-foreground underline \
                 underline-offset-4 hover:text-foreground"
            }
            ButtonVariant::Ascii => {
                "border-transparent bg-transparent px-0 text-foreground \
                 hover:text-accent-foreground"
            }
        }
    }
}

/// The size of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ButtonSize {
    /// 36 points high.
    #[default]
    Default,
    /// 24 points high, extra small text.
    Xs,
    /// 32 points high.
    Sm,
    /// 40 points high.
    Lg,
    /// A 36-point square, for an icon alone.
    Icon,
    /// A 24-point square.
    #[prop(rename = "icon-xs")]
    IconXs,
    /// A 32-point square.
    #[prop(rename = "icon-sm")]
    IconSm,
    /// A 40-point square.
    #[prop(rename = "icon-lg")]
    IconLg,
}

impl ButtonSize {
    fn classes(self, has_icon: bool) -> &'static str {
        match (self, has_icon) {
            (ButtonSize::Default, false) => "h-9 px-4 py-2",
            (ButtonSize::Default, true) => "h-9 px-3 py-2",
            (ButtonSize::Xs, false) => "h-6 gap-1 px-2 text-[11px]",
            (ButtonSize::Xs, true) => "h-6 gap-1 px-1.5 text-[11px]",
            (ButtonSize::Sm, false) => "h-8 gap-1.5 px-3",
            (ButtonSize::Sm, true) => "h-8 gap-1.5 px-2.5",
            (ButtonSize::Lg, false) => "h-10 px-6",
            (ButtonSize::Lg, true) => "h-10 px-4",
            (ButtonSize::Icon, _) => "size-9",
            (ButtonSize::IconXs, _) => "size-6",
            (ButtonSize::IconSm, _) => "size-8",
            (ButtonSize::IconLg, _) => "size-10",
        }
    }

    fn pixel_size(self) -> PixelIconSize {
        match self {
            ButtonSize::Xs | ButtonSize::IconXs => PixelIconSize::Xs,
            _ => PixelIconSize::Sm,
        }
    }
}

fn button_classes(
    variant: ButtonVariant,
    size: ButtonSize,
    has_icon: bool,
    truncate: bool,
) -> SharedString {
    cn([
        BASE,
        if truncate {
            "min-w-0 shrink"
        } else {
            "shrink-0"
        },
        size.classes(has_icon),
        variant.classes(),
    ])
}

fn rendered_label(label: Option<SharedString>, variant: ButtonVariant) -> Option<SharedString> {
    let label = label?;
    Some(SharedString::from(match variant {
        ButtonVariant::Ascii => format!("> {label}_"),
        _ => label.to_string(),
    }))
}

/// Props for [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// The visible label.
    pub label: Prop<Option<SharedString>>,
    /// The visual treatment.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// The control size.
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Pixelarticons icon name drawn before the label.
    pub icon: Prop<Option<SharedString>>,
    /// Blocks presses and applies the muted disabled surface.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Marks the action as running, blocks presses, and shows the spinner
    /// before the label.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Overrides the spoken label when the visible text is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// What activating it does, for screen readers.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// Additional content drawn before the label.
    pub leading: Prop<Option<Slot>>,
    /// What it opens is open.
    #[prop(default)]
    pub expanded: Prop<bool>,
    /// It opens a popup the app shows itself.
    #[prop(default)]
    pub has_popup: Prop<bool>,
    /// How far outside its bounds presses still count.
    #[prop(default)]
    pub hit_slop: Prop<EdgeInsets>,
    /// Truncates the label when the button is narrower than its text,
    /// keeping the size's padding.
    #[prop(default)]
    pub truncate: Prop<bool>,
    /// Additional content after the label.
    pub children: Prop<Children>,
}

/// Events emitted by [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// The button was pressed.
    Press,
}

/// A dot-pixel button. Use `Ascii` for text-chrome actions such as `> RUN_`.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let label = props.label;
    let icon = props.icon;
    let leading = props.leading;
    let group = use_context::<ButtonGroupContext>();
    let glow = Glow::new();
    view()
        .role(AccessibilityRole::Button)
        .disabled(move || props.disabled.get() || props.loading.get())
        .cursor_pointer()
        .app_class(move || {
            let has_icon = icon.get().is_some() || leading.get().is_some() || props.loading.get();
            let classes = button_classes(
                props.variant.get(),
                props.size.get(),
                has_icon,
                props.truncate.get(),
            );
            Some(cn([
                classes.as_ref(),
                group.map_or("", |group| joined_classes(group.orientation.get())),
                glow.rung().outline(),
            ]))
        })
        .accessibility_state(move || AccessibilityState {
            busy: props.loading.get(),
            expanded: if props.expanded.get() || props.has_popup.get() {
                Some(props.expanded.get())
            } else {
                None
            },
            has_popup: props.has_popup.get(),
            ..AccessibilityState::default()
        })
        .optional_hint(props.accessibility_hint)
        .hit_slop(props.hit_slop)
        .label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| label.get())
                .unwrap_or_else(|| {
                    if props.loading.get() {
                        SharedString::from("Loading")
                    } else {
                        SharedString::default()
                    }
                })
        })
        .on_press(move || {
            glow.pulse(motion_active(true));
            cx.emit(ButtonEvent::Press);
        })
        .child(dynamic(move || {
            if props.loading.get() {
                return None;
            }
            icon.get().map(|name| {
                crate::ui::foundation::pixel_icon::pixel_icon()
                    .name(name)
                    .size(props.size.get().pixel_size())
                    .tone(PixelIconTone::Inherit)
                    .into_element()
            })
        }))
        .child(leading.place(|content| content))
        .child(dynamic(move || {
            let loading = props.loading.get();
            let variant = props.variant.get();
            let content = label.get();
            if loading {
                let spinner = crate::ui::display::spinner().size(SpinnerSize::Sm);
                return Some(if variant == ButtonVariant::Ascii {
                    let mut row = view()
                        .min_w_0()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(text(">"))
                        .child(spinner);
                    if let Some(value) = content {
                        let mut label = text(format!("{value}_"));
                        if props.truncate.get() {
                            label = label.app_class(Some(SharedString::from(TRUNCATE_LABEL)));
                        }
                        row = row.child(label);
                    }
                    row.into_element()
                } else {
                    let mut row = view()
                        .min_w_0()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(spinner);
                    if let Some(value) = content {
                        let mut label = text(value);
                        if props.truncate.get() {
                            label = label.app_class(Some(SharedString::from(TRUNCATE_LABEL)));
                        }
                        row = row.child(label);
                    }
                    row.into_element()
                });
            }
            rendered_label(content, variant).map(|value| {
                let label = text(value);
                if props.truncate.get() {
                    label
                        .app_class(Some(SharedString::from(TRUNCATE_LABEL)))
                        .into_element()
                } else {
                    label.into_element()
                }
            })
        }))
        .child(props.children)
}

impl ButtonElement {
    /// `.variant(ButtonVariant::Outline)`.
    pub fn outline(self) -> Self {
        self.variant(ButtonVariant::Outline)
    }

    /// `.variant(ButtonVariant::Ghost)`.
    pub fn ghost(self) -> Self {
        self.variant(ButtonVariant::Ghost)
    }

    /// `.variant(ButtonVariant::Destructive)`.
    pub fn destructive(self) -> Self {
        self.variant(ButtonVariant::Destructive)
    }

    /// `.variant(ButtonVariant::Secondary)`.
    pub fn secondary(self) -> Self {
        self.variant(ButtonVariant::Secondary)
    }

    /// `.variant(ButtonVariant::Link)`.
    pub fn link(self) -> Self {
        self.variant(ButtonVariant::Link)
    }

    /// `.variant(ButtonVariant::Ascii)`.
    pub fn ascii(self) -> Self {
        self.variant(ButtonVariant::Ascii)
    }

    /// `.size(ButtonSize::Xs)`.
    pub fn xs(self) -> Self {
        self.size(ButtonSize::Xs)
    }

    /// `.size(ButtonSize::Sm)`.
    pub fn sm(self) -> Self {
        self.size(ButtonSize::Sm)
    }

    /// `.size(ButtonSize::Lg)`.
    pub fn lg(self) -> Self {
        self.size(ButtonSize::Lg)
    }

    /// `.size(ButtonSize::Icon)`.
    pub fn size_icon(self) -> Self {
        self.size(ButtonSize::Icon)
    }
}

#[cfg(test)]
pub(crate) fn register(registry: &mut nsh_core::element::Registry) {
    registry.register::<Button>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let variants = [
            ButtonVariant::Default,
            ButtonVariant::Outline,
            ButtonVariant::Ghost,
            ButtonVariant::Destructive,
            ButtonVariant::Secondary,
            ButtonVariant::Link,
            ButtonVariant::Ascii,
        ];
        let sizes = [
            ButtonSize::Default,
            ButtonSize::Xs,
            ButtonSize::Sm,
            ButtonSize::Lg,
            ButtonSize::Icon,
            ButtonSize::IconXs,
            ButtonSize::IconSm,
            ButtonSize::IconLg,
        ];
        let mut unknown: Vec<String> = variants
            .into_iter()
            .flat_map(|variant| {
                sizes
                    .into_iter()
                    .flat_map(|size| [(size, false), (size, true)])
                    .flat_map(move |(size, has_icon)| {
                        [false, true]
                            .map(move |truncate| button_classes(variant, size, has_icon, truncate))
                    })
            })
            .flat_map(|classes| crate::cn::unknown_classes(classes.as_ref()))
            .collect();
        unknown.extend(crate::cn::unknown_classes(TRUNCATE_LABEL));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn ghost_rests_on_a_dashed_quiet_frame() {
        let ghost = button_classes(ButtonVariant::Ghost, ButtonSize::Default, false, false);
        let classes = ghost.as_ref();
        for required in [
            "border-dashed",
            "border-border",
            "bg-transparent",
            "text-foreground",
            "hover:border-foreground",
            "hover:bg-secondary",
        ] {
            assert!(
                classes.split_whitespace().any(|class| class == required),
                "a ghost button keeps {required}: {classes}"
            );
        }
    }

    #[test]
    fn ascii_chrome_wraps_the_visible_label() {
        assert_eq!(
            rendered_label(Some(SharedString::from("Save")), ButtonVariant::Default).as_deref(),
            Some("Save")
        );
        assert_eq!(
            rendered_label(Some(SharedString::from("Run")), ButtonVariant::Ascii).as_deref(),
            Some("> Run_")
        );
        assert_eq!(rendered_label(None, ButtonVariant::Default), None);
    }
}
