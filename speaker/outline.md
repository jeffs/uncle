# Outline

These are notes for the speaker. Pay no attention to the man behind the curtain! Move along, nothing to see here.

## 1. Intro

`../1-intro/README.md`

Crux Counter:

```sh
cd ~/git/crux/examples/counter/apple
just run

cd ~/git/crux/examples/counter/web-leptos
just run
```

Simplified Counter:

```sh
cd ~/git/uncle/1-intro/counter
```

- `../1-intro/counter/shared/src/app.rs` -- TEA
- `../1-intro/counter/web/src/main.rs` -- logging
- `../1-intro/counter/web/src/core.rs` -- boundary
  + Core wraps App and Model, e.g. for time-travel debugging
  + `process_event --> update --> process_effects`
- `../1-intro/counter/web/src/lib.rs`
  + Callbacks, ownership, signals
- Functions merely *construct* components; rendering is reactive
  + `IntoView`; isn't RPIT great?
- Builder API.
  + No need for special `for`; isn't that glorious?
  + Fancy lists do need [keys](https://docs.rs/leptos/latest/leptos/control_flow/fn.For.html).
  + Make some changes.
- Counter CLI: `cargo run -p counter-cli`

## 2. Advent 2015, Day 1

Challenge:

- ```sh
  cd ../../2-advent/day1-skeleton
  ```
- <https://adventofcode.com/2015/day/1>
- web, shared, your code here
- Your code here; go ahead!
  + This is mainly to get you comfortable working in such an app
- Extra credit: Do part 2!

Aside:

- CLI: `echo '(((' | cargo run -p day1-skeleton-cli`
- logging: `log`, `env_logger` and `console_log`, `web-sys`.
- lint: `allow_attributes`, `indexing_slicing`
- `rust-toolchain.toml`
- Trunk; Just vs. xtask; `~/git/sites/app/crates/matchess/web/Trunk.toml`
- Multiple workspaces sharing `target/`: `../.cargo/config.toml`

Solution:

- ```sh
  cd ../day1-solution
  ```
- The app keeps working offline
- Did anybody use a fold, or alternative solution?

## 3. Animation

Collatz:

- Explain conjecture
- Demo 670617279
- Show **controlled input**

Challenges:

- ```sh
  cd ../../3-animation/day1-skeleton/
  ```
- Control the input -- Just like Collatz
- Add a progress bar -- Not possible in Collatz!
- Fix the O(N²) `.max()`-per-frame
- Add a CLI
- Use the Crux [`Time` capability][time] to normalize the animation to steps per millisecond, rather than steps per frame.

[time]: https://github.com/redbadger/crux/blob/master/crux_time/README.md

Aside:

- `row` is effectively a component that takes a child.
  + Tuples of views are views, even nested!
  + "Properties" are parameters. The builder API remains glorious.
- Animation is a whole thing, but the idea is to add an Effect for rAF
  + `RenderFrameOperation`, `OperationKind::Request`
  + `Command::request_from_shell(..).then_send`
  + `request_animation_frame`, `resolve`
- `fn collatz` is very similar to our earlier `fn solve`, but it's a single step
  + The loop, in `advance`, is fancy to accommodate dynamic speed
- CLI
  ```sh
  cd ../collatz/cli
  cargo run 670617279 $(tput cols)| bat -pl C
  ```
