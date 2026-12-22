.PHONY: install format lint type-check test ready release test-release bump major minor patch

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
	cargo clippy --fix --allow-dirty --allow-staged --features python
	uv run -- ruff check --fix

type-check:
	uv run -- ty check

test:
	cargo test --features python
	uv run -- pytest -v

build:
	uv run -- maturin develop --features python

ready: build lint format type-check test

release:
	rm -rf target/wheels
	uv run -- maturin build --release
	uv run -- maturin sdist
	uv run -- twine upload target/wheels/*

test-release:
	rm -rf target/wheels
	uv run -- maturin build --release
	uv run -- maturin sdist
	uv run -- twine upload --repository testpypi target/wheels/*

bump:
	uv version --bump $(filter major minor patch,$(MAKECMDGOALS))
	sed -i '' "s/^version = \".*\"/version = \"$$(uv version --short)\"/" Cargo.toml
	cargo update -p etl-jsonparse

major minor patch:
	@: