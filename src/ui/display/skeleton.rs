//! A stepped dither placeholder block for loading content.

use crate::ui::foundation::style::sx;
use nsh_core::prelude::*;

#[cfg(test)]
use crate::cn::cn;
use crate::ui::foundation::dialect::{Dialect, cell_height};
use crate::ui::foundation::motion::{BLINK_INTERVAL, motion_active};

const SKELETON: &str = sx![
    "relative flex flex-col overflow-hidden",
    muted_bg,
    mono,
    "text-[8px] leading-[8px]",
    muted_ink,
    "select-none",
];
const LINE: &str = "h-[8px] w-full shrink-0 overflow-hidden whitespace-nowrap";
const SKELETON_TERMINAL: &str = sx![
    "relative flex flex-col overflow-hidden",
    muted_bg,
    mono,
    muted_ink,
    "select-none"
];
const LINE_TERMINAL: &str = "w-full shrink-0 overflow-hidden whitespace-nowrap";
/// Dither density levels; the cycle steps one level per slow blink and
/// rests on the dense frame under reduced motion.
const LEVELS: [char; 4] = ['░', '▒', '▓', '▒'];
const REST_PHASE: usize = 2;
const ROWS: usize = 18;
const COLUMNS: usize = 200;

/// Props for [`Skeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonProps {
    /// Optional content is hidden with the placeholder.
    pub children: Prop<Children>,
}

/// A dither-filled loading block; size and shape it with the app's classes.
///
/// The fill steps through shade densities one level per blink, never fades,
/// and rests on its densest frame without a timer under reduced motion.
#[component]
pub fn Skeleton(props: SkeletonProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let phase = signal(REST_PHASE);
    effect(move || {
        if !motion_active(true) {
            untracked(|| phase.set(REST_PHASE));
            return;
        }
        let task = set_interval(BLINK_INTERVAL, move || {
            untracked(|| phase.update(|value| *value = (*value + 1) % LEVELS.len()));
        });
        cleanup(move || task.cancel());
    });
    let children = props.children;
    if !Dialect::current().has_pixel() {
        let rows = signal(1usize);
        let cell = cell_height();
        return view()
            .accessibility_elements_hidden(true)
            .app_class(Some(SharedString::from(SKELETON_TERMINAL)))
            .on_layout(move |frame: &Bounds<Points>| {
                let n = (frame.size.height.0 / cell).floor() as usize;
                let n = n.clamp(1, 80);
                if rows.get_untracked() != n {
                    rows.set(n);
                }
            })
            .child(dynamic(move || {
                let glyph = LEVELS[phase.get() % LEVELS.len()];
                let fill = glyph.to_string().repeat(COLUMNS);
                let mut body = view().flex_col();
                for _ in 0..rows.get() {
                    body = body.child(
                        text(fill.clone()).app_class(Some(SharedString::from(LINE_TERMINAL))),
                    );
                }
                // The fill is absolute: a box whose in-flow content is empty
                // keeps the explicit height the app gave it (h-4, h-12...) in
                // the terminal layout, where content otherwise sets height.
                Some(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .bottom(px(0.0))
                        .overflow_hidden()
                        .child(body)
                        .into_element(),
                )
            }))
            .child(children);
    }
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(SKELETON)))
        .child(dynamic(move || {
            let glyph = LEVELS[phase.get() % LEVELS.len()];
            let fill = glyph.to_string().repeat(COLUMNS);
            let mut body = view().flex_col();
            for _ in 0..ROWS {
                body = body.child(text(fill.clone()).app_class(Some(SharedString::from(LINE))));
            }
            body.into_element()
        }))
        .child(children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Skeleton>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([SKELETON, LINE, SKELETON_TERMINAL, LINE_TERMINAL]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn dither_cycles_back_to_its_resting_frame() {
        assert_eq!(LEVELS[REST_PHASE], '▓');
        assert_eq!(LEVELS[(REST_PHASE + LEVELS.len()) % LEVELS.len()], '▓');
        assert!(LEVELS.iter().all(|glyph| *glyph != ' '));
    }
}
