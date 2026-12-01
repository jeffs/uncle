# 1 - Introduction

Hello, Rust UnConf 2026!

**FIRST, DO THIS:**

```sh
git clone https://github.com/jeffs/uncle
cargo install just trunk
```

Then, make sure you can run the `counter` example:

```sh
cd 1-intro/counter
just dev
```

# What are we doing here?

We're learning about Crux and Leptos!

[Crux](https://redbadger.github.io/crux/) is “a framework for building cross-platform applications.”

- Wrap a portable *core* in platform-specific *shells*.
- Crux supplies code generation for several platforms.
- Crux declares interfaces for *capabilities* such as HTTP and storage.

[Leptos](https://leptos.dev/) is “a cutting-edge Rust framework for the modern web.”

- Extremely full-featured:
  + Client and Server Side Rendering (CSR and SSR)
  + Server functions (like Next.js)
  + Client-side routing
  + JSX-like syntax (via macro)
  + Islands Architecture
  + Not a component library, but libraries do exist, e.g. [thaw](https://thawui.vercel.app/components/combobox)
- We'll be focused on a subset:
  + Client Side Rendering
  + Builder syntax

  
[Rust](https://rust-lang.org/) is “a language empowering everyone to build reliable and efficient software.”

- Do the right thing fast.

- **Portability**
  + Wrap a portable core in platform-specific *shells*.
  + Abstract *capabilities* such as HTTP and storage.
  + Generate types and FFI bindings for Swift, Kotlin, C#, etc.

- **Testability**
  + *Enumerate* inputs and outputs.
  + *Isolate* side effects.


, the portable, testable application framework; and Leptos, the full-featured, signal-oriented web UI framework.

Each project is its own Cargo workspace, so open a project directory such as `uncle/1-intro/counter` in your editor, not the repo root; rust-analyzer finds no workspace at the root.

## WHO

Me: **Jeff Schwab**, a freelance software engineer in NYC. Learn more at [unbuggy.com](https://unbuggy.com/).

You: **Rustaceans** (or aspiring Rustaceans) who want to build portable, fast, interactive applications with rock solid core logic.

## WHAT

**A workshop on portable UI development.** We'll walk through various topics, and as we go, I'll offer you a few short coding exercises with starter skeletons. The exercises are optional, and while folks work on them we can discuss related subjects.

## WHEN and WHERE

The workshop: **Here and now.**

The application framework: **Any time, any place.** Or at least, all major platforms, now and in the foreseeable future.

The UI framework: **The Web**, and containers like Tauri and Electron.

The semantic lessons: **Where and whenever** human/computer interaction must be backed by cold hard logic.

## HOW

**Crux**, **Leptos**, and **Rust**.

[Crux](https://redbadger.github.io/crux/) is “a framework for building cross-platform applications with better testability, higher code and behavior reuse, better safety, security, and more joy from better tools.”

- **Portability**
  + Wrap a portable core in platform-specific *shells*.
  + Abstract *capabilities* such as HTTP and storage.
  + Generate types and FFI bindings for Swift, Kotlin, C#, etc.

- **Testability**
  + *Enumerate* inputs and outputs.
  + *Isolate* side effects.

[Leptos](https://leptos.dev/) is “a cutting-edge Rust framework for the modern web.” It supports the features you would expect from a modern web framework:

- Client and Server Side Rendering (CSR and SSR)
- Server functions, integrated with popular web servers such as Axum
- JSX-like `view` macro syntax
- async support including `spawn_local` and `Suspense`
- Flow control components such as `ErrorBoundary` and `Show`
- Selective hydration via *islands*
- Client-side routing

In this workshop, we'll focus on:

- Fine-grained reactivity
- Lightweight signals and other reactive sources
- Rust native builder syntax

[Rust](https://rust-lang.org/) is “a language empowering everyone to build reliable and efficient software.”

- Do the right thing fast.
- Think, communicate, and reason clearly.

## WHY

Because **interactivity matters**. Humans are messy, fickle beasts with varying sets of abilities. Computers give us rigor and precision, but only to the extent that UI can close the loop between mind and machine.
