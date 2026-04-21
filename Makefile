.PHONY: help build test clean install fmt lint bench docs

help:
	@echo "Solana Privacy Layer - Development Commands"
	@echo ""
	@echo "Available targets:"
	@echo "  build      - Build the project"
	@echo "  test       - Run all tests"
	@echo "  bench      - Run benchmarks"
	@echo "  fmt        - Format code"
	@echo "  lint       - Run linter"
	@echo "  clean      - Clean build artifacts"
	@echo "  install    - Install dependencies"
	@echo "  docs       - Generate documentation"
	@echo "  client     - Build TypeScript client"
	@echo "  examples   - Run all examples"

build:
	cargo build --release

test:
	cargo test --all-features
	cd client && npm test

bench:
	cargo bench

fmt:
	cargo fmt --all
	cd client && npm run format

lint:
	cargo clippy --all-targets --all-features -- -D warnings
	cd client && npm run lint

clean:
	cargo clean
	cd client && rm -rf dist node_modules

install:
	cargo build
	cd client && npm install

docs:
	cargo doc --no-deps --open

client:
	cd client && npm run build

examples:
	cargo run --example basic-transfer
	cargo run --example swap-example
	cargo run --example mev-protection
	cargo run --example risk-analysis
	cargo run --example monitoring-example
	cargo run --example batch-payroll

dev:
	cargo watch -x 'run --bin privacy-router'

release: fmt lint test
	cargo build --release
	cd client && npm run build
