.PHONY: check format lint typecheck test

check:
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

format:
	cargo fmt

lint:
	cargo clippy --all-targets -- -D warnings

typecheck:
	cargo check --all-targets

test:
	cargo test
