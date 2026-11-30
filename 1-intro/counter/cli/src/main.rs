use std::io::{self, Write};

use counter_shared::{Effect, Event, ViewModel};

type Core = counter_shared::Core<counter_shared::App>;

fn render(view: &ViewModel) {
    println!("{}", view.output);
}

fn dispatch(core: &Core, event: Event) {
    for effect in core.process_event(event) {
        match effect {
            Effect::Render(_) => render(&core.view()),
        }
    }
}

fn prompt() {
    print!("event> ");
    if io::stdout().flush().is_err() {
        std::process::exit(1);
    }
}

fn main() {
    let core = Core::new();
    render(&core.view());
    prompt();
    for line in io::stdin().lines().map_while(Result::ok) {
        match line.to_lowercase().as_str() {
            "+" | "increment" => dispatch(&core, Event::Increment),
            "-" | "decrement" => dispatch(&core, Event::Decrement),
            "0" | "reset" => dispatch(&core, Event::Reset),
            _ => eprintln!("bad event; expected +, -, or 0"),
        }
        prompt();
    }
}
