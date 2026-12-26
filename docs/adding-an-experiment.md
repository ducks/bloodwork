# Adding a Blood experiment

1. Choose a new three-digit ID and create experiments/ID-short-name.
   Copy the compact package layout from 003. Match the id and name in
   experiment.json. Define the hypothesis, timeout, limits, command and
   pinned reference. Validate with make schemas.
2. Supply a positive test. Default execution copies the directory to a
   new temporary package, then checks and tests it with a fresh store.
   Additional steps belong in src/experiments.rs. Keep invalid source
   outside the package as .fixture. First establish that its control passes.
3. Run make experiment ID=003 with your ID, inspect both streams and
   counters, then run make experiments. Add observed results with scope
   and reproduction details. Update the status table.
