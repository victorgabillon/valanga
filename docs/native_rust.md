# Native Rust Valanga

The independent `rust/` crate defines small game and value contracts with **no
third-party runtime dependencies**. Python installation and publication are
unchanged. Native version 0.1.0 is unpublished and requires Rust 1.99 or newer.

```bash
cargo test --manifest-path rust/Cargo.toml --offline
cargo clippy --manifest-path rust/Cargo.toml --offline --all-targets -- -D warnings
cargo fmt --manifest-path rust/Cargo.toml --check
```

The tests and doctests need only the installed Rust toolchain. The registry package
name is `algorhino-valanga`; the Rust import is `valanga`. `publish = false` protects
the initial local milestone. Cargo and Python versions are independent.

Read the [shared native contract](../specs/game-core-v1.md) for precise support and
the bilingual maintenance map. Atomheart supplies the first game and Anemone the
working search example; neither dependency is needed to use these contracts.
