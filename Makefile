# tomd — HTML to Markdown converter

CARGO := cargo
BINARY := tomd
INSTALL_DIR ?= $(HOME)/.cargo/bin

.PHONY: all
all: build

## build: Build the release binary
.PHONY: build
build:
	$(CARGO) build --release

## install: Build and install to $(INSTALL_DIR)
.PHONY: install
install: build
	install -m 0755 target/release/$(BINARY) "$(INSTALL_DIR)/$(BINARY)"
	@echo "Installed $(BINARY) to $(INSTALL_DIR)/$(BINARY)"

## uninstall: Remove from $(INSTALL_DIR)
.PHONY: uninstall
uninstall:
	rm -f "$(INSTALL_DIR)/$(BINARY)"

## test: Run tests
.PHONY: test
test:
	$(CARGO) test

## clean: Clean build artifacts
.PHONY: clean
clean:
	$(CARGO) clean

## help: Show this help
.PHONY: help
help:
	@echo "Usage: make [target]"
	@echo ""
	@echo "Available targets:"
	@sed -n 's/^## //p' ${MAKEFILE_LIST} | column -t -s ':'
