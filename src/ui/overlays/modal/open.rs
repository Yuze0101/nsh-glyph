//! Shared open state for modal component families.

use std::rc::Rc;

use nsh_core::prelude::*;

#[derive(Clone)]
pub(crate) struct OpenContext {
    get: Rc<dyn Fn() -> bool>,
    set: Rc<dyn Fn(bool)>,
    pub title: Signal<Option<SharedString>>,
    pub description: Signal<Option<SharedString>>,
}

impl OpenContext {
    pub(crate) fn new(
        open: Prop<Option<bool>>,
        default_open: Prop<bool>,
        changed: impl Fn(bool) + 'static,
    ) -> Self {
        let own = signal(default_open.get_untracked());
        let get = move || open.get().unwrap_or_else(|| own.get());
        let set = move |next: bool| {
            if untracked(get) == next {
                return;
            }
            if open.get_untracked().is_none() {
                own.set(next);
            }
            changed(next);
        };
        Self {
            get: Rc::new(get),
            set: Rc::new(set),
            title: signal(None),
            description: signal(None),
        }
    }

    pub(crate) fn provide(self) -> Self {
        provide_context(self.clone());
        self
    }

    pub(crate) fn of(part: &str) -> Self {
        use_context::<OpenContext>()
            .unwrap_or_else(|| panic!("{part} must be inside its modal root"))
    }

    pub(crate) fn get(&self) -> bool {
        (self.get)()
    }

    pub(crate) fn set(&self, open: bool) {
        (self.set)(open)
    }

    /// Keeps the context open while `forced` is true.
    pub(crate) fn force_when(self, forced: impl Fn() -> bool + 'static) -> Self {
        let open = self.get.clone();
        let forced = std::rc::Rc::new(forced);
        Self {
            get: std::rc::Rc::new(move || open() || forced()),
            set: self.set,
            title: self.title,
            description: self.description,
        }
    }

    pub(crate) fn register_title(&self, title: impl Fn() -> Option<SharedString> + 'static) {
        let slot = self.title;
        effect(move || {
            let title = title();
            untracked(|| slot.set(title));
        });
        cleanup(move || untracked(|| slot.set(None)));
    }

    pub(crate) fn register_description(
        &self,
        description: impl Fn() -> Option<SharedString> + 'static,
    ) {
        let slot = self.description;
        effect(move || {
            let description = description();
            untracked(|| slot.set(description));
        });
        cleanup(move || untracked(|| slot.set(None)));
    }
}

/// The square, bordered face of a modal trigger part.
pub(crate) const TRIGGER: &str = "inline-flex cursor-pointer items-center justify-center gap-2 \
    rounded-none border border-border bg-card px-3 py-2 font-mono text-[13px] \
    font-bold text-foreground hover:border-foreground \
    hover:bg-secondary hover:text-foreground active:translate-y-px focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none \
    disabled:border-border disabled:bg-muted disabled:text-muted-foreground";

/// The pressable a `DialogTrigger`, `AlertDialogTrigger`, `SheetTrigger` or
/// `DrawerTrigger` part draws: it toggles the shared open state and reports
/// expansion to assistive technology.
pub(crate) fn trigger_button(
    state: OpenContext,
    label: Prop<Option<SharedString>>,
    accessibility_label: Prop<Option<SharedString>>,
    disabled: Prop<bool>,
    children: Prop<Children>,
) -> View {
    let expanded = state.clone();
    let toggle = state.clone();
    view()
        .role(AccessibilityRole::Button)
        .optional_label(move || accessibility_label.get().or_else(|| label.get()))
        .disabled(disabled)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(expanded.get()),
            has_popup: true,
            ..AccessibilityState::default()
        })
        .cursor_pointer()
        .app_class(Some(SharedString::from(TRIGGER)))
        .on_press(move || toggle.set(!untracked(|| toggle.get())))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(children)
}

pub(crate) fn trigger(slot: Prop<Option<Slot>>, state: OpenContext) -> AnyElement {
    slot.place(move |trigger| {
        let expanded = state.clone();
        let toggle = state.clone();
        trigger
            .accessibility_state(move || AccessibilityState {
                expanded: Some(expanded.get()),
                has_popup: true,
                ..AccessibilityState::default()
            })
            .on_press(move || toggle.set(!untracked(|| toggle.get())))
    })
}

pub(crate) fn close(slot: Prop<Option<Slot>>, part: &str) -> AnyElement {
    let state = OpenContext::of(part);
    slot.place(move |button| {
        let state = state.clone();
        button.on_press(move || state.set(false))
    })
}
