//! Additional form controls.

pub mod color_picker;
pub mod composer;
pub mod field;
pub mod input_group;
pub mod input_otp;
pub mod native_select;
pub mod number_input;
pub mod paste;
pub mod radio;
pub mod slider;
pub mod switch;
pub mod textarea;
pub mod time_field;
pub mod toggle;

use nsh_core::prelude::*;

pub use color_picker::{
    ColorAreaElement, ColorAreaProps, ColorEyeDropperElement, ColorEyeDropperEvent,
    ColorEyeDropperProps, ColorFieldElement, ColorFieldProps, ColorPicker, ColorPickerElement,
    ColorPickerEvent, ColorPickerProps, ColorSliderElement, ColorSliderProps, ColorSwatchElement,
    ColorSwatchEvent, ColorSwatchProps,
};
pub use composer::{
    Composer, ComposerApi, ComposerElement, ComposerEvent, ComposerMode, ComposerProps,
};
pub use field::{
    Field, FieldContent, FieldContentElement, FieldDescription, FieldDescriptionElement,
    FieldElement, FieldError, FieldErrorElement, FieldGroup, FieldGroupElement, FieldGroupProps,
    FieldLabel, FieldLabelElement, FieldLegend, FieldLegendElement, FieldOrientation,
    FieldPartProps, FieldProps, FieldSeparator, FieldSeparatorElement, FieldSet, FieldSetElement,
    FieldTextProps, FieldTitle, FieldTitleElement,
};
pub use input_group::{
    InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupAddonElement,
    InputGroupAddonProps, InputGroupButton, InputGroupButtonElement, InputGroupButtonEvent,
    InputGroupButtonProps, InputGroupButtonSize, InputGroupElement, InputGroupInput,
    InputGroupInputElement, InputGroupProps, InputGroupText, InputGroupTextElement,
    InputGroupTextProps, InputGroupTextarea, InputGroupTextareaElement,
};
pub use input_otp::{InputOtp, InputOtpElement, InputOtpEvent, InputOtpProps};
pub use native_select::{
    NativeSelect, NativeSelectElement, NativeSelectEvent, NativeSelectProps, NativeSelectSize,
};
pub use nsh_base::{ColorChannel, ColorFormat, ColorSpace};
pub use number_input::{NumberInput, NumberInputElement, NumberInputEvent, NumberInputProps};
pub use paste::PasteEventPayload;
pub use radio::{
    Radio, RadioElement, RadioEvent, RadioGroup, RadioGroupElement, RadioGroupEvent,
    RadioGroupItem, RadioGroupOrientation, RadioGroupProps, RadioProps,
};
pub use slider::{Slider, SliderElement, SliderEvent, SliderOrientation, SliderProps};
pub use switch::{Switch, SwitchElement, SwitchEvent, SwitchProps, SwitchSize};
pub use textarea::{Textarea, TextareaApi, TextareaElement, TextareaEvent, TextareaProps};
pub use time_field::{
    HourCycle, TimeField, TimeFieldElement, TimeFieldEvent, TimeFieldProps, TimeFieldSegmentEntry,
    TimeOfDay, TimePrecision, TimeSegment,
};
pub use toggle::{Toggle, ToggleElement, ToggleEvent, ToggleProps, ToggleSize, ToggleVariant};

/// A labelled switch.
pub fn switch(label: impl Into<SharedString>) -> SwitchElement {
    switch::switch().label(Some(label.into()))
}

/// An empty radio group.
pub fn radio_group() -> RadioGroupElement {
    radio::radio_group()
}

/// A radio option with a value and visible label.
pub fn radio(value: impl Into<SharedString>, label: impl Into<SharedString>) -> RadioElement {
    radio::radio().value(value.into()).label(Some(label.into()))
}

/// A labelled pressed-state toggle.
pub fn toggle(label: impl Into<SharedString>) -> ToggleElement {
    toggle::toggle().label(Some(label.into()))
}

/// An empty multiline text field.
pub fn textarea() -> TextareaElement {
    textarea::textarea()
}

/// An empty prompt composer.
pub fn composer() -> ComposerElement {
    composer::composer()
}

/// A select with the given options.
pub fn native_select(options: Vec<nsh_base::SelectItem>) -> NativeSelectElement {
    native_select::native_select().options(options)
}

/// A one-time-code input.
pub fn input_otp(length: u32) -> InputOtpElement {
    input_otp::input_otp().length(length)
}

/// A slider with an initial value.
pub fn slider(default_value: nsh_base::SliderValue) -> SliderElement {
    slider::slider().default_value(default_value)
}

/// A labelled field composition.
pub fn field(label: impl Into<SharedString>) -> FieldElement {
    field::field().label(Some(label.into()))
}

/// A color picker with an initial color.
pub fn color_picker(default_value: Hsla) -> ColorPickerElement {
    color_picker::color_picker().default_value(default_value)
}

/// A saturation/brightness area inside a color picker.
pub fn color_area() -> ColorAreaElement {
    color_picker::color_area()
}

/// A channel slider inside a color picker.
pub fn color_slider() -> ColorSliderElement {
    color_picker::color_slider()
}

/// A color text field inside a color picker.
pub fn color_field() -> ColorFieldElement {
    color_picker::color_field()
}

/// A preset swatch inside a color picker.
pub fn color_swatch() -> ColorSwatchElement {
    color_picker::color_swatch()
}

/// A screen color picker inside a color picker.
pub fn color_eye_dropper() -> ColorEyeDropperElement {
    color_picker::color_eye_dropper()
}

/// An empty number field.
pub fn number_input() -> NumberInputElement {
    number_input::number_input()
}

/// A time field starting at `default_value`.
pub fn time_field(default_value: TimeOfDay) -> TimeFieldElement {
    time_field::time_field(default_value)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    color_picker::register(registry);
    composer::register(registry);
    field::register(registry);
    input_group::register(registry);
    input_otp::register(registry);
    native_select::register(registry);
    number_input::register(registry);
    radio::register(registry);
    slider::register(registry);
    switch::register(registry);
    textarea::register(registry);
    time_field::register(registry);
    toggle::register(registry);
}
