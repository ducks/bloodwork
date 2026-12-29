ID ?= 001
RUN ?= latest
TASK ?= 004-fifo-queue
FLAGS ?=
ifndef BLOOD_VERIFY
export PATH := $(CURDIR)/.tools:$(PATH)
endif
export BLOOD_TOOLCHAIN := local
export BLOOD_TOOLCHAIN_AUTO := 0
export BLOOD_CALLS := off
BW = cargo run --quiet --locked --offline --
OPT = cargo run --release --quiet --locked --offline --
.PHONY: help doctor setup build release test test-rust test-blood test-go test-python test-zig check fmt fmt-check lint clean experiments experiment icecream compare verify bench bench-smoke report eval-dry-run ci docker-build docker-test dist schemas
help: ## Show targets. Use FLAGS for additional CLI options
	@awk -F ':.*## ' '/^[a-z-]+:.*## /{printf "%-18s %s\n",$$1,$$2}' Makefile
	@echo "BW-002 targets: $(addprefix pressure-,$(PRESSURE_CASES))"
setup: ## Provision locked dependencies (network)
	bash scripts/setup.sh
doctor: ## Inspect host and tools
	$(BW) doctor
build: ## Build CLI
	cargo build --locked --offline
release: ## Optimize CLI
	cargo build --locked --release --offline
test-rust: ## Run offline Rust tests
	cargo test --locked --workspace --offline
test-blood: experiments ## Run all Blood probes and scheduler tests
	@cache=$$(mktemp -d) && trap 'rm -rf "$$cache"' EXIT && cd workloads/icecream/blood && BLOOD_CACHE_DIR="$$cache" blood test
test-go: ## Run offline Go scheduler tests
	cd workloads/icecream/go && GOTOOLCHAIN=local GOPROXY=off GOWORK=off CGO_ENABLED=0 go test ./...
test-python: ## Run Python scheduler tests
	python3 -B -m unittest discover -s workloads/icecream/python
test-zig: ## Run Zig scheduler tests
	@cache=$$(mktemp -d) && trap 'rm -rf "$$cache"' EXIT && ZIG_GLOBAL_CACHE_DIR="$$cache/global" ZIG_LOCAL_CACHE_DIR="$$cache/local" zig test workloads/icecream/zig/main.zig
test: test-rust test-blood test-go test-python test-zig ## Run language tests
check: ## Type check Rust
	cargo check --workspace --locked --offline
fmt: ## Format Rust, Go and Zig
	zig fmt workloads/icecream/zig
	gofmt -w workloads/icecream/go
	cargo fmt --all
fmt-check: ## Check Rust, Go and Zig formatting
	zig fmt --check workloads/icecream/zig
	files=$$(gofmt -l workloads/icecream/go) && test -z "$$files"
	cargo fmt --all --check
lint: ## Clippy and shellcheck
	cargo clippy --workspace --offline --locked --all-targets -- -D warnings
	shellcheck scripts/*.sh
clean: ## Remove project build output only
	rm -rf target dist
experiments: ## Run all experiments
	$(BW) experiments run --all $(FLAGS)
experiment: ## Run one experiment (ID=002)
	$(BW) experiments run $(ID) $(FLAGS)
icecream: ## Run first scenario, optionally FLAGS='--language blood --trace'
	$(BW) workloads run icecream $(FLAGS)
compare: ## Differential test all scenarios
	$(BW) workloads compare icecream $(FLAGS)
verify: ## Replay invariants and explore bounded model
	$(BW) verify icecream
bench: ## Full sequential benchmark run (expensive)
	$(OPT) bench run $(FLAGS)
bench-smoke: ## Single validated runtime sample per language
	$(OPT) bench run --smoke $(FLAGS)
report: ## Render a saved report (RUN=latest)
	$(BW) report $(RUN) $(FLAGS)
eval-dry-run: ## Exercise mock evaluator (TASK=004-fifo-queue)
	$(BW) eval dry-run $(TASK) --language blood
schemas: build ## Validate JSON schemas and sample outputs
	python3 scripts/validate.py
ci: fmt-check lint test schemas verify compare bench-smoke eval-dry-run ## Local continuous integration
docker-build: ## Build Linux Rust image
	docker build -t bloodwork:local .
docker-test: ## Run reference verification without networking
	docker run --rm --network none bloodwork:local verify icecream
dist: release ## Package host CLI, inputs and checksum
	@set -eu; name=bloodwork-$$(target/release/bloodwork version)-$$(rustc -vV | awk '/^host:/{print $$2}'); \
	mkdir -p dist; stage=$$(mktemp -d dist/.pack.XXXXXXXX); trap 'rm -rf "$$stage"' EXIT; \
	mkdir "$$stage/$$name"; cp target/release/bloodwork "$$stage/$$name/"; \
	cp -r rust-toolchain.toml Cargo.* flake.* nix src experiments benchmarks workloads evaluations schemas LICENSE README.md docs studies "$$stage/$$name/"; \
	tar czf dist/$$name.tar.gz -C "$$stage" "$$name"; (cd dist && sha256sum $$name.tar.gz > $$name.tar.gz.sha256)

PREVIEW_PORT ?= 8765
.PHONY: pages preview
pages: ## Package the static site for GitHub Pages
	python3 scripts/pages.py
preview: pages ## Serve the Pages build at http://127.0.0.1:8765/bloodwork/
	python3 -m http.server $(PREVIEW_PORT) --bind 127.0.0.1 --directory dist/pages

# Public accession BW-002. PROFILE names a campaign or a logical size.
PROFILE ?= smoke
SEED ?= 42
PRESSURE = $(BW) study
PARGS = $(if $(filter microscopic small medium large enormous pathological multi-million,$(PROFILE)),--project-size $(PROFILE),--profile $(PROFILE)) --seed $(SEED) $(if $(LANGUAGE),--language $(LANGUAGE)) $(if $(EDITS),--edits $(EDITS)) $(if $(TOPOLOGY),--topology $(TOPOLOGY)) $(if $(EDIT),--edit $(EDIT)) $(FLAGS)
PRESSURE_CASES = baseline paper-cut comments revisions surgery scaling topology stress cache triage diagnostics recovery soft-serve cost
.PHONY: blood-pressure pressure-demo pressure-test pressure-plan pressure-generate pressure-smoke pressure-report pressure-export pressure-clean $(addprefix pressure-,$(PRESSURE_CASES))
blood-pressure: pressure-smoke ## Run BW-002 with safe defaults
pressure-demo: ## Quick incremental compiler pair
	$(PRESSURE) run BW-002 --edit E06 $(PARGS)
pressure-test: test-rust ## Test generator, runner and diagnostics
	$(PRESSURE) run BW-002 --experiment diagnostics $(PARGS)
pressure-plan: ## Print workload and process budget
	$(PRESSURE) plan BW-002 $(PARGS)
pressure-generate: ## Write projects and DOT graph
	$(PRESSURE) generate BW-002 $(PARGS)
pressure-smoke: ## Full BW-002 matrix at selected profile
	$(PRESSURE) run BW-002 $(PARGS)
pressure-scaling: CASE = hypertension
pressure-stress: CASE = stress-test
$(addprefix pressure-,$(PRESSURE_CASES)):
	$(PRESSURE) run BW-002 --experiment $(or $(CASE),$(@:pressure-%=%)) $(PARGS)
pressure-report: ## Read saved BW-002 results
	$(PRESSURE) report BW-002 --run-id $(RUN) $(FLAGS)
pressure-export: ## Export sanitized data and figures
	$(PRESSURE) export BW-002 --run-id $(RUN) $(FLAGS)
pressure-clean: ## Remove only marked generated projects
	$(PRESSURE) clean BW-002 $(FLAGS)
