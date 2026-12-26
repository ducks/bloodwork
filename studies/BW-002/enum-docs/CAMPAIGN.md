# Large enum documentation workload

Protocol set before timing. Test whether the guarded path reduces warm
check latency with the full standard library and 96 modules consuming
the enum. No prediction for cold or unchanged checks.

Use two development builds of 65572218369cb110259629c04a216f6f2ea23d91,
one with enum.patch. Each has a separate full standard store. Use the
standard BW-002 profile with explicit overrides in campaign.sh. Run in
control, candidate, candidate, control order. Each session starts fresh,
performs a cold and a no-op check, then makes six successive one-digit
documentation edits (0000 through 0006) in the hub. Run with query
profiling off. No additional warmups. At each revision the harness
also builds and executes the program using a separate validation store.

All 96 modules match the hub's Adjustment enum in the first transform.
Odd inputs get a bias of two and even inputs a bias of one. The Rust
generator computes the expected result independently. Keep unsuccessful
runs. Compare only complete sessions with identical sources, compiler
answers, diagnostics and validated outputs. Pair sessions 1 with 2 and
4 with 3, by edit index. Report per-session medians and the median of
paired control minus candidate check durations. Retain every sample.
Serial edits share state, so twelve pairs are not twelve independent
replications. The original minimal driver probe remains separate.
