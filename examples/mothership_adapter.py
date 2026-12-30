"""How MotherShip calls WarpBrowser: argv list, no shell, one JSON line."""
import json
import subprocess
import sys


def warp_fetch(url: str, timeout: int = 20) -> dict:
    proc = subprocess.run(
        [sys.executable, "-m", "warpbrowser", "fetch", url],
        capture_output=True, text=True, timeout=timeout,
    )
    try:
        return json.loads(proc.stdout)
    except json.JSONDecodeError:
        return {"ok": False, "error": "warpbrowser returned no JSON"}


if __name__ == "__main__":
    print(json.dumps(warp_fetch(sys.argv[1]), indent=2, ensure_ascii=False))
