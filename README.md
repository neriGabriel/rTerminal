# rTerminal

A custom terminal for Windows and Linux, written in Rust. rTerminal wraps
system commands behind its own consistent command interface — starting as a
simple command executor and growing, over time, into a full interactive
terminal replacement.

## Idea

Most terminals just hand your input straight to the OS shell (`cmd`,
PowerShell, `bash`, ...) and let it sort out the syntax differences between
platforms. rTerminal instead defines its **own** command surface — one set of
commands that behave the same on Windows and Linux — and translates each one
into whatever the underlying OS actually needs. The goal is a terminal where
`create_folder` works identically whether it's backed by `mkdir` on Linux or
`New-Item` semantics on Windows, without the user needing to know or care
which.

## Status

Early development. Not yet usable for daily work.

## Roadmap

### Phase 1 — Command executor (current)

A single-shot CLI: run `rTerminal`, execute one command, exit. Commands are
passed as explicit flags:

```
rTerminal.exe -create_folder <name>
rTerminal.exe -delete_folder <name>
rTerminal.exe -create_file <name>
rTerminal.exe -delete_file <name>
rTerminal.exe -list_dir <path>
```

Goals for this phase:
- Establish a cross-platform command dispatch architecture (one Rust
  implementation per command, OS differences isolated behind it).
- Cover a small set of filesystem operations end to end.
- Consistent error handling and output formatting across commands.

### Phase 2 — Expanded command set

Grow the built-in command vocabulary (file/folder operations, process
listing, environment inspection, etc.) and add a passthrough mode for
running arbitrary native shell commands when no built-in command applies.

### Phase 3 — Interactive shell

Move from single-shot invocation to a persistent REPL: launch `rTerminal`
once and issue multiple commands against a running prompt, with command
history and better error recovery.

### Phase 4 — Terminal features

Quality-of-life features expected of a real terminal: configuration
(aliases, defaults), scripting support, colorized output, and packaging for
easy install on both platforms.

## Goal

Two things, in order: learn Rust deeply by building something with real
cross-platform, systems-level surface area (process execution, filesystem
differences, OS abstraction), and end up with a terminal tool that's
actually pleasant to use day to day.

## Building

```bash
cargo build          # debug build
cargo build --release
cargo run -- -create_folder example
```

## Platforms

Targeting Windows and Linux from the start; command implementations are
expected to diverge internally per-OS while keeping the same external
interface.
