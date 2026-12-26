# Source audit

See claims.json for the inventory. The current site https://blood-lang.org and
repository c4473be22efb01693214e179c9423f0e58a468b5 describe an evolving
compiler. The measured tool is the older v0.0.23 specified in docs/upstream.md.
No direct reproduction is claimed. See the following paths at that repository revision.

- compiler/query/dag.blood describes versioned tables and staged signatures.
  compiler/drive/cli_parse.blood exposes verdict-cache controls. Check JSON
  reports definitions. Test choices identify dependency cones, cached verdicts
  and engines. Neither gives a comparable Rust module count.
- docs/compiler-workflow.md describes workspace-local identity inside the
  external store, pruning and cache overrides. We disable daemon opt-in and
  automatic toolchain selection. No editor server is measured.
- bench/blood-test/README.md separates profiling from wall time and offers
  rival suites. The pinned CLI advertises --self-profile-json and trace files.
  Leave these off during latency trials. Test help exposes VM, native, dev,
  release and BLOOD_NO_VERDICT_CACHE. Default test engine selection is retained.
- Open-list inspection surfaced https://github.com/anomalyco/blood/issues/6724
  on bench PMU comparisons and https://github.com/anomalyco/blood/pull/6716
  on pruning. We use neither bench saved comparisons nor shared cache pruning.
