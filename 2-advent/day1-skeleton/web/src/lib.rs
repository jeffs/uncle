mod core;

use leptos::{
    ev,
    html::{self, h1, h2, header, output, section, span, textarea},
    prelude::*,
};

use shared::Event;

use crate::core::Context;

fn input_textarea(ctx: Context) -> impl IntoView {
    let node = NodeRef::new();
    textarea()
        .node_ref(node)
        .autofocus(true)
        .on(ev::input, move |event| {
            ctx.update(Event::Input(event_target_value(&event)));
        })
}

fn row(label: &'static str, child: impl IntoView) -> impl IntoView {
    html::label()
        .class("row")
        .child((span().child((label, ":")), child))
}

#[must_use]
pub fn root() -> impl IntoView {
    let ctx = Context::new();
    let view = ctx.view();

    let main = html::main().child((
        section()
            .child(h2().child("Input"))
            .child(input_textarea(ctx)),
        section()
            .child(h2().child("Output"))
            .child(row("Floor", output().child(move || view.get().floor))),
    ));

    (header().child(h1().child("2015 Day 1")), main)
}
