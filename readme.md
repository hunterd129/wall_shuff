# wall_shuff

A recursive solution to automating wallpaper shuffle while supporting
multiple directories. By default, it starts in `~/Pictures/Wallpapers`
(configurable via `walls_dir` in `config.toml`), randomly picks an available
genre choice, and uses `walkdir` to select the wallpaper from there.

## About

The primary issue with how most operating systems, desktop
environments, and window managers natively handle wallpaper
shuffling is that they either require you to organize your wallpapers
into a single lump sum, or force you to manually choose which
specific directory it will pick from.

The purpose of this software is to randomly choose a genre
category, then select an image from within that category while
keeping a rolling list of recent images to avoid repeats.

## Disclaimer

This is vibe-coded with the help of Google Gemini as I am certainly not
smart enough to make this on my own, nor would I claim to be.

## Supported Environments

| Operating System / Desktop Environment | Command / Protocol Used         | Status    |
| -------------------------------------- | ------------------------------- | --------- |
| **Microsoft Windows**                  | Windows Desktop API             | Frozen    |
| **GNOME Desktop**                      | gsettings                       | Supported |
| **KDE Plasma 6**                       | qdbus6 / kwriteconfig6          | Supported |
| **Niri**                               | dux-shell, Noctalia, Swaybg, awww | Supported |
| **Hyprland**                           | dux-shell, Noctalia, Swaybg, awww | Supported |
| **MangoWC**                            | dux-shell, Noctalia, Swaybg, awww | Supported |

## Configuration & History

### Linux Paths (XDG Base Directory Specification)

- **Configuration File:** `$XDG_CONFIG_HOME/wall_shuff/config.toml`
- **History Log:** `$XDG_STATE_HOME/wall_shuff/history.toml`

### First-Run Wayland Daemon Setup

On first run (when `config.toml` does not yet been written), you can pass
`--wc-daemon`with a supported daemon so initial config generation
sets it immediately on Wayland compositors:

```bash
wall_shuff --wc-daemon "noctalia"
```
Supported values include `dux-shell`, `noctalia`, `Swaybg`, `awww`, or `N/A`
(if using a full DE. i.e. GNOME). If `config.toml` already exists, edit it directly
to change `wc_daemon` or `walls_dir`.

## Automation & Setup

### Windows Setup

#### Getting Started (Windows Branch)

If you are on Windows, ensure you are using the `windows-freeze` branch before compiling:

```bash
git clone -b window-freeze https://github.com/hunterd129/wall_shuff
```

If you already have `wall_shuff` cloned, be sure to switch to the `windows-freeze`
branch before updating:

```bash
git fetch origin
git switch windows-freeze
```

### Linux

#### Compliation & Installation

1. In the project root, build the release binary:

```bash
make build
```

2. Install binaries to `/usr/local/bin` and daemon service to `~/.config/systemd/user/`

```bash
sudo make install
```

3. Reload and enable wall_shuffd:

```bash
make service
```

4. by default, the wallpaper will change once per day at midnight
(or when PC is woken up assuming it was suspended at the time).
Options for hourly, weekly, or manual are available through `wall_shuffd`'s
sys-tray icon under `rotation frequency`.

### Dependencies

#### Requires:

* Rust (`cargo` and `rustc`, or `nix-shell` on NixOS)

### Note

Defaults to looking for Wallpaper child dirs under `~/Pictures/Wallpapers/`.
set `walls_dir` in config.toml (supporting `~/` path truncation)
to use a different directory.
