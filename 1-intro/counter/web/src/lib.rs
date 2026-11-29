mod core;

use leptos::{
    ev,
    html::{self, button, div, h1, p},
    prelude::*,
};

use crate::core::{Context, Event};

#[must_use]
pub fn root() -> impl IntoView {
    let ctx = Context::new();
    let view = ctx.view();

    let buttons = [Event::Decrement, Event::Reset, Event::Increment].map(|e| {
        let ctx = ctx.clone();
        button()
            .child(format!("{e:?}"))
            .on(ev::click, move |_| ctx.update(e))
    });

    let main = html::main().child((
        p().class("output").child(move || view.get().output),
        div().child(buttons),
    ));

    (h1().child("Example: Counter"), main)
}
