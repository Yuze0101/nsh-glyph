//! A square native terminal on `nsh/base`.

#[cfg(test)]
use nsh_core::element::Registry;
use nsh_core::element::{
    Component, ComponentElement, Element, IntoElement, Methods, Props, Scope, SharedString,
};
use nsh_core::prelude::*;

use crate::ui::foundation::style::sx;
pub use nsh_base::{
    TerminalApi, TerminalColor, TerminalCursor, TerminalEmulator, TerminalEmulatorEvent,
    TerminalEmulatorFactory, TerminalEvent, TerminalLine, TerminalModes, TerminalProps,
    TerminalRun, TerminalSize, TerminalStyle, VtEmulator,
};

const ROOT: &str = sx![
    "relative grid w-full min-h-48 overflow-hidden",
    square,
    "border",
    line,
    card_bg,
    "p-1",
    mono,
    body,
    ink,
];

/// An `nsh-glyph` terminal element.
pub type TerminalElement = ComponentElement<Terminal>;

/// A native terminal with a square terminal-paper frame.
///
/// This is a transparent component wrapper, not a host around another
/// component: the upstream view runs in this component's own scope, so the
/// full `TerminalApi` ref surface is registered and remains available.
#[derive(Debug, Default, Clone, Copy)]
pub struct Terminal;

impl Component for Terminal {
    type Props = TerminalProps;
    type Event = TerminalEvent;

    const METHODS: Methods = Methods::of::<TerminalApi>();
    const DOC: &'static str = "A square terminal view with the emulation, input, sizing, \
        accessibility and ref methods of nsh/base.";

    fn view(props: Self::Props, cx: Scope<Self::Event>) -> impl IntoElement {
        view()
            .app_class(Some(SharedString::from(ROOT)))
            .child(<nsh_base::Terminal as Component>::view(props, cx))
    }
}

/// A native terminal with a square terminal-paper frame.
pub fn terminal() -> TerminalElement {
    Terminal::element(TerminalProps::initial())
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Terminal>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::element::ComponentSpec;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(ROOT);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn the_ref_surface_matches_nsh_base() {
        let mut ours = Registry::ui_set("nsh-glyph");
        register(&mut ours);
        let ours = surface(&ours, "Terminal");

        let mut upstream = Registry::ui_set("nsh/base");
        upstream.register::<nsh_base::Terminal>();
        let upstream = surface(&upstream, "Terminal");

        assert_eq!(ours.props, upstream.props);
        assert_eq!(ours.events, upstream.events);
        assert_eq!(ours.methods, upstream.methods);
        assert!(!ours.methods.is_empty());
    }

    #[derive(Debug, PartialEq)]
    struct Surface {
        props: Vec<String>,
        events: Vec<String>,
        methods: Vec<String>,
    }

    fn surface(registry: &Registry, export: &str) -> Surface {
        let spec: ComponentSpec = (*registry
            .specs()
            .into_iter()
            .find(|spec| spec.export == export)
            .unwrap_or_else(|| panic!("{export} is registered")))
        .clone();
        Surface {
            props: spec
                .props
                .into_iter()
                .map(|prop| format!("{}:{}:{:?}", prop.name, prop.ts, prop.kind))
                .collect(),
            events: spec
                .events
                .into_iter()
                .map(|event| format!("{}:{}:{}", event.name, event.arg, event.data))
                .collect(),
            methods: spec
                .methods
                .into_iter()
                .map(|method| {
                    let params = method
                        .params
                        .iter()
                        .map(|(name, ts, _)| format!("{name}:{ts}"))
                        .collect::<Vec<_>>()
                        .join(",");
                    format!(
                        "{}:{}:{}:{:?}",
                        method.name, method.doc, params, method.returns
                    )
                })
                .collect(),
        }
    }
}
