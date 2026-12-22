BIN := $(CURDIR)/target/release/hermeneia
LINK := $(HOME)/.local/bin/hermeneia

.PHONY: build link

# Build the optimised binary.
build:
	cargo build --release --locked

# Build, then link the binary into ~/.local/bin. Later builds need no new link.
link: build
	mkdir -p $(dir $(LINK))
	@if [ -e "$(LINK)" ] && [ ! -L "$(LINK)" ]; then echo "$(LINK) exists and is not a link" >&2; exit 1; fi
	ln -sfn "$(BIN)" "$(LINK)"
