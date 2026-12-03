# snappers

`snappers` is a standalone Wayland screenshot tool that aims to reproduce niri's built-in screenshot UI as a normal client application.

- Crate: <https://crates.io/crates/snappers>
- Repository: <https://github.com/OneNoted/snappers>

It currently provides:

- `snappers area` for the interactive region picker
- `snappers screen` for whole-output capture
- clipboard copy plus optional file saving
- output-aware `screen` capture that defaults to the monitor under the pointer

## Requirements

`snappers` targets compositors that expose the wlroots-style screenshot stack:

- `wlr-layer-shell`
- screencopy support exposed through `libwayshot`
- a working Wayland clipboard path

## Install

From crates.io:

```bash
cargo install snappers
```

From a local checkout:

```bash
cargo install --path .
```

Build without installing:

```bash
cargo build --release
./target/release/snappers
```

## Commands

```bash
snappers area
snappers screen
snappers screen --output DP-1
snappers config-path
```

Notes:

- `area` opens the niri-style selection overlay.
- `screen` captures the output under the pointer by default.
- `area` restores the last rectangle on the same output. Its geometry is stored separately from screenshots and saved even if the picker is cancelled; if the resolution changes, the rectangle is clamped to fit.\n- `area` restores the last rectangle on the same output; the geometry is saved separately from screenshot files, even when the picker is cancelled. If the output resolution changes, the rectangle is clamped to fit.
- `screen --output <name>` bypasses auto-selection and captures the named output.
- captures are copied to the clipboard; saving to disk is enabled by default and can be disabled with `--write-to-disk=false`.

## Configuration

The default config path is:

```text
~/.config/snappers/config.toml
```

The default screenshot path pattern is:

```text
~/Pictures/Screenshots/Screenshot from %Y-%m-%d %H-%M-%S.png
```

Example config:

```toml
screenshot_path = "~/Pictures/Screenshots/Snappers %Y-%m-%d %H-%M-%S.png"

# Optional: instruction bar corner radius (0–64, default 8)
panel_radius = 12.0

# Remember the last selection rectangle, including after cancelling (default true)
persist_selection = true

[keymap]
confirm = ["Return", "space"]
copy_only = ["Ctrl+C"]
cancel = ["Escape"]
toggle_pointer = ["p"]

[theme]
name = "catppuccin"
flavor = "mocha"

# Override any individual color with #RRGGBB or #RRGGBBAA.
# Omitted values keep the selected theme's colors.
[theme.colors]
panel_bg = "#181825"
panel_border = "#45475A"
text = "#BAC2DE"
text_dim = "#A6ADC8"
badge_bg = "#313244"
badge_text = "#B4BEFE"
accent = "#89B4FA"
dim_mask = "#11111B80"
```

If `screen` cannot determine the output under the pointer, it fails clearly and asks for `--output`.

## Development

Useful checks:

```bash
cargo test --quiet
cargo check --quiet
```

Release notes live in `CHANGELOG.md`.
