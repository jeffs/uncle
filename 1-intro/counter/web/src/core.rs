use std::rc::Rc;

use leptos::prelude::*;

use counter_shared::{App as Day1, Effect, ViewModel};

pub use counter_shared::Event;

#[derive(Clone)]
pub struct Context {
    core: Rc<counter_shared::Core<Day1>>,
    view: RwSignal<ViewModel>,
}

impl Context {
    pub fn new() -> Self {
        let core = Rc::new(counter_shared::Core::new());
        let view = RwSignal::new(core.view());
        Self { core, view }
    }

    fn process_effect(&self, effect: &Effect) {
        log::debug!("Effect::{effect:?}");
        match effect {
            Effect::Render(_) => {
                let view = self.core.view();
                log::debug!("{view:?}");
                *self.view.write() = view;
            }
        }
    }

    fn process_effects(&self, effects: impl IntoIterator<Item = Effect>) {
        for effect in effects {
            self.process_effect(&effect);
        }
    }

    pub fn update(&self, event: Event) {
        log::debug!("Event::{event:?}");
        self.process_effects(self.core.process_event(event));
    }

    pub fn view(&self) -> ReadSignal<ViewModel> {
        self.view.read_only()
    }
}
