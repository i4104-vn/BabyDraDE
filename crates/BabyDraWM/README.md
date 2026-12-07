# BabyDraWM

`BabyDraWM` là crate Wayland compositor và window manager chính của BabyDraDE xây dựng trên Smithay (tái cấu trúc theo kiến trúc Hexagonal từ `crates/window-manager`), đảm nhiệm quản lý cửa sổ, dựng khung hình DRM/udev/Winit, hiệu ứng blur OpenGL, xử lý đầu vào & bộ gõ, IPC router và các thành phần shell nội bộ (`launcher`, `switcher`, `screenshot`, `settings`, `filedialog`).

- **Package name**: `babydra-wm`
- **Binary name**: `babydra-wm` (`src/main.rs`)
- **Library target**: `babydra_wm` (`src/lib.rs`)

---

## Cấu trúc thư mục

```text
crates/BabyDraWM/
├── Cargo.toml                             # Khai báo package `babydra-wm`, bin `babydra-wm`, lib `babydra_wm`
├── README.md                              # Tài liệu kiến trúc và cấu trúc thư mục của crate
├── resources/
│   └── keymap.toml                        # Cấu hình phím tắt mặc định (được export ra thư mục config khi chưa có)
└── src/
    ├── lib.rs                             # Khai báo 4 tầng (`domain`, `application`, `adapters`, `bootstrap`) và `pub fn run()`
    ├── main.rs                            # Binary entrypoint: gọi `babydra_wm::run()`
    ├── bootstrap.rs                       # Composition Root: init tracing, xử lý CLI mode phụ, wiring và chạy compositor loop
    │
    ├── domain/                            # Lõi nghiệp vụ thuần túy (KHÔNG import Smithay, GTK4, hay I/O hệ thống)
    │   ├── mod.rs
    │   ├── gesture.rs                     # `GesturePolicy` — cấu hình ngưỡng và luật cử chỉ trackpad/touch thuần túy
    │   ├── shortcuts/                     # Nghiệp vụ phân tích và khớp phím tắt
    │   │   ├── mod.rs
    │   │   ├── matcher.rs                 # Chuẩn hóa & so khớp `Mods` + keysym
    │   │   ├── models.rs                  # `Mods`, `Shortcut`
    │   │   └── parser.rs                  # `parse_combo` — tách chuỗi `"W-S-t"` thành modifiers và keysym
    │   └── window/                        # Hình học, titlebar và trạng thái hiển thị cửa sổ độc lập framework
    │       ├── mod.rs
    │       ├── geometry.rs                # `Point`, `Size`, `Rectangle` generic thuần túy
    │       ├── keysyms.rs                 # Hằng số mã phím XKB/keysym dùng trong `domain` và `application`
    │       ├── titlebar.rs                # `TitlebarLayout`, `FrameInput` và hit-test nút điều khiển cửa sổ
    │       └── visual.rs                  # `WindowVisualState`, `WindowMetadata`
    │
    ├── application/                       # Tầng điều phối Use Cases (chỉ phụ thuộc `domain`, `common`, `tracing`)
    │   ├── mod.rs
    │   ├── ports/                         # Hợp đồng giao tiếp cho hạ tầng cấu hình & khởi chạy lệnh
    │   │   ├── mod.rs
    │   │   ├── errors.rs                  # `ConfigError`, `LaunchError`
    │   │   └── usecase.rs                 # Trait `ShortcutRepository`, `CommandLauncher`, `LoadGesturePolicy`
    │   └── shortcuts/                     # Quản lý đăng ký & nạp lại phím tắt toàn hệ thống
    │       ├── mod.rs
    │       ├── api.rs                     # Registry singleton (`publish`, `register`, `unregister`, `bindings`)
    │       ├── registry/                  # Lưu trữ phím tắt động từ nhiều owner (`entry`, `error`, `store`, `tests`)
    │       └── service/                   # `ShortcutService` điều phối nạp/reload/thực thi lệnh (`shortcut_service`, `tests`)
    │
    └── adapters/                          # Tầng giao tiếp với thế giới bên ngoài (Smithay, OpenGL, GTK4, DRM/udev, Unix socket)
        ├── mod.rs
        ├── inbound/                       # Driving Adapters — tiếp nhận sự kiện đầu vào, Wayland, và IPC
        │   ├── mod.rs
        │   ├── ipc/                       # Unix domain socket bus & message router giữa compositor và DE
        │   │   ├── mod.rs
        │   │   ├── connection.rs          # Đọc/ghi frame không chặn (`Connection`, `ReadResult`)
        │   │   ├── sender.rs              # `BusSender` gửi response và publish event (kể cả retained TTL)
        │   │   ├── socket.rs              # Bind abstract/filesystem Unix socket cho bus
        │   │   ├── router/                # Định tuyến message, quản lý peer, topic và hàng đợi offline
        │   │   └── tests/                 # Unit tests cho connection, routing, delivery và sender
        │   └── compositor/                # Core Smithay compositor và các module chức năng
        │       ├── mod.rs
        │       ├── ports/                 # Internal ports tách module xử lý khỏi `BabydraState` (`input.rs`, `rotation.rs`)
        │       ├── app/                   # Trạng thái trung tâm & vòng lặp sự kiện compositor
        │       │   ├── mod.rs
        │       │   ├── bridge.rs          # Kết nối yêu cầu IPC (pointer, window, IME, shortcut) tới compositor state
        │       │   ├── runtime.rs         # Chạy `calloop::EventLoop`, autostart ứng dụng và cleanup khi tắt
        │       │   ├── state.rs           # Triển khai các tác vụ cốt lõi trên `BabydraState`
        │       │   ├── wiring.rs          # Khởi tạo `ShortcutService`, `BusHost`, `BabydraState` và nạp cấu hình
        │       │   ├── bootstrap/         # `autostart`, `commands` (`--settings`, `--screenshot-editor`, file dialog), `init`
        │       │   ├── bus/               # `host`, `clients`, `flush`, `wm` tích hợp IPC bus vào `calloop`
        │       │   └── models/            # Trạng thái runtime (`facade/`) và impl port cho `BabydraState` (`bridge/`)
        │       └── modules/               # Các phân hệ nghiệp vụ kỹ thuật của compositor
        │           ├── mod.rs
        │           ├── auto_rotate/       # Xoay màn hình & tọa độ cảm ứng tự động (`models/`, `runtime/`, `controller.rs`)
        │           ├── blur/              # Dual-Kawase OpenGL blur (`engine/`, `models/`, `pipeline/`, `shaders/`, `config.rs`, `element.rs`)
        │           ├── input/             # Xử lý bàn phím/IME, chuột, touch, touchpad (`keyboard/`, `pointer/`, `touch/`, `touchpad/`, `models/`, `dispatch.rs`, `gestures.rs`, `keymap.rs`, `transform.rs`)
        │           ├── render/            # Ghép frame & render element (`elements/`, `models/`, `buffer.rs`, `frame.rs`)
        │           ├── wayland/           # Clipboard & các giao thức Wayland (`clipboard.rs`, `models/`, `protocols/` gồm xdg_shell, layer_shell, text_input, ...)
        │           ├── window/            # Quản lý vòng đời, hit-test, sizing, animation, titlebar, cursor/registry (`animation/`, `hit_test/`, `models/`, `registry/`, `sizing/`, `titlebar/`, `ops.rs`, `state_data.rs`, `windows.rs`)
        │           └── shell/             # Giao diện & tiện ích tích hợp trong compositor
        │               ├── filedialog.rs  # Hộp thoại chọn file GTK4 khi chạy chế độ `--filedialog`
        │               ├── edge_gesture.rs# Hiệu ứng mép màn hình cho cử chỉ cảm ứng cạnh
        │               ├── launcher/      # App launcher + tìm kiếm ứng dụng/file nhanh
        │               ├── screenshot/    # Chụp màn hình & trình chỉnh sửa ảnh chú thích GTK4
        │               ├── settings/      # Ứng dụng Cài đặt hệ thống GTK4 (`chrome/`, `sections/`, `handler.rs`, `models.rs`)
        │               └── switcher/      # Alt-Tab window switcher + thumbnail preview
        └── outbound/                      # Driven Adapters — đọc cấu hình, quản lý hiển thị & backend hệ thống
            ├── mod.rs
            ├── display.rs                 # Chuyển đổi hướng màn hình (`MonitorOrientation` → Smithay `Transform`)
            ├── configuration/             # Adapter cấu hình (`gesture.rs` → `GesturePolicy`; `keymap.rs` + watcher dùng `common::threading`)
            └── platform/                  # Backend đồ họa & tiến trình hệ thống
                ├── mod.rs
                ├── init.rs                # Chọn backend chạy thật (`udev`) hoặc chạy lồng (`winit`)
                ├── winit.rs               # Backend Winit phục vụ dev/test trên X11/Wayland lồng nhau
                ├── frame_pacing.rs        # Gửi frame callback và đồng bộ nhịp render
                ├── orientation.rs         # Lấy transform ưu tiên cho từng output
                ├── process.rs             # Khởi chạy lệnh/shortcut từ hệ thống
                ├── models/                # Cấu trúc thiết bị DRM/libseat và trạng thái udev (`config.rs`, `device.rs`)
                └── udev/                  # Backend KMS/DRM, EGL/GBM và LibSeat trên phần cứng thật (`context`, `gpu`, `handler`, `init`, `render`)
```

---

## Ý nghĩa từng phần (Kiến trúc Hexagonal)

### 1. Quy tắc phụ thuộc (Dependency Rule)
- **`domain`** là lõi thuần túy: hoàn toàn không phụ thuộc `smithay`, `gtk4`, `services`, `ui-kit`, `cairo` hay lời gọi I/O hệ thống; chỉ dùng `std` và các kiểu dùng chung từ `common`.
- **`application`** điều phối ca sử dụng phím tắt (`ShortcutService`, `ShortcutRegistry`) dựa trên `domain` và các trait port trong `application/ports`.
- **`adapters`** hiện thực toàn bộ tích hợp hệ thống thực tế:
  - `adapters/outbound`: đọc `keymap.toml`/`GestureConfig`, ánh xạ hướng màn hình, spawn tiến trình và điều khiển phần cứng/display qua `udev`/DRM/GBM/EGL hoặc `winit`.
  - `adapters/inbound`: chạy Unix socket IPC router và toàn bộ Smithay compositor + GTK4 shell (`settings`, `screenshot`, `filedialog`).
- **`bootstrap.rs`** là *Composition Root* điều phối khởi tạo logger, xử lý các nhánh CLI phụ (`--settings`, `--screenshot-editor`, hộp thoại file), dựng `Wiring` và khởi chạy vòng lặp compositor, đồng thời `lib.rs::run()` đảm bảo gọi `common::threading::shutdown_all()` khi kết thúc.

### 2. Giải thích chi tiết từng khối chính
- **`src/domain/`**: Chứa hình học cửa sổ độc lập Smithay (`geometry.rs`), hit-test layout titlebar (`titlebar.rs`), bảng mã phím (`keysyms.rs`), chính sách cử chỉ (`gesture.rs`) và parser/matcher phím tắt (`shortcuts/`).
- **`src/application/`**: Tách riêng `ShortcutRegistry` (quản lý phím tắt đăng ký động qua IPC từ các tiến trình DE) và `ShortcutService` (nạp, theo dõi thay đổi từ `keymap.toml` và thực thi lệnh qua port).
- **`src/adapters/inbound/ipc/`**: Bus giao tiếp song công dạng dòng JSON trên Unix socket, hỗ trợ `Request`/`Response`, `Publish`/`Subscribe` theo topic và cơ chế `retained` event với TTL.
- **`src/adapters/inbound/compositor/`**:
  - `app/`: Trung tâm `BabydraState` được chia tách rõ giữa `wiring.rs` (tiêm phụ thuộc), `runtime.rs` (chạy event loop + autostart), `bridge.rs` (xử lý yêu cầu IPC), `bus/` (tích hợp router vào `calloop`) và `models/bridge/` (triển khai các internal ports cho từng module).
  - `modules/`: Đóng gói độc lập từng mảng chức năng lớn (`blur` Dual-Kawase GL, `input` bàn phím/IME/chuột/touch/touchpad, `wayland` protocol delegates, `window` animation/sizing/titlebar, `auto_rotate`, `render`, `shell`).
- **`src/adapters/outbound/`**: Cô lập `services::config`, backend `udev`/`winit` và trình khởi chạy tiến trình con khỏi phần lõi compositor.

---

## Kiểm tra & Build

```sh
cargo fmt --all -- --check
cargo clippy -p babydra-wm --all-targets -- -D warnings
cargo test -p babydra-wm
cargo build -p babydra-wm --bin babydra-wm
```
