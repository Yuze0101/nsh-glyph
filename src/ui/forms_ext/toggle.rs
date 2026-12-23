//! A square-cornered pressed-state toggle.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::motion::{Glow, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon};
use crate::ui::foundation::style::sx;

const BASE: &str = sx![
    "inline-flex w-fit shrink-0 cursor-pointer select-none items-center justify-center whitespace-nowrap",
    square,
    "border",
    mono,
    "font-bold active:translate-y-px",
    focus_ring,
    disabled_none,
    disabled_line,
    disabled_bg,
    disabled_ink,
    "aria-pressed:border-foreground aria-pressed:bg-foreground aria-pressed:text-background",
];

/// Props for [`Toggle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleProps {
    /// Controlled pressed state.
    pub pressed: Prop<Option<bool>>,
    /// Initial state when uncontrolled.
    #[prop(default)]
    pub default_pressed: Prop<bool>,
    /// A Pixelarticons glyph drawn before the label.
    pub icon: Prop<Option<SharedString>>,
    /// The visible label.
    pub label: Prop<Option<SharedString>>,
    /// Blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken label, when different from the visible label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The visual treatment.
    #[prop(default)]
    pub variant: Prop<ToggleVariant>,
    /// The requested size.
    #[prop(default)]
    pub size: Prop<ToggleSize>,
    /// Content after the label.
    pub children: Prop<Children>,
}

/// The visual treatment of a [`Toggle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToggleVariant {
    /// A quiet dashed control that reads as part of the surface.
    #[default]
    Default,
    /// A bordered control on the page surface.
    Outline,
    /// A joined segment of a segmented control.
    Segmented,
}

impl ToggleVariant {
    fn classes(self) -> &'static str {
        match self {
            ToggleVariant::Default => {
                sx!["border-dashed", line, clear_bg, ink, hover_surface]
            }
            ToggleVariant::Outline => {
                sx![line, card_bg, ink, hover_surface]
            }
            ToggleVariant::Segmented => {
                sx![
                    line,
                    card_bg,
                    ink,
                    hover_well,
                    "aria-pressed:border-foreground aria-pressed:bg-foreground aria-pressed:text-background",
                ]
            }
        }
    }
}

/// The size of a [`Toggle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToggleSize {
    /// 24 points high.
    Xs,
    /// 32 points high.
    Sm,
    /// 36 points high.
    #[default]
    Md,
    /// 40 points high.
    Lg,
}

impl ToggleSize {
    fn classes(self, has_label: bool) -> &'static str {
        match (self, has_label) {
            (ToggleSize::Xs, true) => sx!["h-6 min-w-6 gap-1 px-2", meta],
            (ToggleSize::Xs, false) => sx!["h-6 min-w-6 gap-1 px-1", meta],
            (ToggleSize::Sm, true) => sx!["h-8 min-w-8 gap-1.5 px-2.5", meta],
            (ToggleSize::Sm, false) => sx!["h-8 min-w-8 gap-1.5 px-1.5", meta],
            (ToggleSize::Md, true) => sx!["h-9 min-w-9 gap-2 px-3", body],
            (ToggleSize::Md, false) => sx!["h-9 min-w-9 gap-2 px-2", body],
            (ToggleSize::Lg, true) => sx!["h-10 min-w-10 gap-2 px-4", body],
            (ToggleSize::Lg, false) => sx!["h-10 min-w-10 gap-2 px-2.5", body],
        }
    }

    pub(crate) fn icon_size(self) -> PixelIconSize {
        match self {
            ToggleSize::Xs => PixelIconSize::Xs,
            ToggleSize::Sm | ToggleSize::Md | ToggleSize::Lg => PixelIconSize::Sm,
        }
    }
}

pub(crate) fn toggle_classes(
    variant: ToggleVariant,
    size: ToggleSize,
    has_label: bool,
) -> SharedString {
    cn([BASE, variant.classes(), size.classes(has_label)])
}

/// Events emitted by [`Toggle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleEvent {
    /// The requested next value.
    #[args(pressed)]
    PressedChange(bool),
}

/// A square toggle button with optional Pixelarticons icon and label.
#[component]
pub fn Toggle(props: ToggleProps, cx: Scope<ToggleEvent>) -> impl IntoElement {
    let own = signal(props.default_pressed.get_untracked());
    let shown = computed(move || props.pressed.get().unwrap_or_else(|| own.get()));
    let glow = Glow::new();
    let last = stored(shown.get_untracked());
    effect(move || {
        let now = shown.get();
        if last.replace(now) != now {
            glow.pulse(motion_active(true));
        }
    });
    let label = props.label;
    let icon = props.icon;
    let size = props.size;
    nsh_base::toggle()
        .pressed(move || shown.get())
        .disabled(props.disabled)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| label.get())
                .unwrap_or_default()
        })
        .on_change(move |_: &bool| {
            let next = !shown.get_untracked();
            own.set(next);
            cx.emit(ToggleEvent::PressedChange(next));
        })
        .app_class(move || {
            let base = toggle_classes(props.variant.get(), size.get(), label.get().is_some());
            Some(cn([base.as_ref(), glow.rung().outline()]))
        })
        .child(dynamic(move || {
            icon.get().map(|name| {
                pixel_icon()
                    .name(name)
                    .size(size.get().icon_size())
                    .tone(PixelIconTone::Inherit)
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            label.get().map(|label| text(label).into_element())
        }))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Toggle>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let mut unknown = Vec::new();
        for variant in [
            super::ToggleVariant::Default,
            super::ToggleVariant::Outline,
            super::ToggleVariant::Segmented,
        ] {
            for size in [
                super::ToggleSize::Xs,
                super::ToggleSize::Sm,
                super::ToggleSize::Md,
                super::ToggleSize::Lg,
            ] {
                for has_label in [false, true] {
                    let all = super::toggle_classes(variant, size, has_label);
                    unknown.extend(crate::cn::unknown_classes(all.as_ref()));
                }
            }
        }
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
