//! Pixel and ASCII foundation primitives.

pub mod ascii_rule;
pub mod cursor;
pub mod dialect;
pub mod dither_surface;
pub mod dot_digits;
pub mod dot_matrix;
pub mod file_icon;
pub(crate) mod matrix;
pub(crate) mod motion;
pub mod pixel_grid;
pub mod pixel_icon;
mod pixel_icon_data;
pub mod pixel_motion;
pub(crate) mod terminal;

use nsh_core::prelude::*;

pub use ascii_rule::{AsciiRule, AsciiRuleElement, AsciiRuleOrientation, AsciiRuleProps};
pub use cursor::{Cursor, CursorElement, CursorMode, CursorProps};
pub use dialect::{
    Dialect, char_width, columns, display_width, encode_dot, has_hover, has_pixel, has_pointer,
    is_terminal, mark,
};
pub use dither_surface::{
    DitherPattern, DitherSurface, DitherSurfaceElement, DitherSurfaceProps, DitherTone,
};
pub use dot_digits::{
    DotDigits, DotDigitsElement, DotDigitsProps, DotDigitsSize, DotDigitsStyle, DotDigitsTone,
};
pub use dot_matrix::{
    DotMatrix, DotMatrixElement, DotMatrixMode, DotMatrixProps, DotMatrixTone, DotRamp,
};
pub use file_icon::{FileIcon, FileIconElement, FileIconProps, file_icon_glyph, file_icon_name};
pub use pixel_grid::{PixelGrid, PixelGridElement, PixelGridProps};
pub use pixel_icon::{
    PixelIcon, PixelIconElement, PixelIconProps, PixelIconSize, PixelIconTone,
    TERMINAL_ICON_FALLBACK, lookup_pixel_icon, lookup_terminal_icon_glyph, pixel_icon_names,
    terminal_icon_glyph,
};
pub use pixel_motion::{
    PixelMotion, PixelMotionElement, PixelMotionPattern, PixelMotionProps, PixelMotionSize,
    PixelMotionTone,
};

/// An unlabeled ASCII rule.
pub fn ascii_rule() -> AsciiRuleElement {
    ascii_rule::ascii_rule()
}

/// A labeled ASCII rule.
pub fn ascii_rule_label(label: impl Into<SharedString>) -> AsciiRuleElement {
    ascii_rule::ascii_rule().label(Some(label.into()))
}

/// A default decorative pixel grid.
pub fn pixel_grid() -> PixelGridElement {
    pixel_grid::pixel_grid()
}

/// A default dither surface.
pub fn dither_surface() -> DitherSurfaceElement {
    dither_surface::dither_surface()
}

/// A character-grid dot matrix.
pub fn dot_matrix(values: Vec<f32>) -> DotMatrixElement {
    dot_matrix::dot_matrix().values(values)
}

/// A 5x7 dot-matrix readout.
pub fn dot_digits(value: impl Into<SharedString>) -> DotDigitsElement {
    dot_digits::dot_digits().value(Some(value.into()))
}

/// A terminal cursor.
pub fn cursor() -> CursorElement {
    cursor::cursor()
}

/// A 5x5 LED motion indicator.
pub fn pixel_motion(pattern: PixelMotionPattern) -> PixelMotionElement {
    pixel_motion::pixel_motion().pattern(pattern)
}

/// A 24×24 pixel icon from Pixelarticons.
pub fn pixel_icon(name: impl Into<SharedString>) -> PixelIconElement {
    pixel_icon::pixel_icon().name(name.into())
}

/// A file-type icon derived from a path or file name.
pub fn file_icon(path: impl Into<SharedString>) -> FileIconElement {
    file_icon::file_icon().path(path.into())
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    ascii_rule::register(registry);
    cursor::register(registry);
    dither_surface::register(registry);
    dot_digits::register(registry);
    dot_matrix::register(registry);
    file_icon::register(registry);
    pixel_grid::register(registry);
    registry.register::<PixelIcon>();
    pixel_motion::register(registry);
}
