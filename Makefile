.PHONY: all build install service clean

BIN_DIR ?= /usr/local
SERVICE_DIR ?= $(HOME)/.config/systemd/user
SERVICE_NAME ?= wall_shuffd.service

IS_NIXOS := $(shell if [ -f /etc/NIXOS ] || { [ -f /etc/os-release ] && grep -qi "nixos" /etc/os-release; }; then echo 1; else echo 0; fi)

all: build install service

build:
ifeq ($(IS_NIXOS),1)
	@command -v nix-shell >/dev/null 2>&1 || { printf '\033[1;91mNixOS detected, but "nix-shell" command was not found.\033[0m\n' >&2; exit 1; }
	@printf '\033[1;34m==> Building wall_shuff...\033[0m\n'
	@if [ -n "$$IN_NIX_SHELL" ]; then \
		cargo build --release || { printf '\033[1;91mBuild failed.\n\nCheck your Rust environment.\033[0m\n' >&2; exit 1; }; \
	else \
		nix-shell --run "cargo build --release" || { printf '\033[1;91mBuild failed inside nix-shell.\033[0m\n' >&2; exit 1; }; \
	fi
else
	@command -v rustc >/dev/null 2>&1 || { printf '\033[1;91mMissing dependencies needed to compile.\n\nEnsure rust is installed.\033[0m\n' >&2; exit 1; }
	@printf '\033[1;34m==> Building wall_shuff...\033[0m\n'
	@cargo build --release || { printf '\033[1;91mBuild failed.\n\nCheck your Rust environment.\033[0m\n' >&2; exit 1; }
endif

install: build
	@mkdir -p "$(BIN_DIR)/bin" "$(SERVICE_DIR)"
	@printf '\033[1;34m==> Installing binaries and service...\033[0m\n'
	@install -m 755 target/release/wall_shuff "$(BIN_DIR)/bin/wall_shuff"
	@install -Dm 644 resources/default.toml "$(BIN_DIR)/share/wall_shuff/default.toml"
	@if [ -f target/release/wall_shuffd ]; then \
		install -m 755 target/release/wall_shuffd "$(BIN_DIR)/bin/wall_shuffd"; \
	fi
	@if [ -f "resources/$(SERVICE_NAME)" ]; then \
		install -m 644 "resources/$(SERVICE_NAME)" "$(SERVICE_DIR)/$(SERVICE_NAME)"; \
	fi

service:
	@printf '\033[1;34m==> Setting up automation...\033[0m\n'
	@systemctl --user daemon-reload
	@systemctl --user enable --now "$(SERVICE_NAME)"
	@printf '\033[1;92mSUCCESS: Compilation & automation complete.\033[0m\n'

clean:
	@cargo clean
