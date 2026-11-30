use std::io::{self, IsTerminal, Write};

use shared::{self, Effect, Event, ViewModel};

type Core = shared::Core<shared::Day1>;

fn render(ViewModel { floor }: &ViewModel) {
    println!("Floor: {floor}");
}

fn dispatch(core: &Core, event: Event) {
    for effect in core.process_event(event) {
        match effect {
            Effect::Render(_) => render(&core.view()),
        }
    }
}

fn prompt() {
    if !io::stdin().is_terminal() {
        return;
    }
    print!("event> ");
    if io::stdout().flush().is_err() {
        std::process::exit(1);
    }
}

fn main() {
    env_logger::init();
    let core = Core::new();
    prompt();
    for line in io::stdin().lines().map_while(Result::ok) {
        dispatch(&core, Event::Input(line));
        prompt();
    }
}
