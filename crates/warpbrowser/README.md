<p align="center"><img src="assets/logo.png" width="560" alt="NeuGI WarpBrowser"></p>

# NeuGI WarpBrowser

The lightweight agent browser lane for MotherShip. Blood lineage kept and perfected: public pages to clean JSON, no JavaScript, no cookies, no login.

Part of the [NeuGI MotherShip Rust ecosystem](../../README.md).
Works alone, integrates totally and optionally:
[contract](../../docs/MOTHERSHIP.md).

```bash
cargo build --release
./target/release/warpbrowser fetch <url> [--text]
```

Measured 30 Dec 2026: 4.0 MB peak RSS live fetch, against 646 MB controlled Chrome and 23.8 MB for the Python prototype. Full record:
[MEASURED.json](../../MEASURED.json).
