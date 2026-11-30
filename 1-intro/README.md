# 1 - Introduction

Hello, Rust Unconf 2026!

## WHO

Me: **Jeff Schwab**, a freelance software engineer in NYC. Learn more at [unbuggy.com](https://unbuggy.com/).
<!-- availability -->

You: **Rustaceans** (or aspiring Rustaceans) who want to build portable, fast, interactive applications with rock solid core logic.

## WHAT

**A workshop.** I'll give you quick walk-throughs of various topics, then for each, offer you a coding exercise with an existing skeleton. The exercises are optional, and while folks work on them we can discuss related subjects.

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
  <!-- machine code, algebraic data types -->

## WHY

Because **interactivity matters**. Humans are messy, fickle beasts with varying sets of abilities. Computers give us access to almost unlimited rigor and precision, but only to the extent that UI can close the loop between our minds and our machines.

<!-- Leptos because portability, interop. Rust because interop; e.g., a GPUI shell would be straightforward. -->
