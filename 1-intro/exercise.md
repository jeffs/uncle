1. Clone the [repo](https://github.com/jeffs/uncle) or download the zip file; e.g:

    git clone https://github.com/jeffs/uncle

2. Install or update [Rust](https://rustup.rs/); e.g.:

    rustup update

3. Install the WebAssembly compiler back end:

    rustup target add wasm32-unknown-unknown

4. Install [Trunk](https://trunk-rs.github.io/trunk/), the WASM bundler; e.g.:

    cargo install just

5. Optionally install [Just](https://github.com/casey/just/blob/master/README.md#packages), the task runner; e.g.:

    cargo install just

Useful commands:

```sh
# Clone the repo.
git clone git@github.com:jeffs/uncle
git clone https://github.com/jeffs/uncle.git

# Fork and clone the repo.
gh repo fork jeffs/uncle --clone

# Download and unpack the repo contents without cloning.
curl -LSfs -O https://github.com/jeffs/uncle/archive/refs/heads/main.zip
unzip main.zip
mv uncle-main uncle

# Install Rust, ONLY if you don't have it already.
# (On Windows, run `rustup-init.exe`.)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Update Rust.
rustup update

# Install Just and Trunk:
cargo install just trunk
```
