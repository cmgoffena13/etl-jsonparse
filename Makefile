install:
	cargo build
	prek install

format:
	cargo fmt

lint:
	cargo clippy --fix --allow-dirty --allow-staged

test:
	cargo test

ready: format lint test

run:
	cargo run

release:
	cargo build --release