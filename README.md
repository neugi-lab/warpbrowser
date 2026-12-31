<p align="center"><img src="crates/warpbrowser/assets/logo.png" width="720" alt="NeuGI WarpBrowser"></p>

<p align="center"><b>4.0 MB to read a page. Controlled Chrome peaks at 646 MB.</b></p>

# NeuGI WarpBrowser

Rust lane of the [NeuGI ship ecosystem](https://github.com/neugi-lab/ship-ecosystem).
Fetches public pages and returns clean JSON: title, text, links, SHA-256.
No JavaScript, no cookies, no login, by design. Private addresses refused
before any socket opens.

Measured 30 Dec 2026: example.com 200 in 724 ms, 4.0 MB peak RSS,
2.0 MB stripped binary with TLS roots, ecosystem tests 15 of 15 green.
Full record in [MEASURED.json](MEASURED.json).

```bash
cargo build --release
./target/release/warpbrowser fetch https://example.com
./target/release/warpbrowser fetch https://example.com --text
```

Part of [MotherShip](https://www.neugi.com/#mothership), private Indonesian
AI that lives in the office. Built by NeuGI, Jakarta, since July 2025.
Founder/CEO: Rangga Prayoga Hermawan, rangga@neugi.com.
More at [neugi.com](https://neugi.com). MIT, NeuGI team.
