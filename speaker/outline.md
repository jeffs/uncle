# Outline

These are notes for the speak. Pay no attention to the man behind the curtain! Move along, nothing to see here.

## README

`../1-intro/README.md`

## Crux Counter

```sh
cd ~/git/crux/examples/counter/apple
just run

cd ~/git/crux/examples/counter/web-leptos
just run
```

## Simplified Counter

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
  + Builder API; make some changes
  + Functions merely *construct* components; rendering is reactive
  + `IntoView`; isn't RPIT great?
- Counter CLI

## Advent 2015, Day 1

Challenge:

- ```sh
  cd ../2-advent/day1-skeleton
  ```
- <https://adventofcode.com/2015/day/1>
- web, shared, your code here
- Your code here; go ahead!
  + This is mainly to get you comfortable working in such an app

Aside:

- CLI: `echo '(((' | cargo run`
- logging: `log`, `env-logger` and `console-log`, `web-sys`. 
- lint: `allow_attributes`, `indexing_slicing`
- `rust-toolchain.toml`
- Trunk; Just vs. xtask; `~/git/sites/app/crates/matchess/web/Trunk.toml`
- Multiple workspaces sharing `target/`: `../.cargo/config.toml`

Solution:

- ```sh
  cd ../2-advent/day1-solution
  ```
- The app keeps working offline
- Did anybody use a fold, or alternative solution?
