# Roadmap: beta to default-on

Owner: Beto (build), Zeto (security QC), Leto (coordination).
Rule: a NO-GO gate gets a fix that turns it GO. Nothing gets shelved
without a root cause, an alternative path, and measured evidence.

| Gate | Evidence required | Expiry |
| --- | --- | --- |
| RSS soak | 4 hour soak, 3 profiles, RSS stays under 64 MB | 31 Dec 2026 |
| Egress audit | SSRF suite: redirects, DNS rebinding shape, proxy mode | 31 Dec 2026 |
| MotherShip wiring | Approval card bound to URL, action feed entry, refusal UX | next MotherShip beta |
| Readability quality | 50 public pages, title/text/link extraction scored | next MotherShip beta |
| Real device | Fetch from a phone-paired station, plain-language errors | next MotherShip beta |

Login and secret handling stay out of WarpBrowser permanently.
That is a design boundary, not a missing feature.
