use crux_core::{
    App as CruxApp, Command,
    macros::effect,
    render::{RenderOperation, render},
};

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Increment,
    Decrement,
    Reset,
    Negate,
    Set(i32),
}

#[effect]
#[derive(Debug)]
pub enum Effect {
    Render(RenderOperation),
}

#[derive(Default)]
pub struct Model {
    count: i32,
}

#[derive(Clone, Default, Debug)]
pub struct ViewModel {
    pub output: String,
}

#[derive(Default)]
pub struct App;

impl CruxApp for App {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Model) -> Command<Effect, Event> {
        match event {
            Event::Increment => model.count += 1,
            Event::Decrement => model.count -= 1,
            Event::Reset => model.count = 0,
            Event::Negate => model.count *= -1,
            Event::Set(value) => model.count = value,
        }
        render()
    }

    fn view(&self, model: &Model) -> ViewModel {
        ViewModel {
            output: format!("Count: {}", model.count),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[track_caller]
    fn view_count(events: impl IntoIterator<Item = Event>) -> String {
        let mut model = Model::default();
        for event in events {
            App.update(event, &mut model).expect_only_render();
        }
        App.view(&model).output
    }

    #[test]
    fn renders() {
        let mut model = Model::default();
        App.update(Event::Reset, &mut model).expect_only_render();
    }

    #[test]
    fn shows_initial_count() {
        assert_eq!(view_count([]), "Count: 0");
    }

    #[test]
    fn increments_count() {
        assert_eq!(view_count([Event::Increment]), "Count: 1");
    }

    #[test]
    fn decrements_count() {
        assert_eq!(view_count([Event::Decrement]), "Count: -1");
    }

    #[test]
    fn resets_count() {
        assert_eq!(view_count([Event::Increment, Event::Reset]), "Count: 0");
    }

    #[test]
    fn negates_count() {
        use Event::{Increment as I, Negate as N};
        assert_eq!(view_count([I, I, N]), "Count: -2");
    }

    #[test]
    fn sets_count() {
        use Event::{Increment as I, Set as S};
        assert_eq!(view_count([I, I, S(42)]), "Count: 42");
    }

    #[test]
    fn counts_up_and_down() {
        use Event::{Decrement as D, Increment as I, Reset as R};
        assert_eq!(view_count([I, R, D, I, I]), "Count: 1");
    }
}
