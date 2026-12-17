kind: Tests: fake faults for a host that loses state after the read-back
---
New `fake::Fault::ForgetsAfterReadBack` and `ForgetsProgress` and builder `FakeTarget::already_holding`, with tests that the conformance suite reports the re-plan after a code deploy, the second plan after an apply, the second plan with a domain, the repeated steps after a partial apply, and an "empty" target that already holds the app. Also CI: the portfolio workflow is pinned at coderipper v0.52.4. No behaviour change in the library.
