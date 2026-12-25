.PHONY: help install update update-latest setup dev dev-api dev-web run-api migrate seed migrations contracts tools wasm test audit check build clean desktop apk native-check

.DEFAULT_GOAL := help

API_ENV := apps/api/.env.local
WITH_API_ENV := bash scripts/with-env.sh $(API_ENV)
CONTRACTS_TS := packages/contracts/ts/generated
# The command has to be exactly the version of the crate.
WASM_BINDGEN := $(shell sed -n 's/^wasm-bindgen = "=\(.*\)"/\1/p' Cargo.toml)

help:
	@echo "Targets:"
	@echo "  install        Install pnpm and Cargo dependencies"
	@echo "  update         Update dependencies within semver ranges"
	@echo "  update-latest  Update pnpm dependencies to latest stable (Cargo: see README)"
	@echo "  setup          Install, copy env, start Postgres, migrate, seed"
	@echo "  dev            Start Postgres, then run API (:3000) + web (:4000)"
	@echo "  dev-api        Start Postgres, then run the API only"
	@echo "  dev-web        Run the web dev server only"
	@echo "  migrate        Apply migrations + readonly grants"
	@echo "  seed           Apply local SQL seed files"
	@echo "  migrations     Scaffold a migration pair (name=<name>)"
	@echo "  contracts      Regenerate TypeScript bindings from Rust contracts"
	@echo "  tools          Install the wasm32 target and the wasm-bindgen command"
	@echo "  wasm           Build the encryption of the web app to WebAssembly"
	@echo "  test           Rust and TypeScript unit tests"
	@echo "  audit          Dependency advisories, licenses, and sources (needs cargo-deny and the network)"
	@echo "  check          Format, lint, type-check, test, and check dependency boundaries"
	@echo "  build          Release API binaries + production web bundle"
	@echo "  desktop        Package the Linux app (needs WebKitGTK)"
	@echo "  apk            Package the Android app (needs the Android SDK and NDK)"
	@echo "  native-check   Format, lint, and test both apps (needs WebKitGTK)"
	@echo "  clean          Wipe build output, dependencies, and the database volume"

install:
	pnpm install
	cargo fetch

update:
	pnpm update
	cargo update

update-latest:
	pnpm update-latest
	cargo update

setup: install
	cp -n apps/api/.env.sample apps/api/.env.local 2>/dev/null || true
	cargo run -q -p inkspace-api --bin server -- setup $(API_ENV)
	$(MAKE) --no-print-directory wasm
	pnpm db:start
	$(MAKE) --no-print-directory migrate
	$(MAKE) --no-print-directory seed

dev:
	pnpm db:start
	$(MAKE) --no-print-directory -j 2 run-api dev-web

dev-api:
	pnpm db:start
	$(MAKE) --no-print-directory run-api

dev-web:
	pnpm --filter @inkspace/web dev

run-api:
	bash scripts/dev-api.sh

migrate:
	$(WITH_API_ENV) cargo run -q -p inkspace-database --bin migrate

seed:
	$(WITH_API_ENV) cargo run -q -p inkspace-database --bin seed

migrations:
	bash packages/database/scripts/generate-migration.sh $(name)

contracts:
	rm -rf $(CONTRACTS_TS)
	cargo test -q -p inkspace-contracts export_bindings

tools:
	rustup target add wasm32-unknown-unknown
	cargo install wasm-bindgen-cli --version $(WASM_BINDGEN) --locked

wasm:
	bash scripts/build-wasm.sh

test:
	cargo test --workspace
	pnpm test

check:
	$(MAKE) --no-print-directory wasm
	cargo fmt --all
	pnpm check:fix:all
	pnpm check:markdown:fix
	cargo clippy --workspace --all-targets --all-features -- -D warnings
	cargo clippy -p inkspace-api --all-targets --no-default-features -- -D warnings
	bash scripts/lint-rust-imports.sh
	pnpm type-check
	$(MAKE) --no-print-directory test
	pnpm boundaries

# The Security workflow runs the same checks; `deny.toml` holds the rules.
audit:
	@command -v cargo-deny >/dev/null || (echo "Install cargo-deny first: cargo install --locked cargo-deny" && false)
	cargo deny --all-features check
	cargo deny --manifest-path packages/native/Cargo.toml --all-features check
	pnpm audit --prod

build:
	cargo build --release -p inkspace-api -p inkspace-database
	$(MAKE) --no-print-directory wasm
	pnpm --filter @inkspace/web build

# The apps are a Cargo workspace of their own (`packages/native/README.md`).
desktop:
	pnpm --filter @inkspace/dca tauri build

apk:
	pnpm --filter @inkspace/apk tauri android build --apk --target aarch64

native-check:
	pnpm --filter @inkspace/native build
	cargo fmt --manifest-path packages/native/Cargo.toml --all --check
	cargo clippy --manifest-path packages/native/Cargo.toml --workspace --all-targets -- -D warnings
	cargo test --manifest-path packages/native/Cargo.toml --workspace

clean:
	docker compose down -v
	cargo clean
	cargo clean --manifest-path packages/native/Cargo.toml
	find . -name node_modules -type d -prune -exec rm -rf {} +
	find . \( -name dist -o -name out -o -name .run \) -type d -prune -exec rm -rf {} +
