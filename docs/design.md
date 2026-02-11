# Design Notes

- Kernel is a modular monolith: subsystems are separate crates with well-defined APIs.
- Rust is the primary language; `unsafe` is isolated and documented.
- x86_64 is the first target with a path to riscv64 later.
- Userspace is minimal at first (hello-world + fork/exec + tmpfs).
