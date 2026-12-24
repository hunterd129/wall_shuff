set shell := ["sh", "-cu"]

bin_dir := env("BIN_DIR", "/usr/local")
service_dir := env("SERVICE_DIR", home_dir() / ".config/systemd/user")
service_name := env("SERVICE_NAME", "wall_shuffd.service")

# Same as build without the 'build' arg
default: build

# Build the binaries... Obviously
build:
    command -v rustc >/dev/null 2>&1 || exit 1
    cargo build --release

# move binaries and icons to appropriate locations
install:
    install -Dm 755 target/release/wall_shuff "{{bin_dir}}/bin/wall_shuff"
    install -Dm 644 resources/default.toml "{{bin_dir}}/share/wall_shuff/default.toml"
    install -Dm 644 "resources/icons/wall_shuff-error.svg" "{{bin_dir}}/share/icons/wall_shuff/wall_shuff-error.svg"
    install -Dm 644 "resources/icons/wall_shuff-shuffle.svg" "{{bin_dir}}/share/icons/wall_shuff/wall_shuff-shuffle.svg"

# Move service file to systemd user services
service:
    install -Dm 644 "resources/{{service_name}}" "{{service_dir}}/{{service_name}}"
    systemctl --user daemon-reload
    systemctl --user enable --now "{{service_name}}"

# Build binaries quickly for testing
dev:
    cargo build --profile dev

# Self explanatory
clean:
    cargo clean
