<h1 align="center"><img alt="BabyDraDE" src="libs/ui-kit/assets/logo.png" width="120" align="middle"> <img alt="babydra" src="assets/babydra-wordmark.svg" width="420" align="middle"></h1>
<p align="center">A minimal Wayland compositor written in Rust on top of Smithay.</p>
<p align="center">
    <a href="https://github.com/i4104-vn/BabyDraDE/blob/main/LICENSE"><img alt="License MIT" src="https://img.shields.io/badge/license-MIT-blue"></a>
    <a href="https://github.com/i4104-vn/BabyDraDE/releases"><img alt="Release" src="https://img.shields.io/github/v/release/i4104-vn/BabyDraDE"></a>
</p>

<p align="center">
    <a href="docs/README.md">Documentation</a> | <a href="docs/INPUT_METHOD.md">Input method</a> | <a href="Cargo.toml">Workspace manifest</a> | <a href="Cargo.lock">Dependency lock</a>
</p>

<img width="1280" alt="BabyDraDE" src="assets/wallpaper/wallpaper.jpg" />

## About

BabyDraDE is a version 0.1.0 Wayland compositor built on Smithay. Its Vietnamese input engine runs inside the compositor process through `zwp_text_input_v3`; there is no external IME daemon, candidate popup, or virtual keyboard. The shell components, namely the topbar, desktop, and greeter, use GTK4 layer-shell. The compositor and features exchange typed messages over an abstract Unix socket.

## Features

- Native udev/DRM backend for physical sessions with Glow renderer and hardware scanout.
- In-process input engine: nine Vietnamese typing methods, seventeen output charsets; English passes through unchanged.
- Any non-composing key, including punctuation, commits the preedit and is then forwarded to the client.
- GTK4 layer-shell shell: topbar, desktop, greetd greeter, launcher, switcher, screenshot.
- Typed message bus: Router, Connection, retained topics, and correlation by `MessageId`.
- TOML configuration reloads within two seconds; integrated GTK file dialog and `xdg-open`.

## Requirements

- Linux running a native TTY/session with libseat access to the DRM device.
- Stable Rust as specified in `rust-toolchain.toml`.
- System libraries: Wayland, XKB common, EGL, GLES, DRM, GBM, libinput, libseat, GTK4, cairo, Pango, and PipeWire.
- greetd for the login screen; wl-clipboard for clipboard support.
- cava for the island music visualizer's real spectrum levels (optional at runtime; the visualizer falls back to a simulated animation without it). `install.sh` installs it via pacman.

## Build and Run

    cargo build --release
    cargo test --workspace

`install.sh` installs dependencies, builds the release profile, and configures greetd.

## Status

Version 0.1.0, suitable for evaluation. XWayland and custom decorations are not enabled by default. The compositor runs through its native DRM/TTY backend. Qt5 uses text-input v2 and therefore cannot receive text from this engine.

## License

BabyDraDE is distributed under the MIT license; see [LICENSE](LICENSE). Each dependency retains its own license. The tables below list direct dependencies, with versions taken from `Cargo.lock`. Transitive dependencies are recorded in full in `Cargo.lock`.

### GitHub libraries

| Crate | Version | License | Repository |
|---|---|---|---|
| `smithay` | 0.7.0 | MIT | [Smithay/smithay][smithay] |
| `bamboo-core` | 0.6.1 | MIT | [bamboo-vi/bamboo-core][bamboo-core] |
| `gtk4-layer-shell` | 0.8.1 | MIT | [gtk4-layer-shell-gir][gtk4-layer-shell] |
| `wayland-protocols-wlr` | 0.3.12 | MIT | [smithay/wayland-rs][wayland-rs] |
| `fluentui-system-icons` (vendored SVG glyphs in `libs/ui-kit/assets`) | — | MIT | [microsoft/fluentui-system-icons][fluent-icons] |

## Contributing

Contributions are accepted through issues and pull requests at [i4104-vn/BabyDraDE][repo]. Before submitting, run `cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings`.

## Contact

Repository: https://github.com/i4104-vn/BabyDraDE

[repo]: https://github.com/i4104-vn/BabyDraDE
[smithay]: https://github.com/Smithay/smithay
[bamboo-core]: https://github.com/bamboo-vi/bamboo-core
[gtk4-layer-shell]: https://github.com/pentamassiv/gtk4-layer-shell-gir
[wayland-rs]: https://github.com/smithay/wayland-rs
[fluent-icons]: https://github.com/microsoft/fluentui-system-icons
