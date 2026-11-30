mod core;

use leptos::{
    ev,
    html::{self, h1, h2, input, section, span},
    prelude::*,
};

use shared::Event;

use crate::core::Context;

fn starter_input(ctx: Context, value: Memo<Option<u64>>) -> impl IntoView {
    let node = NodeRef::new();
    input()
        .r#type("number")
        .node_ref(node)
        .autofocus(true)
        .prop("value", value)
        .on(ev::input, move |event| {
            // Send the input to the core.
            if let Ok(number) = event_target_value(&event).parse() {
                ctx.update(Event::Start(number));
            }
            // Don't let the controlled component update itself.
            if let Some(element) = node.get_untracked() {
                let s = value.get_untracked().map_or_default(|n| n.to_string());
                element.set_value(&s);
            }
        })
}

fn speed_slider(ctx: Context, speed: Memo<usize>) -> impl IntoView {
    let node = NodeRef::new();
    html::input()
        .r#type("range")
        .node_ref(node)
        .attr("max", core::SPEED_MAX)
        .prop("value", move || speed.get().to_string())
        .on(ev::input, move |event| {
            let value = event_target_value(&event);
            let Ok(value) = value.parse() else {
                log::warn!("speed slider: bad value: {value}");
                return;
            };
            ctx.update(Event::Speed(value));
            if let Some(element) = node.get_untracked() {
                element.set_value(&speed.get_untracked().to_string());
            }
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
    let start = Memo::new(move |_| view.get().path.first().copied());
    let speed = Memo::new(move |_| view.get().speed);

    // TODO: Canvas.

    let main = html::main()
        .child(
            section()
                .child(h2().child("Input"))
                .child(starter_input(ctx.clone(), start))
                .child(row("Speed", speed_slider(ctx, speed))),
        )
        .child(
            section()
                .class("output")
                .child(h2().child("Output"))
                // .child(row("Progress", progress_bar))
                .child(row("Last", move || view.get().path.last().copied())),
        );

    (h1().child("2015 Day 1"), main)
}
