//! A square number field on `nsh/base`'s spin-button behavior.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Glow, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex h-9 w-full min-w-0 items-center rounded-none border border-input \
    bg-card font-mono text-foreground focus-within:border-ring focus-within:ring-2 \
    focus-within:ring-ring disabled:border-border disabled:bg-muted \
    disabled:text-muted-foreground";
const INPUT: &str = "h-full min-w-0 flex-1 rounded-none border-0 bg-transparent px-2 text-center \
    font-mono text-[13px] text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:ring-0 disabled:text-muted-foreground";
const BUTTON: &str = "flex h-full w-8 shrink-0 items-center justify-center rounded-none border-0 \
    bg-transparent px-0 font-mono text-[13px] font-bold text-foreground hover:bg-secondary \
    hover:text-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring disabled:pointer-events-none disabled:bg-muted \
    disabled:text-muted-foreground";
const CONTROLS: &str = "flex h-full shrink-0 flex-row items-stretch border-l border-border";

/// Props for [`NumberInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberInputProps {
    /// Controlled number, or none for an empty field.
    pub value: Prop<Option<f64>>,
    /// Initial number when uncontrolled.
    pub default_value: Prop<Option<f64>>,
    /// Smallest allowed value.
    pub min: Prop<Option<f64>>,
    /// Largest allowed value.
    pub max: Prop<Option<f64>>,
    /// Amount one step changes the value.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Allows copying but not editing or stepping.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Shown while the field is empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Spoken field name when no visible label is associated.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Places both step buttons to the right of the field.
    #[prop(default)]
    pub controls_right: Prop<bool>,
}

/// Events emitted by [`NumberInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberInputEvent {
    /// The number changed, or became empty.
    #[args(value)]
    Change(Option<f64>),
    /// The field was submitted with this number.
    #[args(value)]
    Submit(Option<f64>),
    /// The field took keyboard focus.
    Focus,
    /// The field lost keyboard focus.
    Blur,
}

/// A square number field with ASCII decrement and increment buttons.
#[component]
pub fn NumberInput(props: NumberInputProps, cx: Scope<NumberInputEvent>) -> impl IntoElement {
    let controls_right = props.controls_right;
    let glow = Glow::new();
    let terminal = !Dialect::current().has_pixel();
    let decrement = if terminal {
        text("−").into_element()
    } else {
        pixel_icon_inline("minus", PixelIconSize::Sm, PixelIconTone::Inherit)
    };
    let increment = if terminal {
        text("+").into_element()
    } else {
        pixel_icon_inline("plus", PixelIconSize::Sm, PixelIconTone::Inherit)
    };
    nsh_base::number_input()
        .value(props.value)
        .default_value(props.default_value)
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .disabled(props.disabled)
        .readonly(move || props.readonly.get() || props.disabled.get())
        .placeholder(props.placeholder)
        .accessibility_label(props.accessibility_label)
        .controls_right(props.controls_right)
        .app_class(move || Some(cn([ROOT, glow.rung().outline()])))
        .input_class(Some(cn([INPUT])))
        .decrement_button_class(Some(cn([BUTTON])))
        .increment_button_class(Some(cn([BUTTON])))
        .controls_class(move || controls_right.get().then(|| cn([CONTROLS])))
        .decrement_button(decrement)
        .increment_button(increment)
        .on_change(move |value: &Option<f64>| {
            glow.pulse(motion_active(true));
            cx.emit(NumberInputEvent::Change(*value));
        })
        .on_submit(move |value: &Option<f64>| cx.emit(NumberInputEvent::Submit(*value)))
        .on_focus(move || cx.emit(NumberInputEvent::Focus))
        .on_blur(move || cx.emit(NumberInputEvent::Blur))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<NumberInput>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([ROOT, INPUT, BUTTON, CONTROLS]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn step_buttons_use_bundled_pixel_icons() {
        for name in ["minus", "plus"] {
            assert!(
                crate::ui::foundation::pixel_icon::lookup_pixel_icon(name).is_some(),
                "missing bundled pixel icon: {name}"
            );
        }
    }
}
