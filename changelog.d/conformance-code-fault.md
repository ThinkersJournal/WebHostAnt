kind: Tests: a fake fault for code that is never recorded
---
New `fake::Fault::CodeNotRecorded` (a deploy-code step reports success and records no version) and a test that the conformance suite reports "changed code is redeployed, and read back". Kills the mutant that removes that check (re-run: 6 of 8 mutants of `changed_code_is_redeployed` caught). The other 19 survivors of the 12-16 mutation run in `conformance.rs` are independent re-checks of what `Host` already verifies, so no broken adapter can trip them while `Host` is correct; they are listed in the PR.
