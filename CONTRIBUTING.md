# Contributing

Enter nix develop, run make setup and make test-rust, then run make ci
before submitting a change. Keep patches focused. State the question,
expected result and actual outcome. For compiler regressions include a
small package, exact build fingerprint, command, exit and sanitized
diagnostic. Keep credentials and local runs out of patches.

Read docs/research-integrity.md and the relevant protocol first. Describe
every change in measurement semantics and which comparisons become
invalid. Update schemas with compatibility notes for format changes.
Use git merge --no-ff for merges. Contributions are under MIT.
