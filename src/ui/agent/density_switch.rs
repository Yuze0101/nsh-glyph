//! Density and font-size controls: a three-tier single-select segmented group
//! with a bounded font-size stepper.

use nsh_core::prelude::*;

use crate::ui::actions::{ToggleGroupType, toggle_group, toggle_group_item};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::forms_ext::toggle::{ToggleSize, ToggleVariant};

const ROOT: &str = "flex w-full min-w-0 flex-col gap-2 border-y border-border bg-background \
    px-2 py-2 font-mono text-foreground";
const ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const LABEL: &str = "shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const STEPPER: &str = "inline-flex shrink-0 flex-row items-center gap-1";
const READOUT: &str = "inline-flex h-6 min-w-[48px] shrink-0 items-center justify-center \
    border border-border bg-card px-1.5 font-mono text-xs font-bold tabular-nums \
    text-foreground";
const DESCRIPTION: &str = "font-mono text-[11px] text-muted-foreground";
const BOUND: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";
const HINT: &str = "font-mono text-[11px] text-muted-foreground";
const REASON: &str = "font-mono text-[11px] text-muted-foreground";

/// The three density tiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DensityLevel {
    /// More rows on screen.
    Compact,
    /// Balanced spacing.
    #[default]
    Cozy,
    /// Larger hit targets.
    Spacious,
}

impl DensityLevel {
    fn id(self) -> &'static str {
        match self {
            DensityLevel::Compact => "compact",
            DensityLevel::Cozy => "cozy",
            DensityLevel::Spacious => "spacious",
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        match id {
            "compact" => Some(DensityLevel::Compact),
            "cozy" => Some(DensityLevel::Cozy),
            "spacious" => Some(DensityLevel::Spacious),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            DensityLevel::Compact => "Compact",
            DensityLevel::Cozy => "Cozy",
            DensityLevel::Spacious => "Spacious",
        }
    }

    fn description(self) -> &'static str {
        match self {
            DensityLevel::Compact => "More rows on screen",
            DensityLevel::Cozy => "Balanced spacing",
            DensityLevel::Spacious => "Larger hit targets",
        }
    }
}

/// Props for [`DensitySwitch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DensitySwitchProps {
    /// Controlled density tier.
    #[prop(default)]
    pub density: Prop<DensityLevel>,
    /// Controlled font size in pixels.
    #[prop(default = 14)]
    pub font_size: Prop<u32>,
    /// Font size restored by reset; defaults to 14.
    #[prop(default = 14)]
    pub default_font_size: Prop<u32>,
    /// Lower font-size bound; defaults to 12.
    #[prop(default = 12)]
    pub min_font_size: Prop<u32>,
    /// Upper font-size bound; defaults to 18.
    #[prop(default = 18)]
    pub max_font_size: Prop<u32>,
    /// Pixels added or removed per step; defaults to 1.
    #[prop(default = 1)]
    pub step: Prop<u32>,
    /// Shows a reset action whenever a value differs from defaults.
    #[prop(default)]
    pub show_reset: Prop<bool>,
    /// Host note about the matching TUI cell size.
    pub tui_note: Prop<Option<SharedString>>,
    /// Disables the whole control (for example a fixed TUI density).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Why the control is disabled.
    pub disabled_reason: Prop<Option<SharedString>>,
    /// Spoken group label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`DensitySwitch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DensitySwitchEvent {
    /// A density tier was selected.
    #[args(density)]
    DensityChange(DensityLevel),
    /// The font size stepped to a new value.
    #[args(font_size)]
    FontSizeChange(u32),
    /// Density and font size were reset to defaults.
    Reset,
}

/// Three density tiers plus a bounded font-size stepper.
#[component]
pub fn DensitySwitch(props: DensitySwitchProps, cx: Scope<DensitySwitchEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Group)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| SharedString::from("Density and font size"))
        })
        .app_class(move || {
            Some(if props.disabled.get() {
                SharedString::from("flex w-full min-w-0 opacity-40")
            } else {
                SharedString::from("flex w-full min-w-0")
            })
        })
        .child(dynamic(move || {
            let density = props.density.get();
            let font_size = props.font_size.get();
            let default_size = props.default_font_size.get();
            let min_size = props.min_font_size.get();
            let max_size = props.max_font_size.get().max(min_size);
            let step = props.step.get().max(1);
            let disabled = props.disabled.get();
            let cx_density = cx;
            let group = toggle_group(vec![])
                .r#type(ToggleGroupType::Single)
                .variant(ToggleVariant::Segmented)
                .size(ToggleSize::Sm)
                .disabled(disabled)
                .value(Some(vec![SharedString::from(density.id())]))
                .on_value_change(move |values: &Vec<SharedString>| {
                    if let Some(next) = values.first().and_then(|id| DensityLevel::from_id(id)) {
                        cx_density.emit(DensitySwitchEvent::DensityChange(next));
                    }
                })
                .child(toggle_group_item("compact", "Compact"))
                .child(toggle_group_item("cozy", "Cozy"))
                .child(toggle_group_item("spacious", "Spacious"));
            let at_min = font_size <= min_size;
            let at_max = font_size >= max_size;
            let cx_minus = cx;
            let minus = button()
                .label(Some(SharedString::from("A−")))
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .disabled(disabled || at_min)
                .accessibility_label(Some(SharedString::from("Decrease font size")))
                .accessibility_hint(Some(SharedString::from(if at_min {
                    format!("Minimum font size {min_size}px reached")
                } else {
                    format!("Decrease font size from {font_size}px")
                })))
                .on_press(move || {
                    if !at_min {
                        let next = font_size.saturating_sub(step).max(min_size);
                        cx_minus.emit(DensitySwitchEvent::FontSizeChange(next));
                    }
                });
            let cx_plus = cx;
            let plus = button()
                .label(Some(SharedString::from("A+")))
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .disabled(disabled || at_max)
                .accessibility_label(Some(SharedString::from("Increase font size")))
                .accessibility_hint(Some(SharedString::from(if at_max {
                    format!("Maximum font size {max_size}px reached")
                } else {
                    format!("Increase font size from {font_size}px")
                })))
                .on_press(move || {
                    if !at_max {
                        let next = font_size.saturating_add(step).min(max_size);
                        cx_plus.emit(DensitySwitchEvent::FontSizeChange(next));
                    }
                });
            let changed = density != DensityLevel::Cozy || font_size != default_size;
            let mut stepper_row = view()
                .app_class(Some(SharedString::from(ROW)))
                .child(text("Font size").app_class(Some(SharedString::from(LABEL))))
                .child(
                    view()
                        .app_class(Some(SharedString::from(STEPPER)))
                        .child(minus)
                        .child(
                            text(format!("{font_size}px"))
                                .app_class(Some(SharedString::from(READOUT))),
                        )
                        .child(plus),
                );
            if at_min {
                stepper_row = stepper_row.child(
                    text(format!("[i] Min {min_size}px"))
                        .app_class(Some(SharedString::from(BOUND))),
                );
            } else if at_max {
                stepper_row = stepper_row.child(
                    text(format!("[i] Max {max_size}px"))
                        .app_class(Some(SharedString::from(BOUND))),
                );
            }
            if props.show_reset.get() && changed {
                let cx_reset = cx;
                stepper_row = stepper_row.child(
                    button()
                        .label(Some(SharedString::from("Reset")))
                        .icon(Some(SharedString::from("undo")))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .accessibility_label(Some(SharedString::from(
                            "Reset density and font size",
                        )))
                        .on_press(move || cx_reset.emit(DensitySwitchEvent::Reset)),
                );
            }
            let note = props
                .tui_note
                .get()
                .unwrap_or_else(|| SharedString::from("Ties density to the TUI cell size"));
            let mut root = view()
                .app_class(Some(SharedString::from(ROOT)))
                .child(
                    view()
                        .app_class(Some(SharedString::from(ROW)))
                        .child(text("Density").app_class(Some(SharedString::from(LABEL))))
                        .child(group),
                )
                .child(
                    text(format!(
                        ":: {} · {}",
                        density.label(),
                        density.description()
                    ))
                    .app_class(Some(SharedString::from(DESCRIPTION))),
                )
                .child(stepper_row)
                .child(text(format!(":: {note}")).app_class(Some(SharedString::from(HINT))));
            if disabled {
                root = root.child(
                    text(format!(
                        "[!] {}",
                        props
                            .disabled_reason
                            .get()
                            .unwrap_or_else(|| SharedString::from("Density is fixed here"))
                    ))
                    .app_class(Some(SharedString::from(REASON))),
                );
            }
            Some(root.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DensitySwitch>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            ROW,
            LABEL,
            STEPPER,
            READOUT,
            DESCRIPTION,
            BOUND,
            HINT,
            REASON,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn density_ids_round_trip() {
        for level in [
            DensityLevel::Compact,
            DensityLevel::Cozy,
            DensityLevel::Spacious,
        ] {
            assert_eq!(DensityLevel::from_id(level.id()), Some(level));
        }
    }
}
