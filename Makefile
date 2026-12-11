.PHONY: help setup master-migrate runtime-check fmt lint test ci-local docker-up

help:
	@echo "CBT Platform – common developer commands"
	@echo "  make setup           Install JS deps for frontends/Tauri apps"
	@echo "  make master-migrate  Run Laravel Rust Master migrations"
	@echo "  make runtime-check   cargo check workspace"
	@echo "  make fmt             Format Rust"
	@echo "  make lint            Clippy + Vue lint baseline"
	@echo "  make test            Run unit + Master API tests"
	@echo "  make ci-local        fmt check + lint + test baseline"
	@echo "  make docker-up       Start optional Docker Postgres/Redis"

setup:
	cd cbt-central-core-vue3 && npm install
	cd master/frontend && npm install
	cd centre/apps/centre-manager && npm install
	cd client && npm install
	cp -n centre/apps/centre-runtime/.env.example centre/apps/centre-runtime/.env || true
	cp -n master/backend-rust/.env.example master/backend-rust/.env || true
	cp -n cbt-central-core-vue3/.env.example cbt-central-core-vue3/.env || true

master-migrate:
	cd master/backend-rust && laravel migrate

runtime-check:
	cargo check --workspace

fmt:
	cargo fmt --all

lint:
	cargo clippy --workspace --all-targets -- -D warnings
	cd master/frontend && npm run build
	cd centre/apps/centre-manager && npm run lint
	cd client && npm run lint

test:
	cargo test --workspace
	cd master/backend-rust && cargo test --test api

ci-local: fmt lint test

docker-up:
	docker compose -f infrastructure/docker/docker-compose.yml up -d
