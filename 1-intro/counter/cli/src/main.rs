use std::io::{self, IsTerminal, Write};

use counter_shared::{Core, Effect, Event, ViewModel};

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
    if !io::stdin().is_terminal() {
        return;
    }
    print!("\nevent> ");
    if io::stdout().flush().is_err() {
        std::process::exit(1);
    }
}

fn process_line(core: &Core, line: &str) {
    if let Ok(value) = line.parse() {
        dispatch(core, Event::Set(value));
        return;
    }
    for c in line.chars() {
        match c {
            '+' => dispatch(core, Event::Increment),
            '-' => dispatch(core, Event::Decrement),
            '0' => dispatch(core, Event::Reset),
            'n' => dispatch(core, Event::Negate),
            _ => eprintln!("bad event; expected +, -, or 0"),
        }
    }
}

fn main() {
    let core = Core::new();
    render(&core.view());
    prompt();
    for line in io::stdin().lines().map_while(Result::ok) {
        process_line(&core, &line);
        prompt();
    }
}
