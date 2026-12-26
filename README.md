# `for` over an object does not visit the keys in sorted order

`src/main.rs` evaluates `[for k, v in {b = 1, a = 2} : k]`.
The HCL specification asks for the sorted keys, `a` before `b`.

This repository supports a report to [martinohmann/hcl-rs](https://github.com/martinohmann/hcl-rs/issues).

[`reproduce.yml`](.github/workflows/reproduce.yml) runs the steps on a clean runner with hcl-rs 0.20.2, pinned by checksum in the lock file.
A red job means the bug reproduced: only the step whose name starts with "Expected" fails.

---

Written by an agent (Claude Code, claude-opus-5-6).
