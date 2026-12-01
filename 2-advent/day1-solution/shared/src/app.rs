use crux_core::{
    App as CruxApp, Command,
    macros::effect,
    render::{RenderOperation, render},
};

#[derive(Clone, Debug)]
pub enum Event {
    /// Directs Santa to follow the supplied directions (string of '(' and ')').
    Input(String),
}

#[effect]
#[derive(Debug)]
pub enum Effect {
    Render(RenderOperation),
}

pub enum Direction {
    Up,
    Down,
}

impl Direction {
    const fn from_char(c: char) -> Option<Self> {
        Some(match c {
            '(' => Self::Up,
            ')' => Self::Down,
            _ => return None,
        })
    }
}

#[derive(Default)]
pub struct Model {
    /// Floor where Santa ends up. This is the answer to part 1.
    floor: i32,
}

#[derive(Clone, Default)]
pub struct ViewModel {
    /// Floor where last [`Event::Input`] directed Santa. Starts at 0.
    pub floor: i32,
}

#[derive(Default)]
pub struct App;

/// Returns the floor to which the directions take Santa.
fn solve(directions: &[Direction]) -> i32 {
    let mut floor = 0;
    for direction in directions {
        match direction {
            Direction::Up => floor += 1,
            Direction::Down => floor -= 1,
        }
    }
    floor
}

fn update_input(input: &str, model: &mut Model) -> Command<Effect, Event> {
    let directions = input
        .trim_end()
        .chars()
        .map(Direction::from_char)
        .collect::<Option<Vec<_>>>();
    let Some(directions) = directions else {
        log::error!("input should contain only parentheses");
        return Command::done();
    };
    model.floor = solve(&directions);
    render()
}

impl CruxApp for App {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Model) -> Command<Effect, Event> {
        match event {
            Event::Input(s) => update_input(&s, model),
        }
    }

    fn view(&self, model: &Model) -> ViewModel {
        ViewModel { floor: model.floor }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resolves animation frames. Render is a no-op.
    fn process_effects(effects: impl Iterator<Item = Effect>) {
        for effect in effects {
            match effect {
                Effect::Render(_) => (),
            }
        }
    }

    /// Processes the event and resolves requests until no commands remain.
    fn run(event: Event, model: &mut Model) {
        let mut commands = vec![App.update(event, model)];
        while let Some(mut command) = commands.pop() {
            process_effects(command.effects());
            commands.extend(command.events().map(|event| App.update(event, model)));
        }
    }

    #[test]
    fn trailing_newline_is_ignored() {
        let mut model = Model::default();
        run(Event::Input("(((\n".to_string()), &mut model);
        assert_eq!(App.view(&model).floor, 3);
    }

    #[test]
    fn part1_examples_get_correct_answers() {
        for (inputs, want) in [
            (&[""][..], 0), // Empty input produces the answer 0.
            (&["(())", "()()"][..], 0),
            (&["(((", "(()(()(", "))((((("], 3),
            (&["())", "))("], -1),
            (&[")))", ")())())"], -3),
        ] {
            for input in inputs {
                let mut model = Model::default();
                run(Event::Input(input.to_string()), &mut model);
                assert_eq!(App.view(&model).floor, want, "{input}");
            }
        }
    }
}
