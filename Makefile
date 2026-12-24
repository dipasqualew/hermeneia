BIN := $(CURDIR)/target/release/hermeneia
LINK := $(HOME)/.local/bin/hermeneia

.PHONY: build link ethics web web-test

ETHICS := fixtures/ethics-lean/PartOne.hn -I library

# Check all of Ethics I offline, and write the page, the reports, the vocabulary and the Lean files.
ethics:
	cargo build --locked --offline
	rm -rf target/ethics-lean
	target/debug/hermeneia check-sources $(ETHICS) --edition Elwes=fixtures/ethics/source/part-1.txt -o target/ethics-sources.json
	target/debug/hermeneia vocabulary -I library -I fixtures/ethics-lean -o target/ethics-vocabulary.txt
	target/debug/hermeneia verify $(ETHICS) -o target/ethics.json --text target/ethics.txt --html target/ethics.html --obligations target/ethics-lean
	@echo "Open target/ethics.html"

# Build the binary and the page, then serve them at http://127.0.0.1:4518.
web:
	cargo build --locked
	npm --prefix web run build
	npm --prefix web start

# Test the page against the CLI, offline once Lean, the packages and Chromium are installed.
web-test:
	cargo build --locked --offline
	npm --prefix web test
	npm --prefix web run e2e

# Build the optimised binary.
build:
	cargo build --release --locked

# Build, then link the binary into ~/.local/bin. Later builds need no new link.
link: build
	mkdir -p $(dir $(LINK))
	@if [ -e "$(LINK)" ] && [ ! -L "$(LINK)" ]; then echo "$(LINK) exists and is not a link" >&2; exit 1; fi
	ln -sfn "$(BIN)" "$(LINK)"
