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
specific directory it will pick from each time you want a different 'flavour'.

The purpose of this software is to randomly choose a genre
category, then select an image from within that category while
keeping a rolling list of recent images to avoid repeats.

## Disclaimer

This is vibe-coded with the help of Google Gemini as I am certainly not
smart enough to make this on my own, nor would I claim to be.

## Supported Environments

| Operating System / Desktop Environment | Command / Protocol Used                 | Status    |
| -------------------------------------- | --------------------------------------- | --------- |
| **Microsoft Windows**                  | Windows Desktop API                     | Frozen    |
| **GNOME Desktop**                      | gsettings                               | Supported |
| **KDE Plasma 6**                       | qdbus6 / kwriteconfig6                  | Supported |
| **Cinnamon**                           | gsettings                               | Supported |
| **Budgie**                             | gsettings                               | Supported |
| **Niri** *(tested)*                    | dux-shell, Noctalia, awww, wpaperd      | Supported |
| **Hyprland** *(tested)*                | dux-shell, Noctalia, awww, wpaperd      | Supported |
| **MangoWC** *(tested)*                 | dux-shell, Noctalia, awww, wpaperd      | Supported |
| **Other Wayland Compositors**          | dux-shell, Noctalia, awww, wpaperd      | Should work |

> Niri, Hyprland, and MangoWC are the only compositors I have tested so far.
> In most cases, `wall_shuff` should behave exactly the same on other compositors
> using any one of the supported wc_daemons.

>[!NOTE]
> Wpaperd does not support `.jxl` image formats, leading to a panic.
>
> If you have any `.jxl` images, it is suggested you either convert them with ImageMagick:
```bash
magick <image>.jxl <image>.[png, jpg]
```
> Or disable the dir which has them in config.toml by setting it to 0. 
## Configuration & History

### Linux Paths (XDG Base Directory Specification)

- **Configuration File** - `$XDG_CONFIG_HOME/wall_shuff/config.toml`
- **History Log** - `$XDG_STATE_HOME/wall_shuff/history.toml`
- **Default Configuration** - `/usr/local/share/wall_shuff/default.toml`

### First-Run Wayland Daemon Setup

On first run, run this command:

``` bash
wall_shuff [-c/--config] gen [-w/--wc-daemon] <supported_wallpaper_daemon>
```

This will generate a configuration file and define `wc_daemon` ahead of time.

Supported values for `--wc-daemon` include `dux-shell`, `noctalia`, `awww`,
or `N/A` (if using a full DE. I.E. GNOME). If `config.toml` already exists,
edit it directly to change `wc_daemon` or `walls_dir`.

In the case of users using a supported DE specifically (GNOME, KDE Plasma, etc.), running
this command is not needed and instead you can either leave it as default, or run:

```bash
wall_shuff [-c/--config] gen
```

If you wish to have certain directories chosen more under the `[weights]` section.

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

#### Installation

1. In the project root, build the release binary:

```bash
make build
```

2. Install binaries to `/usr/local/bin`, `default.toml` to `/usr/local/share/wall_shuff`,
and the daemon to `~/.config/systemd/user`

```bash
sudo make install
```

3. Reload and enable wall_shuffd:

```bash
make service
```

4. by default, the wallpaper will change once per day at midnight
(or when PC is woken up assuming it was suspended at the time).
Options for hourly, weekly, or manual are also available through `wall_shuffd`'s
sys-tray icon under **rotation frequency**.

### Dependencies

#### Requires:

* Rust (`cargo` and `rustc`)

### Note

Defaults to looking for Wallpaper child directories under `~/Pictures/Wallpapers`.
Set `walls_dir` in `config.toml` (supporting `~` path truncation)
to use a different directory.
