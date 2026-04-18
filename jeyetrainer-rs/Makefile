.PHONY: run build clean

run:
	cargo run

build:
	cargo build --release

# Cross-compile for Windows from Linux (requires: cargo install cross + Docker)
build-windows:
	cross build --release --target x86_64-pc-windows-gnu

clean:
	cargo clean
