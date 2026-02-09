# Rust Learning Path - Shell Project

Progress tracker for improving this codebase. Each item focuses on a specific
Rust concept. Fix them one by one, run `cargo build` / `cargo clippy` after each.

Total: 30 items across 8 phases, from beginner cleanup to expert-level patterns.

---

## Phase 1: Cleanup & Compiler Hygiene

Quick wins that teach you about Rust tooling and warnings.

- [ ] **1.1 Remove `#[allow(unused_imports)]`**
  - File: `src/main.rs:1`
  - The attribute is still present! All current imports are used, so just delete the `#[allow(...)]` line.
  - **Concept:** Rust warnings exist for a reason — listen to them.

- [X] **1.2 Remove unused dependencies from `Cargo.toml`** (it's part of codecrafters)
  - `bytes` is declared but never used anywhere in the code.
  - `anyhow::Context` is imported but never called either — remove the import for now (you'll need it later in Phase 3).
  - Run `cargo build` and confirm no warnings remain.
  - **Concept:** Keep `Cargo.toml` clean. Unused deps slow compilation.

- [x] **1.3 Fix `Pwd()` variant syntax**
  - File: `src/main.rs:32` — `Pwd()` should be `Pwd` (no parens).
  - A unit variant doesn't need empty parentheses. Update the match arms too.
  - **Concept:** Enum variant kinds — unit, tuple, struct.

- [x] **1.4 Run `cargo clippy` and understand every warning**
  - Don't just fix them — read the clippy lint documentation for each one.
  - Clippy will catch several issues from later phases. Note which ones.
  - **Concept:** Linting, Rust ecosystem tooling, `#[warn(...)]` vs `#[allow(...)]`.

- [x] **1.5 Run `cargo fmt` and add a `rustfmt.toml`**
  - Ensure consistent formatting. Try customizing a few options
    (e.g. `max_width`, `use_small_heuristics`, `imports_granularity`).
  - **Concept:** Community code style, config-driven tooling.

---

## Phase 2: Idiomatic Rust Patterns

The Rust way of writing things.

- [x] **2.1 Replace `match bool` with `if/else`**
  - File: `src/main.rs:89-97` — `match path == "~" { true => ..., false => ... }`
  - This is a code smell in Rust. Use a plain `if/else`.
  - The inner `match ... { false => ..., true => ... }` is even worse (inverted!). Fix that too.
  - **Concept:** `match` is for pattern matching, not boolean branching.

- [x] **2.2 Remove explicit `return` in match arm**
  - File: `src/main.rs:60` — `Command::Exit => return Some(0)`
  - All other arms fall through to `None` at the bottom. The `Exit` arm uses an
    early `return`. Consider restructuring so the match produces an `Option<u8>` directly.
  - **Concept:** Match arms as expressions, "everything is an expression" in Rust.

- [x] **2.3 Use `Path::display()` instead of `to_str().unwrap()`**
  - File: `src/main.rs:64` and `src/main.rs:80`
  - `to_str()` returns `None` on non-UTF-8 paths and you `.unwrap()` it.
  - `path.display()` implements `Display` and handles all paths safely.
  - **Concept:** Paths are not strings. `OsStr` vs `str` vs `OsString` vs `String`.

- [x] **2.4 Replace deprecated `std::env::home_dir()`**
  - File: `src/main.rs:91`
  - Deprecated since Rust 1.29. Read `$HOME` env var directly with `std::env::var("HOME")`,
    or use the `dirs` / `home` crate.
  - **Concept:** Deprecation warnings, finding alternatives, evaluating crates.

- [x] **2.5 Use iterator adapters in `os_command()`**
  - Replace the manual `for` loop + `continue` + early return with iterator chains:
    `filter_map`, `find`, `any`, `flat_map`.
  - **Concept:** Iterator combinators, functional style, lazy evaluation.

- [x] **2.6 Use `if let` / `let-else` where appropriate** (I prefer match in some cases)
  - Look for places where you match on a `Result` or `Option` but only care about
    one variant. `if let Some(x) = ...` or `let Some(x) = ... else { return }`.
  - `let-else` (stable since 1.65) is particularly useful for early returns.
  - **Concept:** Pattern matching ergonomics, `let-else` syntax.

---

## Phase 3: Error Handling

Replace every `.unwrap()` with proper error handling. This is the most
important phase for production Rust. Start with `anyhow` to learn propagation,
then hit its limits, then build custom errors with `thiserror`.

- [x] **3.1 ~~Fix `os_command()` — it panics on missing PATH dirs~~** *(fixed during 2.5)*
  - Already resolved: the iterator rewrite uses `metadata().is_ok_and(...)` which
    gracefully returns `false` for missing/unreadable PATH directories.
  - **Concept:** Partial failures, `Iterator::filter_map`, defensive programming.

- [ ] **3.2 Add `anyhow` and make `main()` return `anyhow::Result<()>`**
  - Add `anyhow` to `Cargo.toml`.
  - Change `main()` to `fn main() -> anyhow::Result<()>`.
  - Replace the `unwrap()` calls in `main()` (lines 16, 19) with `?`.
  - **Concept:** The `?` operator, `Result` propagation, `anyhow::Error` as a catch-all.

- [ ] **3.3 Make `execute()` return `anyhow::Result<Option<u8>>`**
  - Replace `unwrap()` calls in `handle_cd`, `handle_pwd`, `handle_system_command` with `?`.
  - Use `.context("what went wrong")` to add human-readable messages.
  - Wire up the main loop to handle all three outcomes:
    `Ok(Some(code))` → break, `Ok(None)` → continue, `Err(e)` → print error, continue.
  - Notice how easy this is — `anyhow` just works with `?` everywhere.
  - **Concept:** `anyhow::Context`, error propagation, recoverable vs fatal errors.

- [ ] **3.4 Hit the wall — try to match on `anyhow::Error`**
  - In your main loop you now print errors with `eprintln!("{e}")`. But what if you
    want different behavior for different errors? E.g. "command not found" vs I/O error.
  - Try to `match` or `downcast` an `anyhow::Error` to check what kind it is.
  - Notice how awkward this is — `anyhow` erases the type. You *can* downcast, but
    you lose compile-time exhaustiveness checking.
  - This is the motivation for custom error types.
  - **Concept:** Type erasure, `anyhow::Error::downcast`, limits of untyped errors.

- [ ] **3.5 Create a `ShellError` enum with `thiserror`**
  - Add `thiserror` to `Cargo.toml`.
  - Define a `ShellError` enum with variants for things that can go wrong:
    `Io(#[from] std::io::Error)`, `DirectoryNotFound(String)`,
    `HomeDirNotSet`, `CommandFailed(String)`, etc.
  - Use `#[error("...")]` for user-facing messages, `#[from]` for automatic conversions.
  - **Concept:** `thiserror`, `std::error::Error` trait, `From` impls, `#[error]` formatting.

- [ ] **3.6 Replace `anyhow::Error` with `ShellError` in `execute()`**
  - Change `execute()` and handler functions to return `Result<..., ShellError>`.
  - The `?` operator still works — `thiserror` generates `From<std::io::Error>` for you.
  - Now your main loop can `match` on the error if needed.
  - Keep `anyhow` in `main()` — your `ShellError` implements `std::error::Error`,
    so `anyhow` accepts it automatically via `From`. This is how they compose.
  - **Concept:** `thiserror` inside, `anyhow` at the edges, `From` trait composability.

- [ ] **3.7 Polish error messages**
  - Your errors should read like shell messages, not Rust internals.
  - `cd: /foo/bar: No such file or directory` is good. `Os error 2` is bad.
  - Review your `#[error("...")]` format strings. Are they user-friendly?
  - **Concept:** User-facing error messages, `thiserror` vs `anyhow` — when to use which.

---

## Phase 4: Type System & Traits

This is where Rust starts to feel powerful.

- [ ] **4.1 Implement `Display` for `Command`**
  - Implement `std::fmt::Display` so you can `println!("{}", cmd)`.
  - Useful for logging/debugging.
  - **Concept:** `Display` vs `Debug`, `std::fmt`, the `write!` macro.

- [ ] **4.2 Derive `Debug` for `Command`**
  - Add `#[derive(Debug)]` to the enum. Use `{:?}` and `{:#?}` formatting.
  - **Concept:** Derive macros, `Debug` trait, pretty-printing.

- [ ] **4.3 Implement `FromStr` for `Command`**
  - Replace `Command::new()` with a `FromStr` implementation so you can write
    `let cmd: Command = line.parse()?`.
  - Note: `FromStr` requires an owned type (no lifetimes) — this forces you to
    think about the ownership question from 5.3.
  - **Concept:** `FromStr`, standard trait conventions, parsing patterns.

- [ ] **4.4 Use newtypes for type safety**
  - Create `struct CommandName(String)` and `struct Args(Vec<String>)` instead of
    raw `&str` everywhere. This prevents mixing up command names and arguments.
  - **Concept:** Newtype pattern, zero-cost abstractions, type-driven design.

- [ ] **4.5 Explore `Cow<'a, str>` in practice**
  - Rewrite `Command` to use `Cow<'a, str>` for its string fields.
  - Understand when it borrows vs when it allocates. Benchmark both.
  - **Concept:** `Cow`, clone-on-write, avoiding unnecessary allocations.

---

## Phase 5: Project Structure & Modules

Everything is in one file. Time to organize.

- [ ] **5.1 Split into modules**
  - Create `src/command.rs` (or `src/command/mod.rs` with submodules).
  - Move `Command` enum, parsing, execution there.
  - Keep `main.rs` as just the entry point (REPL loop).
  - **Concept:** Module system, `mod` vs `use`, `pub` visibility, file layout.

- [ ] **5.2 Use visibility modifiers intentionally**
  - Mark things `pub`, `pub(crate)`, or private. Think about your public API surface.
  - What should other modules be able to access? What should be hidden?
  - **Concept:** Encapsulation, `pub(crate)`, `pub(super)`, API design.

- [ ] **5.3 Separate concerns: parsing vs execution**
  - The `Command` enum currently does both parsing (in `new()`) and execution (in `execute()`).
  - Consider splitting into a parser module and an executor module.
  - **Concept:** Separation of concerns, single responsibility, module boundaries.

---

## Phase 6: Testing

There are zero tests right now. A shell is very testable.

- [ ] **6.1 Add unit tests for command parsing**
  - Test that `Command::new("echo hello")` produces `Command::Echo("hello")`.
  - Test edge cases: empty input, whitespace-only, unknown commands.
  - Use `#[cfg(test)]` and `mod tests`.
  - **Concept:** `#[test]`, `assert_eq!`, `assert_matches!`, `cfg(test)`.

- [ ] **6.2 Add unit tests for `os_command()`**
  - Test that it finds real commands (like `ls`, `echo`).
  - Test that it returns `None` for nonexistent commands.
  - **Concept:** Testing functions with side effects, test environment.

- [ ] **6.3 Make the shell testable with dependency injection**
  - Currently the shell reads from real stdin and writes to real stdout.
  - Abstract I/O behind a trait: `trait ShellIO { fn read_line(&mut self) -> ...; fn write(&mut self, ...) -> ...; }`
  - In production use real stdio, in tests use `Vec<u8>` or `Cursor`.
  - **Concept:** Trait objects, `dyn Trait`, dependency injection, testability.

- [ ] **6.4 Write integration tests**
  - Create `tests/integration.rs`. Spawn your shell binary as a child process,
    send it commands via stdin, assert on stdout.
  - **Concept:** Integration tests in Rust, `tests/` directory, `Command::new(cargo_bin)`.

---

## Phase 7: Advanced Patterns

Expert-level Rust. These will stretch you.

- [ ] **7.1 Implement a command registry with trait objects**
  - Instead of a big `match`, define a `trait Executable { fn execute(&self, args: &[String]) -> Result<()>; }`.
  - Store commands in a `HashMap<String, Box<dyn Executable>>`.
  - **Concept:** Dynamic dispatch, `Box<dyn Trait>`, trait objects, object safety.

- [ ] **7.2 Compare with a generic/static dispatch approach**
  - Implement the same registry using an enum dispatch pattern or generics.
  - Benchmark both approaches. Understand the tradeoff.
  - **Concept:** Static vs dynamic dispatch, monomorphization, `enum_dispatch` crate.

- [ ] **7.3 Add signal handling**
  - Handle `Ctrl+C` (SIGINT) gracefully — don't kill the shell, just cancel the current line.
  - Handle `Ctrl+D` (EOF) to exit.
  - Look into the `signal-hook` or `ctrlc` crate, or raw `libc` signals.
  - **Concept:** Unix signals, unsafe FFI, crate evaluation, `unsafe` blocks.

- [ ] **7.4 Implement a simple job system with threads**
  - Support `&` at the end of a command to run it in the background.
  - Track background jobs, report when they finish.
  - **Concept:** `std::thread`, `Arc<Mutex<>>`, `JoinHandle`, concurrency primitives.

---

## Phase 8: Performance & Polish

Final boss territory.

- [ ] **8.1 Benchmark with `criterion`**
  - Add `criterion` as a dev dependency.
  - Benchmark command parsing, PATH lookup, the hot loop.
  - **Concept:** Benchmarking, `criterion` crate, avoiding benchmark pitfalls.

- [ ] **8.2 Profile with `cargo flamegraph`**
  - Generate a flamegraph of your shell running a sequence of commands.
  - Identify bottlenecks. Are you allocating where you don't need to?
  - **Concept:** Profiling, `perf`, flamegraphs, performance analysis.

- [ ] **8.3 Minimize allocations**
  - After profiling, reduce unnecessary `String` allocations.
  - Use `&str`, `Cow`, stack-allocated buffers where possible.
  - Consider `SmallVec` or `arrayvec` for small collections.
  - **Concept:** Allocation-aware programming, stack vs heap, zero-copy parsing.

---

## How to Use This

1. Pick an item, check the concept, try to fix it yourself first
2. Run `cargo clippy` and `cargo build` after each change
3. Mark items `[x]` when done
4. Phases are ordered by difficulty — do them in order
5. It's fine to stop and come back later, that's what this file is for
6. When stuck, ask me — I can explain the concept or review your attempt

### Suggested reading alongside this path
- **The Rust Book:** https://doc.rust-lang.org/book/
- **Rust by Example:** https://doc.rust-lang.org/rust-by-example/
- **Effective Rust:** https://www.lurklurk.org/effective-rust/
- **Rust API Guidelines:** https://rust-lang.github.io/api-guidelines/
