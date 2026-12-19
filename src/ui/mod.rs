//! The public component set.

pub mod actions;
pub mod agent;
pub mod alert;
pub mod badge;
mod base_component;
pub mod button;
pub mod calendar;
pub mod chat;
pub mod checkbox;
pub mod data_viz;
pub mod display;
pub mod document;
pub mod drag_drop;
pub mod emoji_picker;
pub mod forms_ext;
pub mod foundation;
pub mod frame;
pub mod input;
pub mod kbd;
pub mod layout_adv;
pub mod menus;
pub mod navigation;
pub mod overlays;
pub mod progress;
pub mod recipes;
pub mod separator;
pub mod status;
pub mod workspace;

#[cfg(test)]
use nsh_core::prelude::*;

/// The per-module registrations, kept whole for the tests that make a lone
/// module's set; the crate root registers every component one statement at a
/// time, so `#[native_module]` can split them.
#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    button::register(registry);
    actions::register(registry);
    agent::register(registry);
    calendar::register(registry);
    chat::register(registry);
    data_viz::register(registry);
    display::register(registry);
    drag_drop::register(registry);
    document::register(registry);
    emoji_picker::register(registry);
    forms_ext::register(registry);
    badge::register(registry);
    checkbox::register(registry);
    alert::register(registry);
    frame::register(registry);
    foundation::register(registry);
    input::register(registry);
    kbd::register(registry);
    layout_adv::register(registry);
    menus::register(registry);
    navigation::register(registry);
    overlays::register(registry);
    progress::register(registry);
    recipes::register(registry);
    separator::register(registry);
    status::register(registry);
    workspace::register(registry);
}
