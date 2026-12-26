# Compatibility matrix

| Target | Evidence | Prerequisites |
|---|---|---|
| x86_64 Linux | Official archive and patched Nix compiler run locally | Upstream lists glibc 2.27+, Clang 16+, Haswell or Zen and newer |
| aarch64 Linux | Release and flake mapping only | Same libc and Clang floors, upstream lists Graviton2 or Pi 5 and newer |
| aarch64 Darwin | Release and flake mapping only | macOS 15+, Xcode CLI tools per upstream |
| Windows x86_64 | Experimental release, no harness port | Unix process groups currently required |
| wasm32-wasip1 | BW-009 compiled and executed | wasm-ld and WASI runtime |

The upstream BLOOD_CPU=generic knob affects generated code. We did
not validate running the packaged compiler on older CPUs. Use doctor
to inspect CPU features. A detected version does not certify a working
linker or runtime. Check with BW-001 and BW-009.

### Observations at 0.0.23

BW-002 declares std.sys.Fs in size. The entry point requests host
services while the test provides MemFs in lexical scope. Missing,
empty and malformed inputs return 25. BW-003 uses std.sim.SimClock
and SimClockStore. The test advances by one millisecond through
coincident deadlines. BW-004 seed zero failed at 535 rows and shrank
to 1. Both the deliberate bug and its replay must fail an assertion.
The corrected formula passes the same seed. BW-006 uses virtual time,
checks the winning arm and join, then observes defer cleanup on a
cancelled sibling after another hits a timeout.

BW-007 accepts the literal 100 at a Percent boundary. The separate
101 return is a static contract_violation_static. Dynamic .check
returns None outside bounds for quantity, capacity, retry, battery
and percent. Unchecked dynamic construction and arbitrary constraint
propagation remain untested.

BW-010 preserves the JSON envelope. Diagnostics are strings within
its diagnostics array. The table records explicit source excerpts
and actionable textual hints observed manually, without a quality score.

| Case | Reason | File and position | Expected and actual types | Excerpt | Hint |
|---|---|---|---|---|---|
| Type | type_mismatch | yes | yes | yes | no |
| Return | type_mismatch | yes | yes | no | no |
| Service | service_wiring | yes | n/a | yes | yes |
| Move | use_after_move | yes | n/a | yes | yes |
| Arguments | argument_arity_mismatch | yes | counts | yes | yes |
| Refinement | contract_violation_static | yes | bounds | yes | yes |
| Unknown | unbound_name | yes | no | yes | no |

Inspect the current raw messages before relying on a hint. The runner
checks the reason and exit status and keeps new wording as evidence.
