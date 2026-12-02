mod core;

use leptos::{
    ev,
    html::{self, button, div, form, h1, header, input, output},
    prelude::*,
};

use crate::core::{Context, Event};

fn set_form(ctx: Context) -> impl IntoView {
    let input_value = RwSignal::new(0);
    form()
        .child((
            input().r#type("number").on(ev::input, move |event| {
                if let Ok(value) = event_target_value(&event).parse() {
                    *input_value.write_untracked() = value;
                }
            }),
            input().r#type("submit").value("Set"),
        ))
        .on(ev::submit, move |event| {
            event.prevent_default();
            ctx.update(Event::Set(input_value.get_untracked()));
        })
}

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
        div().child(buttons).child(set_form(ctx)),
    ));

    (header().child(h1().child("Example: Counter")), main)
}
