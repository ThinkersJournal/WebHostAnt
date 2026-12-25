kind: claims censuses (docs/CLAIMS.md, README-CLAIMS.md, DOCS-CLAIMS.md); four tests for README claims that had none; a test for the no-healthy-site claim; README says a failed health check is always inside ApplyFailed
---
Docs and tests only. The README sentence on a failed health check said the ReadBackMismatch came inside ApplyFailed "when steps had run"; the host wraps it every time, so the sentence now says always.

Four README claims that had no test now have one (the printed Try-it text and `steps_applied == 3`; `secret` is `Some` only for `SetSecret`; `observe` is not called for an absent or foreign app; the default `finish_apply` succeeds). Each was shown to fail by hand when its code is broken.
