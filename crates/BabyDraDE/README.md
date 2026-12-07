# BabyDraDE

`BabyDraDE` là crate ứng dụng môi trường desktop chính (thay thế hoàn toàn `crates/desktop-environment` trước đây), chạy thống nhất trong **1 tiến trình & 1 `gtk4::Application` duy nhất** cho màn hình Desktop, TopBar (Control Center, Tray, Dynamic Island) và Lock Screen.

- **Package name**: `BabyDraDE`
- **Binary name**: `BabyDraDE` (`src/main.rs`)
- **Library target**: `babydrade` (`src/lib.rs`)

---

## Cấu trúc thư mục

```text
crates/BabyDraDE/
├── Cargo.toml                             # Khai báo package `BabyDraDE`, bin `BabyDraDE`, lib `babydrade`
├── README.md                              # Tài liệu kiến trúc và hướng dẫn của crate
└── src/
    ├── lib.rs                             # Export 4 tầng kiến trúc: domain, application, adapters, bootstrap
    ├── main.rs                            # Entrypoint tối giản: init tracing, gọi `babydrade::run()`, gọi `threading::shutdown_all()`
    │
    ├── bootstrap/                         # Composition Root — nơi duy nhất nối concrete adapters với use cases
    │   ├── mod.rs
    │   ├── app.rs                         # Khởi tạo `gtk4::Application`, theme, runtime adapters, vòng lặp poll protocol bus
    │   └── lock.rs                        # Điều phối trạng thái & hiển thị màn hình khóa
    │
    ├── domain/                            # Tầng nghiệp vụ thuần túy (KHÔNG import GTK, I/O, hay framework)
    │   ├── mod.rs
    │   ├── ports.rs                       # Domain outbound port thuần túy (`PasswordVerifier`)
    │   ├── desktop/                       # Nghiệp vụ màn hình nền
    │   │   ├── mod.rs
    │   │   ├── entry.rs                   # Value/Entity `DesktopEntry` kèm `try_new` kiểm tra invariant
    │   │   ├── grid.rs                    # Tính toán bố cục lưới icon (`max_rows`, `default_position`)
    │   │   └── wallpaper.rs               # Quy tắc quyết định khi nào cần áp dụng lại hình nền
    │   ├── lock.rs                        # Bounded context màn hình khóa (`LockSession`)
    │   ├── topbar/                        # Models miền dữ liệu của thanh topbar
    │   │   ├── mod.rs
    │   │   ├── host.rs                    # `HostDetails` (thông tin máy/OS/kernel)
    │   │   ├── menu.rs                    # `MenuItem`, `MenuAction` (app menu & tray menu)
    │   │   ├── metrics.rs                 # `SystemMetrics`, `Temperature`, `StorageUsage`
    │   │   └── tray.rs                    # `TrayItem`
    │   └── island/                        # Bounded context Dynamic Island
    │       ├── mod.rs
    │       ├── arbitration.rs             # Thuật toán phân xử độ ưu tiên hiển thị view trên Island
    │       ├── view_state.rs              # Vòng đời hiển thị/hết hạn/tạm ẩn (`ViewState`)
    │       ├── device/                    # Trạng thái thiết bị (`battery`, `bluetooth`, `ime`, `network`, `volume`)
    │       └── feature/                   # Models tính năng (`clipboard`, `media`, `recording`)
    │
    ├── application/                       # Tầng điều phối Use Cases (chỉ phụ thuộc `domain` & `common`)
    │   ├── mod.rs
    │   ├── ports/                         # Khai báo các Port (Input/Output interfaces)
    │   │   ├── mod.rs
    │   │   ├── security/                  # `LockScreenPresenter`, `PowerActionPort`, `RecordingPort`
    │   │   ├── system/                    # `CapturePort`, `DesktopPort`, `TopbarReadPort`, `TopbarCommandPort`
    │   │   └── topbar/                    # Các capability ports tách nhỏ (`audio_display`, `connectivity`, `media_clipboard`, `metrics_battery`, `shell_tray`)
    │   ├── commands/                      # State-changing use cases (1 hành động = 1 file)
    │   │   ├── mod.rs
    │   │   ├── lock/                      # `authenticate`, `request_lock`, `show_lock`, `take_lock_request`, `session`
    │   │   ├── power.rs                   # `ExecutePowerActionHandler`
    │   │   └── topbar/                    # `audio` (`AudioCommandHandler`), `display` (`DisplayCommandHandler`)
    │   └── queries/                       # Read-only use cases phục vụ preload song song lúc khởi động
    │       ├── mod.rs
    │       ├── left_pill.rs               # `LeftPillQueryHandler` (nạp `LeftPillPreload`)
    │       └── topbar.rs                  # `TopbarQueryHandler` (nạp `TopbarPreload`)
    │
    └── adapters/                          # Tầng giao tiếp với thế giới bên ngoài (GTK4, D-Bus, PAM, OS, ...)
        ├── mod.rs
        ├── inbound/                       # Driving Adapters — nhận sự kiện từ UI/IPC và điều khiển giao diện
        │   ├── mod.rs
        │   ├── preload.rs                 # Worker chạy nền bằng `common::threading` để nạp dữ liệu khởi động
        │   ├── desktop/                   # UI màn hình nền (`grid/`, `wallpaper/`, `bridge.rs`, `view.rs`)
        │   ├── lock/                      # UI màn hình khóa (`window.rs`, `widgets.rs`, `transition.rs`, `wallpaper.rs`, `presenter.rs`)
        │   └── topbar/                    # UI thanh trên (`view.rs`, `skeleton.rs`, `overlay.rs`, `bridge.rs`)
        │       ├── system/                # Cụm trái: logo button, pill thông tin hệ thống, app menu (D-Bus menu)
        │       ├── island/                # Cụm giữa: `engine/`, `services/` (`ipc`, `poller`), `ui/`, `features/`
        │       └── control/               # Cụm phải: `clock/`, `control_center/`, `status/`, `system_monitor/`, `tray/`, `layout.rs`
        └── outbound/                      # Driven Adapters — hiện thực hóa các Port bằng dịch vụ hệ thống thật hoặc fake
            ├── mod.rs
            ├── capture.rs                 # Chụp màn hình nền (`grim`) qua `CapturePort`
            ├── desktop.rs                 # Đọc/tạo/xóa file Desktop, mở terminal, đổi wallpaper qua `DesktopPort`
            ├── island/                    # Adapter phụ trợ cho `clipboard`, `media` (`playerctl`), `recording` (`RecordingPort`)
            ├── pam.rs                     # Xác thực mật khẩu hệ thống qua PAM (`PasswordVerifier`)
            ├── protocol.rs                # Kết nối socket protocol bus với compositor
            ├── system/                    # `SystemTopbarAdapter`, `SystemPowerAdapter`, `device/` (`battery`, `bluetooth`, `night_light`), `network/`
            ├── tray.rs                    # Giao tiếp StatusNotifierItem / DBusMenu cho tray & app menu
            └── in_memory/                 # Test fakes (`#[cfg(test)]`) phục vụ unit test tầng `application`
```

---

## Ý nghĩa từng phần (Kiến trúc Hexagonal & DDD)

### 1. Quy tắc phụ thuộc (Dependency Rule)
- **`domain`** nằm ở lõi trong cùng: chỉ phụ thuộc `std` và `common` (enums/constants dùng chung), tuyệt đối không biết đến GTK4, D-Bus, hay I/O hệ thống.
- **`application`** điều phối use case dựa trên `domain` và các trait trong `application/ports`.
- **`adapters`** chứa toàn bộ code phụ thuộc công nghệ cụ thể (`gtk4`, `gtk4-layer-shell`, `services`, `ui-kit`, `animation`, `playerctl`, `grim`, `bluetoothctl`, PAM).
- **`bootstrap`** là *Composition Root* duy nhất khởi tạo các concrete adapter và tiêm (`Arc<dyn Port>`) vào ứng dụng.

### 2. Giải thích chi tiết từng thư mục
- **`src/domain/`**:
  - `lock.rs`: Aggregate `LockSession` bảo vệ máy trạng thái (`Idle` → `Requested` → `Active`), không cho phép bật màn hình khóa chồng chéo.
  - `desktop/`: Logic thuần cho lưới icon (`grid.rs`), ràng buộc dữ liệu `DesktopEntry::try_new` (`entry.rs`) và kiểm tra đường dẫn wallpaper (`wallpaper.rs`).
  - `island/`: Bộ phân xử thứ tự ưu tiên hiển thị (`arbitration.rs`), vòng đời đếm ngược (`view_state.rs`) và mô hình dữ liệu thiết bị/tính năng.
  - `topbar/` & `ports/`: Các model dữ liệu cho topbar và trait `PasswordVerifier`.
- **`src/application/`**:
  - `ports/`: Tách các interface theo từng nhóm năng lực nhỏ (*Interface Segregation*): `topbar/` (`Audio*`, `Brightness*`, `Network*`, `Bluetooth*`, `Metrics*`, `Tray*`, `AppMenu*`, `Window*`, `Media*`, `Clipboard*`), `security/` và `system/`.
  - `commands/`: Xử lý các lệnh thay đổi trạng thái (xác thực/mở khóa, lệnh nguồn `ExecutePowerActionHandler`, điều chỉnh âm lượng/độ sáng kèm validate/clamp).
  - `queries/`: Nạp dữ liệu song song trước khi render UI (`LeftPillQueryHandler`, `TopbarQueryHandler`).
- **`src/adapters/inbound/`**:
  - `desktop/`: Dựng cửa sổ nền `Layer::Background`, hiệu ứng mở khóa/đổi wallpaper (`wallpaper/imp.rs` + `render.rs`) và lưới icon kéo thả (`grid/`).
  - `lock/`: Dựng cửa sổ khóa toàn màn hình trên mọi monitor, xử lý nhập mật khẩu và animation làm mờ nền (`transition.rs`).
  - `topbar/`: Dựng thanh topbar `Layer::Top` với 3 cụm (`system/`, `island/`, `control/`), khung skeleton preload và hiệu ứng pop-in từng icon (`skeleton.rs`), đồng thời chạy IPC/poller nền (`island/services/`) dùng `common::threading::spawn_registered`.
- **`src/adapters/outbound/`**:
  - Chuyển đổi dữ liệu giữa hệ điều hành (`services`, CLI/D-Bus/PAM) và các kiểu dữ liệu của `domain`.
  - `in_memory/`: Các adapter giả lập trong bộ nhớ chỉ biên dịch khi chạy `cargo test`, giúp test nhanh và độc lập toàn bộ `application/`.
- **`src/bootstrap/` & `src/main.rs` / `src/lib.rs`**:
  - `bootstrap/app.rs` gắn desktop + topbar vào `gtk4::Application` và tạo timer đọc sự kiện từ `protocol::bus` (`ConfigReloaded`, `LockScreen`, `ImeStateChanged`).
  - `bootstrap/lock.rs` giữ `LockSession` singleton để điều phối yêu cầu khóa màn hình.
  - `main.rs` là binary entrypoint gọi `babydrade::run()` và đảm bảo gọi `common::threading::shutdown_all()` khi thoát ứng dụng.

---

## Kiểm tra & Build

```sh
cargo fmt --all -- --check
cargo clippy -p BabyDraDE --all-targets -- -D warnings
cargo test -p BabyDraDE
cargo build -p BabyDraDE --bin BabyDraDE
```
