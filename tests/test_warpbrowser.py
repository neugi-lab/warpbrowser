import sys, unittest
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))
from warpbrowser.core import WarpRefused, extract, validate_url

class GuardTests(unittest.TestCase):
    def test_refuses_loopback_and_private(self):
        for url in ("http://127.0.0.1/", "http://10.0.0.5/", "http://[::1]/",
                    "http://localhost:8766/", "file:///etc/passwd",
                    "https://user:pass@example.com/"):
            with self.assertRaises(WarpRefused, msg=url):
                validate_url(url, resolve=False)
    def test_accepts_public_shape(self):
        self.assertEqual(validate_url("https://example.com/a", resolve=False),
                         "https://example.com/a")

class ExtractTests(unittest.TestCase):
    def test_title_text_links_no_script(self):
        title, text, links = extract(
            "<title>Hi</title><p>Hello <b>warp</b></p>"
            "<script>secret()</script><a href='/x'>x</a>",
            "https://example.com/")
        self.assertEqual(title, "Hi")
        self.assertIn("Hello warp", text)
        self.assertNotIn("secret", text)
        self.assertEqual(links[0]["href"], "https://example.com/x")

if __name__ == "__main__":
    unittest.main()
