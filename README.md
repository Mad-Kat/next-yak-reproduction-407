# next-yak #407 — Minimal Reproduction

This repository demonstrates the behavior difference between `swc_core` 31.x and 32.x in a tiny WASM test, reproducing (and showing the fix for) [DigitecGalaxus/next-yak issue 407](https://github.com/DigitecGalaxus/next-yak/issues/407)

In short:

- On `swc_core` 31.x (branch `main`), the test asserts the buggy output and therefore PASSES (bug still reproduces).
- On `swc_core` 32.x (branch `bug-fixed-with-v32`), upstream fixed the behavior, so the same test now FAILS (the bug no longer reproduces).

## Branches and pinned versions

- `main`
  - `swc_core = 31.1.0`
  - `swc_ecma_parser = 19.0.1`
  - Expected: test PASSES (bug present)

- `bug-fixed-with-v32`
  - `swc_core = 32.0.5`
  - `swc_ecma_parser = 20.0.0`
  - Expected: test FAILS (bug fixed upstream)

All other dependencies are pinned to exact versions for determinism (see `Cargo.toml`).

## What the test does

See `src/lib.rs`, test `_test_debug_transform_direct`.

- It builds a small TS(X) snippet and runs it through SWC via `swc_core::binding_macros::wasm::compiler().process_js` with default `Options`.
- The returned result is serialized, and the test inspects the `code` field.
- The expected string encodes the "buggy" output from `swc_core` 31.x.
  - Therefore, on `main` (31.x) the test passes.
  - On `bug-fixed-with-v32` (32.x) the output has changed (fixed), so the assertion fails.

## Prerequisites

- Rust (stable)
- WASM target: `rustup target add wasm32-unknown-unknown`
- Node.js 18+ (Node is used by the wasm test runner)
- `wasm-pack` (install with `cargo install wasm-pack` or your package manager)

The build also uses `getrandom` in a WASM context. We set the JS backend explicitly via `RUSTFLAGS` in the commands below.

## How to run

Run on each branch with the same command to compare results.

1. On `swc_core` 31.x (bug present → test passes):

```bash
# Switch to the reproduction branch with swc_core 31.x
git switch main

# Ensure the wasm target exists (one-time)
rustup target add wasm32-unknown-unknown

# Run the test under Node with the JS getrandom backend
RUSTFLAGS='--cfg getrandom_backend="wasm_js"' wasm-pack test --node
```

Expected: the test PASSES.

2. On `swc_core` 32.x (bug fixed → test fails):

```bash
# Switch to the branch that pins swc_core 32.x
git switch bug-fixed-with-v32

# Run the same test
RUSTFLAGS='--cfg getrandom_backend="wasm_js"' wasm-pack test --node
```

Expected: the test FAILS, showing the upstream change that fixes the issue.

## Troubleshooting

- Switching branches and seeing odd build cache behavior: try `cargo clean` and rerun the commands.

## Notes

- The dependencies (including `getrandom = 0.3.3` with `features = ["wasm_js"]`) are pinned for reproducibility.
- The reproduction is intentionally written so that the assertion matches the 31.x output; the failure on 32.x indicates the fix.
