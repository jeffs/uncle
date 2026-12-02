# Counter example

Simple counter example, with tests, to help get started with Crux.

This is a stripped down version of the official Crux [counter] example.

[counter]: https://github.com/redbadger/crux/tree/master/examples/counter

The `shared` directory is a crate that implements the shared Crux core. It defines:

- `Event` enumerates *inputs* to the application
- `Effect` enumerates *outputs* of the application
- `Model` holds the *state* of the application
- `ViewModel` holds a *representation* of the application state
- `App` code to coordinate all of the above

The `web` crate is a sample *shell* that uses Leptos to host the app in a web browser. See the official examples for shells targeting various other platforms, including iOS/macOS using SwiftUI and Android using Kotlin.

To run the test suite:

```sh
cargo test
```

To start the dev server:

```sh
just dev
```
