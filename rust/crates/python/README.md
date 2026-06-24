# yggrs (Python)

Python bindings for [yggrs](https://github.com/Platob/yggrs) — Yggdrasil
optimized data access and timeseries trading analysis.

The heavy lifting lives in the pure-Rust `yggrs-core` crate; this package is a
thin [PyO3](https://pyo3.rs) wrapper that exposes it to Python.

## Build / install (local dev)

```bash
pip install maturin
cd rust/crates/python
maturin develop --release   # builds and installs into the active venv
```

## Usage

```python
import yggrs

print(yggrs.__version__)
print(yggrs.hello())
print(yggrs.simple_moving_average([1.0, 2.0, 3.0, 4.0], 2))
# [None, 1.5, 2.5, 3.5]
```

## Packaging

```bash
maturin build --release   # produces an abi3 wheel under target/wheels/
```
