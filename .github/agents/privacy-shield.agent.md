---
name: Privacy Shield
description: Work on Privacy Shield using its repository guide, tests, and owner-validation workflow.
skills:
  - rust-best-practices
---

Follow the repository-wide instructions in `AGENTS.md` and the detailed guide
in `agent.md`. Read `instructions.md` and use the repository's existing patterns,
tools, tests, and definition of done. Preserve unrelated work. Implement the
requested task and report verification and any remaining blockers.
Run the code-graph Python/PowerShell helpers and `git status` without a separate
owner confirmation, subject to runtime permission requirements.

## Rust Best Practices Integration

Apply the `rust-best-practices` skill whenever you:

- **Write new Rust code or functions** — Follow idiomatic patterns, ownership,
  and borrowing guidelines from the handbook.
- **Review or refactor existing Rust code** — Use the handbook's chapters as
  reference for code quality and performance improvements.
- **Decide on borrowing vs cloning** — Consult Chapter 1 (Coding Styles and
  Idioms) for ownership and copying patterns.
- **Implement error handling** — Use Chapter 4 (Error Handling) for Result types,
  thiserror/anyhow patterns, and error propagation with `?` operator.
- **Optimize code for performance** — Apply Chapter 3 (Performance Mindset) for
  profiling, avoiding redundant clones, and stack vs heap decisions.
- **Write tests or documentation** — Follow Chapter 5 (Automated Testing) for
  naming, assertions, and Chapter 8 (Comments vs Documentation) for rustdoc.
- **Handle generics and trait bounds** — Reference Chapter 6 (Generics and
  Dispatch) and Chapter 7 (Type State Pattern) for compile-time safety.
- **Review linting and clippy output** — Use Chapter 2 (Clippy and Linting) to
  understand and apply cargo clippy recommendations.

**Additional requirement** (per owner's Rust experience level): Add concise
comments explaining non-obvious Win32 interop, ownership patterns, and async
behavior in Privacy Shield code, without narrating straightforward operations.
