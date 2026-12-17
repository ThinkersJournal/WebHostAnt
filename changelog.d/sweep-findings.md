kind: Fix the two Medium findings of the portfolio sweep
---
`conformance::Profile` has a hand-written `Debug` (it prints the setting and whether a secret is set, and leaves the secret field out) instead of a derived one, so SEC-012 no longer needs a waiver for it. `.coderipper.toml`: the SEC-012 waivers for `ReadBack` and `Observed` now use the key CodeRipper reads (`<path>:<Type>`), the `Profile` waiver is removed, and SUP-017 is waived for `real-cloudflare.yml` with the reason (a registered machine with wrangler, not a GPU). No behaviour change beyond the text `Profile` prints.
