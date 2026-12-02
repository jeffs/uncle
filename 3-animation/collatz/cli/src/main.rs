use shared::{Core, Effect, Event};

struct Context {
    core: Core,
    /// Terminal width, in columns.
    ///
    /// `u128` to multiply a `u64` without risk of overflow.
    width: u128,
}

fn render(ctx: &Context) {
    let view = ctx.core.view();
    let [Some(&max), Some(&last)] = [view.path.iter().max(), view.path.last()] else {
        return;
    };
    let [last, max] = [last, max].map(u128::from);
    let width = ctx.width.saturating_sub(14); // Leave room for number and separator.
    let indent = (last * width / max)
        .try_into()
        .inspect_err(|e| eprintln!("error: computing indent: {e}"))
        .unwrap_or_default();
    println!("{last:12} |{:*>indent$}", '*');
}

fn process_effect(ctx: &Context, effect: Effect) {
    match effect {
        Effect::Render(_) => render(ctx),
        Effect::RenderFrame(mut request) => match ctx.core.resolve(&mut request, ()) {
            Ok(effects) => process_effects(ctx, effects),
            Err(error) => eprintln!("resolving RenderFrame: {error}"),
        },
    }
}

fn process_effects(ctx: &Context, effects: impl IntoIterator<Item = Effect>) {
    for effect in effects {
        process_effect(ctx, effect);
    }
}

fn dispatch(ctx: &Context, event: Event) {
    process_effects(ctx, ctx.core.process_event(event));
}

fn main() {
    env_logger::init();

    let (start, width) = match &std::env::args().skip(1).collect::<Vec<_>>()[..] {
        [start] => (start.parse().expect("parsing start"), 100),
        [start, width] => (
            start.parse().expect("parsing start"),
            width.parse().expect("parsing width"),
        ),
        _ => {
            eprintln!("usage: collatz-cli START [WIDTH]");
            std::process::exit(1);
        }
    };

    let ctx = Context {
        core: Core::new(),
        width,
    };

    dispatch(&ctx, Event::Start(start));
}
