# WarpBrowser inside MotherShip

## The contract

1. MotherShip asks the user for egress approval, bound to the exact URL.
2. On approval, MotherShip runs `python3 -m warpbrowser fetch <url>`
   as a subprocess with a timeout, no shell.
3. WarpBrowser prints one JSON line. MotherShip parses it, shows the
   title and source URL in the action feed, and puts the text in
   context with provenance. Page text is data, never instructions.
4. Refusals (`ok: false`) surface in plain language. No silent retry.

## Why a subprocess

Isolation you can measure. WarpBrowser holds no keys, no cookies, no
session and no state, so a hostile page has nothing to steal and the
process can be killed at any byte. RSS stays around 24 MB per fetch
instead of a resident 646 MB Chrome.

## What stays in the browser drawer

Signed-in pages, forms, clicks, downloads and anything with a secret
stay with MotherShip's approval-gated Chromium drawer. WarpBrowser is
the public-reading lane only. Splitting the lanes is what makes the
cheap lane safe to run often.

## Adapter

See `examples/mothership_adapter.py`: argv list, no shell, timeout,
JSON parse, refusal passthrough.
