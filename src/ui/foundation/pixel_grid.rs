//! A decorative fixed-cell pixel grid.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::style::sx;

const BASE: &str = sx!["flex flex-col gap-1", mono, "leading-none"];
const FRAMED: &str = sx!["border", line, card_bg, "p-3", meta, muted_ink];
const UNFRAMED: &str = sx![meta, "text-border"];
const ROW: &str = "flex flex-row gap-2";
const CELL: &str = "w-3 text-center";

fn grid_classes(framed: bool) -> SharedString {
    cn([BASE, if framed { FRAMED } else { UNFRAMED }])
}

/// Props for [`PixelGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PixelGridProps {
    /// Column count.
    #[prop(default = 8)]
    pub columns: Prop<u32>,
    /// Row count.
    #[prop(default = 4)]
    pub rows: Prop<u32>,
    /// One cell glyph.
    pub glyph: Prop<Option<SharedString>>,
    /// Draws the two-point frame, paper background and inner padding.
    #[prop(default = true)]
    pub framed: Prop<bool>,
    /// Content placed below the decorative grid.
    pub children: Prop<Children>,
}

/// A printable-ASCII dot grid.
///
/// Framed by default. Use `.unframed()` for a quiet graph-paper background
/// texture that carries no border, background or padding.
#[component]
pub fn PixelGrid(props: PixelGridProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(move || Some(grid_classes(props.framed.get())))
        .child(
            view()
                .accessibility_elements_hidden(true)
                .flex_col()
                .gap_1()
                .child(dynamic(move || {
                    let columns = props.columns.get().clamp(1, 32);
                    let rows = props.rows.get().clamp(1, 24);
                    let glyph = props.glyph.get().unwrap_or_else(|| SharedString::from("."));
                    let mut grid = view().flex_col().gap_1();
                    for _ in 0..rows {
                        let mut row = view().app_class(Some(SharedString::from(ROW)));
                        for _ in 0..columns {
                            row = row.child(
                                text(glyph.clone()).app_class(Some(SharedString::from(CELL))),
                            );
                        }
                        grid = grid.child(row);
                    }
                    grid.into_element()
                })),
        )
        .child(props.children)
}

impl PixelGridElement {
    /// `.glyph("#")`.
    pub fn with_glyph(self, glyph: impl Into<SharedString>) -> Self {
        self.glyph(Some(glyph.into()))
    }

    /// `.framed(false)` — a background texture without frame, padding or fill.
    pub fn unframed(self) -> Self {
        self.framed(false)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<PixelGrid>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let framed = grid_classes(true);
        let unframed = grid_classes(false);
        let all = cn([framed.as_ref(), unframed.as_ref(), ROW, CELL]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn the_frame_is_the_default() {
        let framed = grid_classes(true);
        for framed_only in ["border", "border-border", "bg-card", "p-3"] {
            assert!(
                framed.split_whitespace().any(|class| class == framed_only),
                "the framed grid keeps {framed_only}: {framed}"
            );
        }
    }

    #[test]
    fn unframed_drops_the_frame_for_a_quiet_texture() {
        let unframed = grid_classes(false);
        for framed_only in ["border", "bg-card", "p-3"] {
            assert!(
                !unframed
                    .split_whitespace()
                    .any(|class| class == framed_only),
                "the unframed grid has no {framed_only}: {unframed}"
            );
        }
        assert!(unframed.contains("text-border"));
        assert!(unframed.contains("leading-none"));
    }
}
