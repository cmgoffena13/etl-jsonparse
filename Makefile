.PHONY: install format lint type-check test ready release

install:
	cargo build
	uv sync --all-extras
	prek install

clean:
	rm -rf .pytest_cache .ruff_cache .coverage target/

reset: clean
	uv venv --clear
	$(MAKE) install

format:
	cargo fmt
	uv run -- ruff format

lint:
	cargo clippy --fix --allow-dirty --allow-staged
	uv run -- ruff check --fix

type-check:
	uv run -- ty check

test:
	cargo test
	uv run -- pytest -v

build:
	uv run -- maturin develop --features python

ready: build lint format type-check test

release:
	cargo build --release