.PHONY: all build install service clean

BIN_DIR ?= /usr/local
SERVICE_DIR ?= $(HOME)/.config/systemd/user
SERVICE_NAME ?= wall_shuffd.service

all: build install service

build:
	@command -v rustc >/dev/null 2>&1 || exit 1
	@cargo build --release || exit 1

install: build
	@install -Dm 755 target/release/wall_shuff "$(BIN_DIR)/bin/wall_shuff"
	@install -Dm 644 resources/default.toml "$(BIN_DIR)/share/wall_shuff/default.toml"
	@install -Dm 755 target/release/wall_shuffd "$(BIN_DIR)/bin/wall_shuffd"
	@install -Dm 644 "resources/$(SERVICE_NAME)" "$(SERVICE_DIR)/$(SERVICE_NAME)"
	@install -Dm 644 "resources/icons/wall_shuff-error.svg" "$(BIN_DIR)/share/icons/wall_shuff/wall_shuff-error.svg"
	@install -Dm 644 "resources/icons/wall_shuff-shuffle.svg" "$(BIN_DIR)/share/icons/wall_shuff/wall_shuff-shuffle.svg"

service:
	@systemctl --user daemon-reload
	@systemctl --user enable --now "$(SERVICE_NAME)"

clean:
	@cargo clean
