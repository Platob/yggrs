# yggrs (Rust)

Rust implementation of **yggrs** — Yggdrasil optimized data access and
timeseries trading analysis.

## Layout

This is a Cargo workspace split so the core stays pure Rust and the Python
binding is an optional, thin layer on top:

```
rust/
├── Cargo.toml              # workspace manifest
└── crates/
    ├── core/               # yggrs-core — pure Rust, no Python dependency
    │   └── src/
    │       ├── lib.rs
    │       └── timeseries.rs
    └── python/             # yggrs — PyO3 bindings + maturin packaging
        ├── pyproject.toml
        └── src/lib.rs
```

### Why this split?

- **`yggrs-core`** holds all real logic and tests. It has no Python coupling,
  so it is reusable from other Rust crates, C FFI, or WASM.
- **`yggrs`** (the `python` crate) only re-exports core functions via PyO3.
  Adding a feature = implement + test in `core`, then expose one wrapper here.

## Build & test (Rust)

```bash
cd rust
cargo build --workspace
cargo test  --workspace
cargo clippy --workspace --all-targets
cargo fmt
```

## Build the Python library

The Python package is built with [maturin](https://www.maturin.rs):

```bash
pip install maturin
cd rust/crates/python
maturin develop --release   # build + install into the active venv
python -c "import yggrs; print(yggrs.hello())"
```

See [`crates/python/README.md`](crates/python/README.md) for details.
