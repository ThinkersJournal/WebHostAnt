kind: Security: programs are no longer started through `cmd /C` on Windows
---
`ProcessRunner` ran the program through `cmd /C` on Windows, so a `&`, `|` or `%` in a setting value or app id ran as a command; fixed. The program
is now looked up in the absolute folders of the `PATH` and started directly, relying on the standard library's escaping of batch-file arguments
(fixed in Rust 1.77.2). An argument holding a control character is refused. A program that is not found is now an error from `run`, not a failed
`Output`. No version with the flaw was published (crates.io holds only the 0.0.0 placeholder). Checked by a Windows test that sends such values
through a `.cmd` file shaped like npm's and asserts that each arrives as written and no second command runs.
