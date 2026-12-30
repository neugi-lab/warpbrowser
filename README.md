<p align="center"><img src="assets/logo.svg" width="180" alt="WarpBrowser dotted warp ring"></p>

# NeuGI WarpBrowser

**The lightweight agent browser lane for [MotherShip](https://github.com/neugi-lab/mothership).**

An agent reading a public page does not need a desktop browser.
WarpBrowser fetches one page, extracts the readable signal, and hands
MotherShip clean JSON: title, text, links, status, timing.

No JavaScript. No cookies. No login. No forms. Nothing executed.

## Rust lane

WarpBrowser juga tersedia sebagai Rust lane di [ship-ecosystem](https://github.com/neugi-lab/ship-ecosystem/tree/main/crates/warpbrowser) (`crates/warpbrowser`, sebelumnya `mothership-rust`). Logo di atas adalah logo baru Rust lane tersebut, disinkronkan dari `crates/warpbrowser/assets/logo.svg`. Rust lane terukur sekitar 4.0 MB peak RSS:

```sh
cargo build --release -p warpbrowser
./target/release/warpbrowser fetch https://example.com --text
```

Repo ini tetap lane Python (24 MB); keduanya memakai kontrak yang sama: URL publik masuk, JSON bersih keluar.

## Why: the RSS bill

MotherShip's own Windows reaudit (v0.10.7, full load) measured the
controlled Chrome at **646 MB** peak working set, against **162 MB**
for everything else combined. The browser was 80% of the ship.

WarpBrowser's fetch process measured **23.8 MB** max RSS across three
live fetches (30 Dec 2026). That is roughly **27x lighter** than the
controlled Chrome it replaces for public-page reading, and it brings a
MotherShip station from about 808 MB to about 186 MB.

<p align="center"><img src="assets/rss.svg" width="860" alt="RSS comparison: Chrome 646 MB, MotherShip core 162 MB, WarpBrowser 24 MB"></p>

| Process | Peak RSS | Source |
| --- | ---: | --- |
| Controlled Chrome, 10 processes | 646 MB | MotherShip reaudit v0.10.7 |
| MotherShip core, no browser | 162 MB | MotherShip reaudit v0.10.7 |
| WarpBrowser fetch | 23.8 MB | maxrss, 3 fetches, 30 Dec 2026 |
| MotherShip + WarpBrowser | about 186 MB | sum of the two rows above |

## Use it

```bash
git clone https://github.com/neugi-lab/warpbrowser
cd warpbrowser
PYTHONPATH=src python3 -m warpbrowser fetch https://example.com
PYTHONPATH=src python3 -m warpbrowser fetch https://example.com --text
```

Output is one JSON object: `ok`, `url`, `final_url`, `status`, `title`,
`text`, `links`, `bytes_read`, `elapsed_ms`, `truncated`.
Refusals are JSON too, with a plain reason and exit code 2.

Python 3.10+, standard library only. Nothing to install.

## Safety is the product

- `http` and `https` only. Credentials in URLs are refused.
- Loopback, private, link-local, reserved and `.local` destinations are
  refused before any socket opens, and redirects are re-checked.
- Behind an egress proxy, name resolution happens at the proxy;
  literal private and local destinations are still refused here.
- Response capped at 2 MB and 15 seconds. Content types allowlisted
  to HTML and plain text.
- Scripts, styles, forms and iframes never reach the agent's context.

WarpBrowser reads public pages. It deliberately cannot log in, hold a
session, or submit anything. Tasks that need a signed-in browser stay
with MotherShip's approval-gated browser drawer. That boundary is a
feature: the cheap lane can never touch a secret.

## MotherShip integration

MotherShip calls WarpBrowser as a subprocess and parses one JSON line.
Egress stays behind MotherShip's approval card; WarpBrowser itself
holds no keys, no cookies and no state. Full wiring, the approval
contract, and a working adapter live in
[docs/MOTHERSHIP.md](docs/MOTHERSHIP.md) and
[examples/mothership_adapter.py](examples/mothership_adapter.py).

## Roadmap to GO

WarpBrowser is a NeuGI product lane, in beta, actively updated.
Open source lives in beta and gets perfected in public. The gates
between this beta and a default-on MotherShip lane are written down,
owned, and measured in [docs/ROADMAP.md](docs/ROADMAP.md):
soak, egress audit, profile isolation, and a real-device check.
A NO-GO on any gate means find the fix that turns it GO, not shelve
the lane.

## License

MIT. Built by NeuGI, [neugi.com](https://neugi.com).
