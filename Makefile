.PHONY: clean build wasm serve

WASM_OUT = target/wasm

LATEST_TAG := $(shell git tag --sort=-v:refname | grep -m1 '^v[0-9]' || echo "")
VERSION ?= $(if $(LATEST_TAG),$(shell echo $(LATEST_TAG) | awk -F. '{print $$1"."$$2"."$$3+1}'),v0.0.0)

clean:
	cargo clean

build:
	cargo build

wasm:
	cargo build --release --target wasm32-unknown-unknown
	mkdir -p $(WASM_OUT)
	cp target/wasm32-unknown-unknown/release/birdseye-rs.wasm $(WASM_OUT)/
	cp web/index.html $(WASM_OUT)/
	sed -i 's/__VERSION__/$(VERSION)/' $(WASM_OUT)/index.html

serve: wasm
	python3 -m http.server 8080 --directory $(WASM_OUT)
