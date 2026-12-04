# DO THIS FIRST!

First, clone this repo:

    git clone https://github.com/jeffs/uncle.git

Then, install [Trunk], and optionally [Just]:
    
    cargo install trunk

Or, use `cargo-binstall`; e.g., on macOS:

    brew install cargo-binstall
    cargo binstall trunk

Now, build the first sample project:

    cd uncle/1-intro/counter/web
    trunk build

[Trunk]: https://trunk-rs.github.io/trunk/
[Just]: https://github.com/casey/just/blob/master/README.md
