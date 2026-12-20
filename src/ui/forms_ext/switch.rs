//! A rectangular switch on `nsh/base`'s behavior.
//!
//! The track is a 32×18 hairline box with a square 12×12 thumb that steps
//! from the left edge to the right edge. `nsh/base` still owns press,
//! keyboard, disabled and accessibility behavior; its own track and thumb
//! are hidden. The terminal dialect falls back to `nsh/base`'s built-in
//! terminal marks.

use nsh_core::prelude::*;

use crate::cn::cn;

const ROOT: &str = "flex flex-row cursor-pointer items-center gap-3 border-0 bg-transparent p-0 \
    font-mono text-sm font-bold text-foreground disabled:opacity-40";
const TRACK_MD: &str = "relative flex h-[18px] w-8 shrink-0 items-center border";
const TRACK_SM: &str = "relative flex h-[14px] w-6 shrink-0 items-center border";
const TRACK_OFF: &str = "border-foreground bg-transparent";
const TRACK_ON: &str = "border-primary bg-primary";
const THUMB_MD: &str = "absolute top-[2px] size-3";
const THUMB_SM: &str = "absolute top-[2px] size-2";
const THUMB_OFF: &str = "left-[2px] bg-foreground";
const THUMB_ON: &str = "left-4 bg-primary-foreground";
const THUMB_SM_ON: &str = "left-3 bg-primary-foreground";
const HIDDEN: &str = "hidden";

/// Props for [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// Controlled on/off state.
    pub checked: Prop<Option<bool>>,
    /// Initial state when uncontrolled.
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// The visible label.
    pub label: Prop<Option<SharedString>>,
    /// Blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken label, when different from the visible label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The thumb size.
    #[prop(default)]
    pub size: Prop<SwitchSize>,
}

/// The size of a [`Switch`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SwitchSize {
    /// A 32×18 track with a 12×12 thumb.
    #[default]
    Md,
    /// A 24×14 track with an 8×8 thumb.
    Sm,
}

/// Events emitted by [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// The requested next value.
    #[args(checked)]
    CheckedChange(bool),
}

/// A rectangular switch with a square thumb.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let own = signal(props.default_checked.get_untracked());
    let shown = computed(move || props.checked.get().unwrap_or_else(|| own.get()));
    let label = props.label;
    let terminal = !crate::ui::foundation::dialect::Dialect::current().has_pixel();
    nsh_base::switch()
        .checked(move || shown.get())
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
            cx.emit(SwitchEvent::CheckedChange(next));
        })
        .app_class(move || {
            Some(SharedString::from(format!(
                "{ROOT} {}",
                if props.size.get() == SwitchSize::Sm {
                    "text-[11px]"
                } else {
                    "text-sm"
                }
            )))
        })
        .track_class(Some(SharedString::from(HIDDEN)))
        .thumb_class(Some(SharedString::from(HIDDEN)))
        .child(dynamic(move || {
            if terminal {
                return None;
            }
            let on = shown.get();
            let small = props.size.get() == SwitchSize::Sm;
            let track = if small { TRACK_SM } else { TRACK_MD };
            let track_state = if on { TRACK_ON } else { TRACK_OFF };
            let thumb = if small { THUMB_SM } else { THUMB_MD };
            let thumb_state = if on {
                if small { THUMB_SM_ON } else { THUMB_ON }
            } else {
                THUMB_OFF
            };
            Some(
                view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(cn([track, track_state])))
                    .child(view().app_class(Some(cn([thumb, thumb_state]))))
                    .into_element(),
            )
        }))
        .child(dynamic(move || {
            label.get().map(|label| text(label).into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Switch>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{ROOT} {TRACK_MD} {TRACK_SM} {TRACK_OFF} {TRACK_ON} {THUMB_MD} {THUMB_SM} \
             {THUMB_OFF} {THUMB_ON} {THUMB_SM_ON} {HIDDEN} text-[11px] text-sm"
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn the_thumb_is_a_square_on_a_rectangular_track() {
        assert!(TRACK_MD.contains("h-[18px]") && TRACK_MD.contains("w-8"));
        assert!(THUMB_MD.contains("size-3"));
        assert!(THUMB_ON.contains("left-4"));
        assert!(TRACK_SM.contains("h-[14px]") && TRACK_SM.contains("w-6"));
        assert!(THUMB_SM.contains("size-2"));
        assert!(THUMB_SM_ON.contains("left-3"));
    }
}
