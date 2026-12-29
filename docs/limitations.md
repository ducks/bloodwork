# Open limitations

- Blood is pre-alpha. Compiler source bootstrap, other CPU families,
  NixOS itself, browsers, native parallel task behavior and editor
  interaction were not tested. No production safety claim is warranted.
- All schedulers share Rust input validation. The internal Blood, Go, Python and Zig
  workers expect validated inputs. Candidate order statistics are independent,
  while several other public metrics are derived solely by replay.
  The observer scans outstanding events and may dominate large tests.
- A semantic failure in an external worker triggers at most 32 event deletion attempts.
  The reducer matches a short error category. Always inspect the smaller
  example. Crashes and timeouts keep the original case.
- Execution timings combine startup and work. No separate core timing,
  whole-process memory profiler, controlled hardware or confidence interval
  is provided. There is no comparable Rust incremental edit suite yet.
  Rust benchmark workers inherit the harness profile. Use make bench.
- Definitions are JSON with Rust procedures for nontrivial cases. Bundles
  require the matching analysis version. Stream capture assumes UTF-8 and
  replaces private home prefixes. Review before sharing. Process deadlines
  cover spawned workers. In-process algorithms rely on input bounds.
- The check suite validates local simulated evaluations only. Conditions
  B through E and private held-out evaluation remain design work.
- Hosted Actions execution remains unverified. See docs/nixos.md for
  reproduced packaging failures and workarounds.
