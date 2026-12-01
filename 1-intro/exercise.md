1. Clone the [repo](https://github.com/jeffs/uncle) or download the zip file; e.g.:

       git clone https://github.com/jeffs/uncle

2. Install [Rust](https://rustup.rs/) through rustup, if you don't have it already.
   The first `cargo` command you run in this repo installs Rust 1.100.1 and its WebAssembly target automatically.

3. Install [cargo-binstall](https://github.com/cargo-bins/cargo-binstall), which downloads prebuilt binaries.
   On macOS:

       brew install cargo-binstall

   On Linux and Windows, follow the [installation instructions](https://github.com/cargo-bins/cargo-binstall#installation).

4. Install [Trunk](https://trunk-rs.github.io/trunk/), the WASM bundler, and [Just](https://github.com/casey/just/blob/master/README.md#packages), the task runner:

       cargo binstall just trunk

5. Run the first day1-skeleton:

       cd uncle/2-advent/day1-skeleton
       just dev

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

# Install cargo-binstall on macOS.
brew install cargo-binstall

# Install Just and Trunk.
cargo binstall just trunk
```
