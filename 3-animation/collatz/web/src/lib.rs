mod core;
mod plot;

use leptos::{
    ev,
    html::{self, canvas, h1, h2, header, input, output, section, span},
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
            // We need the element, in order to control it.
            let Some(element) = node.get_untracked() else {
                return;
            };

            // Let the user clear the field to type a new number.
            //
            // We have to `check_validity` because this input has type `number`.
            // Numeric inputs let the user enter garbage (non-digits), but in
            // that case, the element's `value` is empty.
            let text = event_target_value(&event);
            if text.is_empty() && element.check_validity() {
                return;
            }

            // Send the input to the core.
            if let Ok(number) = text.parse() {
                ctx.update(Event::Start(number));
            }

            // Don't let the controlled component update itself.
            let s = value.get_untracked().map_or_default(|n| n.to_string());
            element.set_value(&s);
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

/// Returns a canvas that plots the path whenever it changes.
fn path_canvas(path: Memo<Vec<u64>>) -> impl IntoView {
    let node = NodeRef::new();
    Effect::new(move || {
        let path = path.get();
        if let Some(element) = node.get() {
            plot::draw(&element, &path);
        }
    });
    canvas().node_ref(node)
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
    let path = Memo::new(move |_| view.get().path);

    let main = html::main().child((
        section()
            .child(h2().child("Input"))
            .child(starter_input(ctx.clone(), start))
            .child(row("Speed", speed_slider(ctx, speed))),
        section()
            .child(h2().child("Output"))
            .child(path_canvas(path))
            .child(row(
                "Last",
                output().child(move || view.get().path.last().copied()),
            )),
    ));

    (header().child(h1().child("Collatz")), main)
}
