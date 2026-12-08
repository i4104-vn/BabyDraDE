# BabyDraWM

`BabyDraWM` là Wayland compositor/window manager của BabyDraDE, xây dựng trên
Smithay. Crate giữ lõi compositor, các overlay chạy trong tiến trình và các
tool GTK được gọi qua CLI.

## Cấu trúc

```text
crates/BabyDraWM/
├── resources/
│   └── keymap.toml
└── src/
    ├── main.rs                         # Binary entrypoint
    ├── lib.rs                          # run() và shutdown lifecycle
    ├── bootstrap/                       # Composition root và wiring
    │   ├── mod.rs
    │   ├── cli.rs                       # Dispatch --settings/--screenshot-editor/--filedialog
    │   ├── env.rs                       # Tracing và môi trường Wayland/toolkit
    │   ├── container.rs                  # Dependency injection
    │   ├── runtime.rs                    # Event loop
    │   └── autostart.rs                 # Tiến trình autostart
    ├── domain/                          # Quy tắc nghiệp vụ thuần framework
    │   ├── shortcuts/                   # Parser, matcher, shortcut models
    │   └── window/                      # Geometry, titlebar, visual models
    ├── application/                     # Use cases và application ports
    │   ├── ports/
    │   └── shortcuts/                   # Registry và ShortcutService
    └── adapters/
        ├── inbound/
        │   ├── ipc/                     # Unix socket bus và router
        │   ├── tools/                   # Settings và screenshot editor
        │   └── compositor/
        │       ├── app/                 # BabydraState, bridge, bus, runtime
        │       ├── modules/             # Input, Wayland, render, window, blur
        │       ├── overlays/            # Capture, launcher, switcher, edge gesture
        │       ├── platform/            # Winit/Udev event-loop and scanout runtime
        │           ├── backend/         # Winit và frame pacing
        │           └── udev/            # GPU, models và DRM runtime
        │       └── ports/               # Internal compositor ports
        └── outbound/
            ├── configuration/           # Keymap và gesture configuration
            ├── display/                 # Display configuration adapter
            └── process/                 # CommandLauncher và AutostartLauncher
```

## Ranh giới phụ thuộc

- `domain` chỉ phụ thuộc `std` và các kiểu dùng chung từ `common`.
- `application` phụ thuộc `domain`, `common`, `tracing` và định nghĩa ports;
  không biết Smithay, GTK hay backend hệ thống.
- `adapters` hiện thực ports và là nơi tích hợp Smithay, GTK, DRM/udev, Winit,
  Unix IPC và dịch vụ hệ thống.
- `bootstrap` là composition root: tạo dependencies, cấu hình runtime và
  khởi động event loop.
- `libs/common` chứa enums, constants và threading helpers dùng chung; module
  index chỉ khai báo/re-export, không chứa wiring.

## Kiểm tra

```sh
cargo fmt --all -- --check
cargo clippy -p BabyDraWM --all-targets -- -D warnings
cargo test -p BabyDraWM
cargo build -p BabyDraWM --bin BabyDraWM
```
