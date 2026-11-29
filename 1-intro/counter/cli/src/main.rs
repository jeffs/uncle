use std::io::{self, Write};

use shared::{Effect, Event};

type Core = shared::Core<shared::App>;

fn process_effect(core: &Core, effect: &Effect) {
    match effect {
        Effect::Render(_) => println!("{}", core.view().output),
    }
}

fn dispatch(core: &Core, event: Event) {
    for effect in core.process_event(event) {
        process_effect(core, &effect);
    }
}

fn prompt() {
    print!("counter> ");
    if io::stdout().flush().is_err() {
        std::process::exit(1);
    }
}

fn main() {
    let core = Core::new();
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
