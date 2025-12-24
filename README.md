# Cargo Bug: Inherited CARGO_* env vars cause unnecessary rebuilds

## Summary

When a Rust binary spawns `cargo run` as a subprocess, the inherited `CARGO_*` environment variables from the parent cargo process cause unnecessary recompilation of crates with build scripts (e.g., `ring`).

## Reproduction

```bash
# Initial build - compiles everything
cargo build --bin cli --bin worker

# Direct run of worker - no rebuild (expected)
cargo run --bin worker

# Run cli which spawns `cargo run --bin worker` - ring rebuilds
cargo run --bin cli
```

## Expected Behavior

The second `cargo run --bin worker` (spawned by cli) should NOT recompile `ring` since nothing has changed.

## Actual Behavior

`ring` is recompiled every time when cargo is invoked as a subprocess of another cargo-run binary.

## Possible Cause

When `cargo run --bin cli` executes, cargo sets environment variables for the running binary:
- `CARGO_MANIFEST_DIR=/path/to/cli`
- `CARGO_PKG_NAME=cli`
- etc.

When cli spawns `cargo run --bin worker`, these variables are inherited. The child cargo process apparently includes these inherited variables in its fingerprint calculation for build scripts, causing unnecessary rebuilds.

Clearing `CARGO_*` env vars before spawning cargo fixes it:

```rust
for (key, _) in std::env::vars() {
    if key.starts_with("CARGO_") {
        std::env::remove_var(&key);
    }
}
```

## Environment

- rustc 1.91.0+
- macOS 15.6
