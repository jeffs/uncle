mod core;

use leptos::{
    ev,
    html::{self, button, div, h1, header, output},
    prelude::*,
};

use crate::core::{Context, Event};

#[must_use]
pub fn root() -> impl IntoView {
    let ctx = Context::new();
    let view = ctx.view();

    let buttons = [
        Event::Decrement,
        Event::Negate,
        Event::Reset,
        Event::Increment,
    ]
    .map(|event| {
        let ctx = ctx.clone();
        button()
            .child(format!("{event:?}"))
            .on(ev::click, move |_| ctx.update(event))
    });

    let main = html::main().child((
        output().child(move || view.get().output),
        div().child(buttons),
    ));

    (header().child(h1().child("Example: Counter")), main)
}
