<p align="center"><img src="assets/logo.png" width="720" alt="NeuGI WarpBrowser"></p>

<p align="center"><b>4.0 MB to read a page. Controlled Chrome peaks at 646 MB.</b></p>

# NeuGI WarpBrowser

The lightweight agent browser lane of the
[NeuGI Ship Ecosystem](https://github.com/neugi-lab/ship-ecosystem). An AI agent that needs to read
a public page does not need a full browser: no JavaScript engine, no
cookies, no login session, no 646 MB resident set. WarpBrowser
fetches the page and returns clean JSON: title, text, links, and a
SHA-256 of what was read. **161 times lighter** than the controlled
Chrome it replaces, measured, not estimated.

Built for the local-first agent stack from
[NeuGI](https://neugi.com): offices on low-cost laptops, data that
stays in the building, and a human approval gate before anything
leaves the ship.

## Measured, 30 Dec 2026

<p align="center"><img src="assets/rss.svg" width="860" alt="Peak RSS: controlled Chrome 646 MB, WarpBrowser 4.0 MB, ShipVoyage 3.1 MB, ShipDock 2.6 MB, PoD 2.4 MB"></p>

| Proof | Result |
| --- | --- |
| Live fetch, example.com | **200 in 724 ms**, title extracted, **4.0 MB** peak RSS |
| Private address guard | `127.0.0.1` refused with exit code 2, before any socket opens |
| Binary size, stripped | **2.0 MB**, TLS roots included |
| Ecosystem test suite | **15 of 15 green** (`cargo test --release`) |
| Controlled Chrome it replaces | **646 MB** peak RSS |
| Earlier Python prototype | 23.8 MB peak RSS, same job |

Full record in [MEASURED.json](https://github.com/neugi-lab/ship-ecosystem/blob/main/MEASURED.json).

## Run it alone

```bash
cargo build --release
./target/release/warpbrowser fetch https://example.com
./target/release/warpbrowser fetch https://example.com --text
```

One JSON object out. Page text is data for the agent, never
instructions. Refusals are plain JSON with `ok: false` and a reason
a non-technical user can read.

## Run it with MotherShip: total, and optional

WarpBrowser is a lane of [MotherShip](https://github.com/neugi-lab/mothership),
not a dependency of it. Alone, it is a small CLI. Plugged in, the
same binary runs under the ship's contract:

- **Egress approval is exact.** The human approves the exact URL.
  A changed byte is a new approval.
- **Argv only.** MotherShip never builds a shell string for the lane.
- **Secrets never cross.** Secret-shaped environment keys are
  scrubbed before the fetch process starts.
- **Proof is signed.** What was read carries a hash, and PoD can
  record it in a signed manifest.
- **Composes with the fleet.** ShipVoyage uses WarpBrowser to verify
  a published site from outside, right after launch.

## Designed limits, stated plainly

Public pages only: no JavaScript, no cookies, no login, by design.
That is the security model, not a missing feature. Signed-in
browsing stays in MotherShip's approval-gated drawer, where a human
watches. WarpBrowser handles the reading an agent does all day, at
4.0 MB a time.

## Roadmap: funded milestones

- **Month 1:** public benchmark table on low-cost laptop hardware.
- **Month 2:** bundled into the MotherShip one-line installer.
- **Month 4:** outside verification of relay-published sites as a
  standard launch step.

Lane artwork by Rangga Prayoga Hermawan, Founder/CEO of NeuGI,
Jakarta, since July 2025. rangga@neugi.com. Identity: navy `#070d1f`, orange `#ff7a1a`, bone `#f5f0e6`.

MIT, NeuGI team. More at [neugi.com](https://neugi.com).
