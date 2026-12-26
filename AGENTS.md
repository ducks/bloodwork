# Working on Bloodwork

Investigate the cost of correctness. No result is owed to any language.

- Start with README.md, nix develop and make setup. Run make doctor.
  Rust lives in src, fixtures in experiments, delivery inputs and the Blood
  implementation in workloads/icecream. Read SPEC.md before changing either
  scheduler. Keep replay independent from candidate internals.
- Verify syntax and features against the **pinned release** in docs/upstream.md
  and nix/blood.nix. Consult its docs/guide, skills/blood/SKILL.md and
  compiler tests. Confirm with blood check, blood test and an actual build.
  Never silently select HEAD or let the compiler fetch another toolchain.
- Each experiment has experiment.json, package.blood and source. Follow
  docs/adding-an-experiment.md. Keep negative fixtures isolated. Match
  the intended diagnostic. Keep failed, unavailable and timed-out runs.
- Add benchmark definitions to benchmarks/suites.json and execution logic
  in src/bench.rs. For adapters follow docs/adding-a-language.md. Document
  changes in workload or methodology and mark affected earlier results
  incompatible. Never fabricate, cherry-pick or infer unobserved measurements.
- Fast checks are make fmt-check, make lint and make test-rust. Run make ci,
  nix flake check and make compare FLAGS="--generate 100 --seed 42" for
  comprehensive coverage. Use make bench-smoke before longer runs.
- Keep results local. Review docs/research-integrity.md before publication.
  Preserve unknowns and label simulated evaluations. Never execute untrusted
  submissions in this harness. Never send external messages or push without
  explicit permission. Use git merge --no-ff when merging.

BW-002 uses studies/BW-002/study.json and src/pressure. Run make pressure-demo
and make pressure-export before changing the generator or report. Validate
the export with python3 scripts/validate-pressure.py. Keep TMPDIR outside
checkouts. Record changed measurement semantics and invalidate affected
comparisons. Never combine failures, warmups and measured durations.
