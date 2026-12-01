use shared::{Core, Effect, Event, ViewModel};

/// `u128` to multiply a `u64` without risk of overflow.
const WIDTH: u128 = 200;

fn render(view: &ViewModel) {
    let [Some(&max), Some(&last)] = [view.path.iter().max(), view.path.last()] else {
        return;
    };
    let [last, max] = [last, max].map(u128::from);
    let indent = (last * WIDTH / max)
        .try_into()
        .inspect_err(|e| eprintln!("error: computing indent: {e}"))
        .unwrap_or_default();
    println!("{last:12} |{:*>indent$}", '*');
}

fn process_effect(core: &Core, effect: Effect) {
    match effect {
        Effect::Render(_) => render(&core.view()),
        Effect::RenderFrame(mut request) => match core.resolve(&mut request, ()) {
            Ok(effects) => process_effects(core, effects),
            Err(error) => eprintln!("resolving RenderFrame: {error}"),
        },
    }
}

fn process_effects(core: &Core, effects: impl IntoIterator<Item = Effect>) {
    for effect in effects {
        process_effect(core, effect);
    }
}

fn dispatch(core: &Core, event: Event) {
    process_effects(core, core.process_event(event));
}

fn main() {
    env_logger::init();
    for arg in std::env::args().skip(1) {
        let arg = arg.parse().expect("bad arg");
        let core = Core::new();
        dispatch(&core, Event::Start(arg));
    }
}
