//! An ASCII color picker on `nsh/base`'s color context and controls.

use nsh_base::{
    ColorChannel, ColorFormat, ColorPickerEvent as BaseColorPickerEvent,
    color_area as base_color_area, color_field as base_color_field,
    color_picker as base_color_picker, color_slider as base_color_slider,
};
use nsh_core::prelude::*;

use crate::ui::base_component::base_component;

pub use nsh_base::{
    ColorAreaElement, ColorAreaProps, ColorEyeDropperElement, ColorEyeDropperEvent,
    ColorEyeDropperProps, ColorFieldElement, ColorFieldProps, ColorSliderElement, ColorSliderProps,
    ColorSwatchElement, ColorSwatchEvent, ColorSwatchProps,
};

const ROOT: &str = "flex w-72 flex-col gap-2 border border-border bg-popover p-3 \
    font-mono text-popover-foreground";
const HEADER: &str = "flex flex-row items-center justify-between gap-3 border-b \
    border-border pb-2";
const LABEL: &str = "font-mono text-[11px] font-bold text-muted-foreground";
const VALUE: &str = "font-mono text-[13px] font-bold text-foreground";
const AREA: &str = "h-24 w-full border border-input";
const AREA_PANEL: &str = "absolute inset-0";
const AREA_THUMB: &str = "size-3 border border-foreground bg-card";
const ROW: &str = "flex flex-row items-center gap-2";
const CHANNEL: &str = "w-12 shrink-0 whitespace-nowrap font-mono text-[11px] font-bold \
    text-muted-foreground";
const SLIDER: &str = "relative flex h-6 flex-1 flex-row items-center px-2";
const TRACK: &str = "h-2 w-full border border-input";
const THUMB: &str = "size-3 border border-foreground bg-card";
const FIELD: &str = "h-9 w-full border border-input bg-background px-2 font-mono text-[13px] \
    text-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const SWATCH: &str = "size-8 shrink-0 border border-border bg-card";
const EYEDROPPER: &str = "inline-flex h-8 w-8 items-center justify-center border \
    border-border bg-card font-mono text-[13px] font-bold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:border-border disabled:bg-muted \
    disabled:text-muted-foreground";

fn color_value_text(color: Hsla) -> SharedString {
    SharedString::from(color.to_hex())
}

/// Props for the ASCII [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    /// Controlled color.
    pub value: Prop<Option<Hsla>>,
    /// The initial color when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<Hsla>,
    /// How native change events format the color.
    #[prop(default)]
    pub format: Prop<ColorFormat>,
    /// Prevents every picker part from changing the color.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Visible name, `COLOR` by default.
    pub label: Prop<Option<SharedString>>,
    /// Custom native color controls. With none, the wrapper renders an area,
    /// hue and opacity sliders, and a text field.
    pub children: Prop<Children>,
}

/// Events emitted by [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerEvent {
    /// The color changed while the user edited it.
    #[args(value, formatted)]
    Change(Hsla, SharedString),
    /// The user finished a color edit.
    #[args(value, formatted)]
    ChangeEnd(Hsla, SharedString),
}

/// A square color surface with an explicit text label and hexadecimal value.
#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<ColorPickerEvent>) -> impl IntoElement {
    let own = signal(
        props
            .value
            .get_untracked()
            .unwrap_or_else(|| props.default_value.get_untracked()),
    );
    let label = props.label;
    let shown = move || props.value.get().unwrap_or_else(|| own.get());
    let controls = if props.children.get_untracked().is_empty() {
        view()
            .flex_col()
            .gap_2()
            .child(
                base_color_area()
                    .accessibility_label(Some(SharedString::from("Saturation and brightness")))
                    .panel_class(Some(SharedString::from(AREA_PANEL)))
                    .thumb_class(Some(SharedString::from(AREA_THUMB)))
                    .fill_thumb(true)
                    .app_class(Some(SharedString::from(AREA))),
            )
            .child(
                view()
                    .app_class(Some(SharedString::from(ROW)))
                    .child(
                        text("HUE")
                            .app_class(Some(SharedString::from(CHANNEL)))
                            .accessibility_elements_hidden(true),
                    )
                    .child(
                        base_color_slider()
                            .channel(ColorChannel::Hue)
                            .accessibility_label(Some(SharedString::from("Hue")))
                            .track_class(Some(SharedString::from(TRACK)))
                            .thumb_class(Some(SharedString::from(THUMB)))
                            .fill_thumb(true)
                            .app_class(Some(SharedString::from(SLIDER))),
                    ),
            )
            .child(
                view()
                    .app_class(Some(SharedString::from(ROW)))
                    .child(
                        text("ALPHA")
                            .app_class(Some(SharedString::from(CHANNEL)))
                            .accessibility_elements_hidden(true),
                    )
                    .child(
                        base_color_slider()
                            .channel(ColorChannel::Alpha)
                            .accessibility_label(Some(SharedString::from("Opacity")))
                            .track_class(Some(SharedString::from(TRACK)))
                            .thumb_class(Some(SharedString::from(THUMB)))
                            .fill_thumb(true)
                            .app_class(Some(SharedString::from(SLIDER))),
                    ),
            )
            .child(
                base_color_field()
                    .accessibility_label(Some(SharedString::from("Hexadecimal color")))
                    .placeholder(Some(SharedString::from("#RRGGBBAA")))
                    .app_class(Some(SharedString::from(FIELD))),
            )
            .into_element()
    } else {
        props.children.into_element()
    };
    view()
        .role(AccessibilityRole::Group)
        .optional_label(move || Some(label.get().unwrap_or_else(|| SharedString::from("COLOR"))))
        .child(
            base_color_picker()
                .value(props.value)
                .default_value(props.default_value)
                .format(props.format)
                .disabled(props.disabled)
                .on_change(move |event: &BaseColorPickerEvent| {
                    if let BaseColorPickerEvent::Change(value, formatted) = event {
                        own.set(*value);
                        cx.emit(ColorPickerEvent::Change(*value, formatted.clone()));
                    }
                })
                .on_change_end(move |event: &BaseColorPickerEvent| {
                    if let BaseColorPickerEvent::ChangeEnd(value, formatted) = event {
                        cx.emit(ColorPickerEvent::ChangeEnd(*value, formatted.clone()));
                    }
                })
                .app_class(Some(SharedString::from(ROOT)))
                .child(
                    view()
                        .app_class(Some(SharedString::from(HEADER)))
                        .child(
                            text(move || {
                                label.get().unwrap_or_else(|| SharedString::from("COLOR"))
                            })
                            .app_class(Some(SharedString::from(LABEL))),
                        )
                        .child(
                            text(move || color_value_text(shown()))
                                .app_class(Some(SharedString::from(VALUE))),
                        )
                        .accessibility_elements_hidden(true),
                )
                .child(controls),
        )
}

/// A square saturation/brightness area inside a [`ColorPicker`].
pub fn color_area() -> ColorAreaElement {
    nsh_base::color_area().app_class(Some(SharedString::from(AREA)))
}

/// A square channel slider inside a [`ColorPicker`].
pub fn color_slider() -> ColorSliderElement {
    nsh_base::color_slider().app_class(Some(SharedString::from(SLIDER)))
}

/// A square text field inside a [`ColorPicker`].
pub fn color_field() -> ColorFieldElement {
    nsh_base::color_field().app_class(Some(SharedString::from(FIELD)))
}

/// A square preset swatch inside a [`ColorPicker`].
pub fn color_swatch() -> ColorSwatchElement {
    nsh_base::color_swatch().app_class(Some(SharedString::from(SWATCH)))
}

/// A square screen color picker inside a [`ColorPicker`].
pub fn color_eye_dropper() -> ColorEyeDropperElement {
    nsh_base::color_eye_dropper().app_class(Some(SharedString::from(EYEDROPPER)))
}

pub(crate) mod native {
    use super::*;

    base_component!(
        ColorArea,
        nsh_base::ColorArea,
        nsh_base::ColorAreaProps,
        NoEvent,
        AREA,
        "A square color area with the pointer, keyboard and accessibility behavior of nsh/base."
    );

    base_component!(
        ColorSlider,
        nsh_base::ColorSlider,
        nsh_base::ColorSliderProps,
        NoEvent,
        SLIDER,
        "A square color channel slider with the keyboard and accessibility behavior of nsh/base."
    );

    base_component!(
        ColorField,
        nsh_base::ColorField,
        nsh_base::ColorFieldProps,
        NoEvent,
        FIELD,
        "A square color text field with the parsing and accessibility behavior of nsh/base."
    );

    base_component!(
        ColorSwatch,
        nsh_base::ColorSwatch,
        nsh_base::ColorSwatchProps,
        nsh_base::ColorSwatchEvent,
        SWATCH,
        "A square color preset with the selection behavior of nsh/base."
    );

    base_component!(
        ColorEyeDropper,
        nsh_base::ColorEyeDropper,
        nsh_base::ColorEyeDropperProps,
        nsh_base::ColorEyeDropperEvent,
        EYEDROPPER,
        "A square screen color picker with the platform behavior of nsh/base."
    );
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ColorPicker>();
    registry.register::<native::ColorArea>();
    registry.register::<native::ColorSlider>();
    registry.register::<native::ColorField>();
    registry.register::<native::ColorSwatch>();
    registry.register::<native::ColorEyeDropper>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT, HEADER, LABEL, VALUE, AREA, AREA_PANEL, AREA_THUMB, ROW, CHANNEL, SLIDER, TRACK,
            THUMB, FIELD, SWATCH, EYEDROPPER,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn color_value_is_always_text() {
        assert_eq!(color_value_text(Hsla::black()).as_ref(), "#000000");
        assert_eq!(
            color_value_text(Hsla::transparent_black()).as_ref(),
            "#00000000"
        );
    }
}
