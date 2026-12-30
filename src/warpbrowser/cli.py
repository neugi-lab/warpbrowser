"""Command line: warpbrowser fetch <url> [--text]"""
from __future__ import annotations

import argparse
import json
import sys

from . import __version__
from .core import WarpRefused, fetch


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(prog="warpbrowser",
        description="Lightweight agent browser for NeuGI MotherShip. Public pages only.")
    parser.add_argument("--version", action="version", version=f"warpbrowser {__version__}")
    sub = parser.add_subparsers(dest="command", required=True)
    fetch_cmd = sub.add_parser("fetch", help="fetch one public page as JSON")
    fetch_cmd.add_argument("url")
    fetch_cmd.add_argument("--text", action="store_true", help="print readable text only")
    fetch_cmd.add_argument("--max-chars", type=int, default=20000)
    args = parser.parse_args(argv)
    try:
        page = fetch(args.url)
    except (WarpRefused, OSError) as exc:
        print(json.dumps({"ok": False, "error": str(exc)}))
        return 2
    if args.text:
        print(page.title)
        print(page.text[: args.max_chars])
    else:
        data = page.to_dict()
        data["text"] = data["text"][: args.max_chars]
        data["ok"] = True
        print(json.dumps(data, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
