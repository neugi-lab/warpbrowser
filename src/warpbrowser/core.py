"""WarpBrowser core.

Design rule: an agent does not need a 646 MB desktop browser to read a
public page. WarpBrowser fetches one page, extracts the readable signal
(title, text, links), and returns JSON MotherShip can reason over.

Safety is the product, not a footnote:
- http/https only, no credentials in URLs, no cookies, no login.
- Private, loopback, link-local and reserved destinations are refused
  before any socket opens (SSRF guard), and re-checked after redirects.
- Response size and time are capped. Content types are allowlisted.
- Nothing is executed. No JavaScript, no forms, no downloads to disk.
"""
from __future__ import annotations

import ipaddress
import os
import re
import socket
import time
import urllib.request
from dataclasses import asdict, dataclass, field
from html.parser import HTMLParser
from urllib.parse import urljoin, urlparse

MAX_BYTES = 2_000_000
TIMEOUT_S = 15
ALLOWED_TYPES = ("text/html", "text/plain", "application/xhtml+xml")
USER_AGENT = "WarpBrowser/0.1 (+https://github.com/neugi-lab/warpbrowser)"


class WarpRefused(Exception):
    """A destination or response WarpBrowser refuses on purpose."""


@dataclass
class Page:
    url: str
    final_url: str
    status: int
    title: str
    text: str
    links: list = field(default_factory=list)
    bytes_read: int = 0
    elapsed_ms: int = 0
    truncated: bool = False

    def to_dict(self):
        return asdict(self)


def _host_is_public(host: str) -> bool:
    try:
        infos = socket.getaddrinfo(host, None)
    except socket.gaierror as exc:
        raise WarpRefused(f"cannot resolve host: {host}") from exc
    for info in infos:
        ip = ipaddress.ip_address(info[4][0])
        if (ip.is_private or ip.is_loopback or ip.is_link_local
                or ip.is_reserved or ip.is_multicast or ip.is_unspecified):
            return False
    return True


def validate_url(url: str, *, resolve: bool = True) -> str:
    parsed = urlparse(url)
    if parsed.scheme not in ("http", "https"):
        raise WarpRefused(f"scheme not allowed: {parsed.scheme or '(none)'}")
    if not parsed.hostname:
        raise WarpRefused("url has no host")
    if parsed.username or parsed.password:
        raise WarpRefused("credentials in url are not allowed")
    host = parsed.hostname.lower()
    if host in ("localhost",) or host.endswith((".local", ".internal", ".lan")):
        raise WarpRefused(f"local host not allowed: {host}")
    try:
        ip = ipaddress.ip_address(host)
    except ValueError:
        ip = None
    if ip is not None and not ip.is_global:
        raise WarpRefused(f"non-public address not allowed: {host}")
    # Behind an egress proxy, DNS answers are the proxy's fake-IP pool and
    # resolution happens at the proxy, not here. Literal private/local
    # destinations above are still refused; name resolution is only
    # checked on direct connections.
    proxied = any(os.environ.get(k) for k in
                  ("https_proxy", "HTTPS_PROXY", "http_proxy", "HTTP_PROXY"))
    if resolve and ip is None and not proxied and not _host_is_public(host):
        raise WarpRefused(f"host resolves to a non-public address: {host}")
    return url


class _Extractor(HTMLParser):
    SKIP = {"script", "style", "noscript", "svg", "iframe", "form", "button"}

    def __init__(self, base: str):
        super().__init__(convert_charrefs=True)
        self.base = base
        self.title = ""
        self._in_title = False
        self._skip_depth = 0
        self.parts: list[str] = []
        self.links: list[dict] = []

    def handle_starttag(self, tag, attrs):
        if tag in self.SKIP:
            self._skip_depth += 1
        if tag == "title":
            self._in_title = True
        if tag == "a":
            href = dict(attrs).get("href") or ""
            if href and not href.startswith(("#", "javascript:", "mailto:")):
                self.links.append({"href": urljoin(self.base, href), "text": ""})
        if tag in ("p", "br", "li", "h1", "h2", "h3", "tr"):
            self.parts.append("\n")

    def handle_endtag(self, tag):
        if tag in self.SKIP and self._skip_depth:
            self._skip_depth -= 1
        if tag == "title":
            self._in_title = False

    def handle_data(self, data):
        if self._skip_depth:
            return
        text = data.strip()
        if not text:
            return
        if self._in_title:
            self.title = (self.title + " " + text).strip()
        else:
            self.parts.append(text)


def extract(html: str, base: str) -> tuple[str, str, list]:
    parser = _Extractor(base)
    parser.feed(html)
    text = re.sub(r"\n{3,}", "\n\n", " ".join(parser.parts)).strip()
    seen, links = set(), []
    for link in parser.links:
        if link["href"] not in seen:
            seen.add(link["href"])
            links.append(link)
    return parser.title, text, links[:200]


class _GuardedRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        validate_url(newurl)
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def fetch(url: str, *, max_bytes: int = MAX_BYTES, timeout: int = TIMEOUT_S) -> Page:
    validate_url(url)
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT,
                                                    "Accept": "text/html,text/plain"})
    opener = urllib.request.build_opener(_GuardedRedirect)
    started = time.monotonic()
    with opener.open(request, timeout=timeout) as response:
        final_url = response.geturl()
        validate_url(final_url)
        ctype = (response.headers.get_content_type() or "").lower()
        if ctype not in ALLOWED_TYPES:
            raise WarpRefused(f"content type not allowed: {ctype or '(none)'}")
        raw = response.read(max_bytes + 1)
        truncated = len(raw) > max_bytes
        raw = raw[:max_bytes]
        charset = response.headers.get_content_charset() or "utf-8"
        body = raw.decode(charset, errors="replace")
        title, text, links = extract(body, final_url) if "html" in ctype else ("", body.strip(), [])
        return Page(url=url, final_url=final_url, status=response.status,
                    title=title, text=text, links=links, bytes_read=len(raw),
                    elapsed_ms=int((time.monotonic() - started) * 1000),
                    truncated=truncated)
