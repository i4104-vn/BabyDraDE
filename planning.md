# Kế hoạch tái cấu trúc `crates/features` -> `crates/greeter` & `crates/BabyDraDE`

> Trạng thái: kế hoạch đã hoàn tất. Toàn bộ nội dung của `crates/desktop-environment`
> đã được chuyển sang `crates/BabyDraDE` (package `babydra`, binary
> `babydra-desktop-environment`) và crate cũ đã được xóa. Tài liệu này chỉ còn
> giá trị lịch sử.

## 1. Mục tiêu & Kiến trúc đích

- **Xóa thư mục `crates/features/`**.
- **Tách `greeter`** ra thành crate độc lập tại `crates/greeter` (binary: `babydra-greeter`).
- **Gộp `desktop` + `topbar` + `lock`** thành **một crate duy nhất** tại `crates/desktop-environment` (binary thống nhất: `babydra-desktop-environment`), chạy trong **1 tiến trình & 1 `gtk4::Application` duy nhất** (không tách thành 2 app riêng).
- **Gỡ `lock` khỏi `crates/window-manager`**: `window-manager` không còn chứa UI GTK của màn hình khóa; khi cần khóa màn hình, WM gửi sự kiện/yêu cầu qua protocol bus (hoặc command fallback) để `desktop-environment` mở lock surface.

### Cấu trúc thư mục đích

```text
crates/
├── window-manager/              # Compositor (đã bỏ modules/shell/lock)
├── greeter/                     # Di chuyển từ crates/features/greeter
│   ├── Cargo.toml
│   └── src/
└── desktop-environment/         # Hợp nhất desktop + topbar + lock
    ├── Cargo.toml
    └── src/
        ├── main.rs              # Entrypoint duy nhất
        ├── lib.rs               # Khởi tạo 1 gtk4::Application, theme, bus, 3 module
        ├── desktop/             # Từ crates/features/desktop/src/*
        ├── topbar/              # Từ crates/features/topbar/src/*
        └── lock/                # Từ crates/window-manager/src/modules/shell/lock/*
```

---

## 2. Giải pháp tối ưu cho `desktop-environment` (1 App thống nhất)

1. **Một `gtk4::Application` duy nhất**:
   - `lib.rs` tạo 1 `gtk4::Application` với `application_id = "org.babydra.desktop-environment"` (`ApplicationFlags::NON_UNIQUE`).
   - `connect_startup`: khởi tạo `ui_kit::init_theme()`, thư mục config (`ensure_babydra_dirs()`), tray host (`start_tray_host()`), và kết nối protocol bus.
   - `connect_activate`:
     - Khởi tạo **Desktop** layer-shell window (`Layer::Background`, namespace `"babydra-desktop"`).
     - Khởi tạo **TopBar** layer-shell window (`Layer::Top`, namespace `"babydra-topbar"`) + dismiss layer.
     - Đăng ký listener nhận lệnh khóa màn hình cho **Lock** (`Layer::Overlay`, namespace `"babydra-lock"`).
2. **Chia sẻ Protocol Bus**:
   - `desktop` và `topbar` dùng chung 1 `Bus` connection (owner `"org.babydra.desktop-environment"` hoặc giữ alias tương thích) trong `desktop-environment` thay vì mở nhiều kết nối thừa.
   - Gộp vòng lặp `glib::timeout_add_local` để drain bus events cho cả `topbar` (IME/island) và `lock` (sự kiện khóa màn hình).
3. **Chuyển `lock` từ `window-manager` sang `desktop-environment`**:
   - Di chuyển toàn bộ `crates/window-manager/src/modules/shell/lock/` sang `crates/desktop-environment/src/lock/`.
   - Thay `crate::modules::shell::lock::spawn()` trong `crates/window-manager/src/app/models/bridge/system.rs` bằng việc phát sự kiện/request qua protocol bus (ví dụ topic `"system/lock"` hoặc `Event::LockScreen`) tới `desktop-environment`.
   - `lock::spawn(app)` trong `desktop-environment` gắn `ApplicationWindow` trực tiếp vào `gtk4::Application` đang chạy của `desktop-environment` (không cần tạo `gtk4::Application` mới mỗi lần khóa).

---

## 3. Checklist chi tiết từng phần

### Bước 1: Cập nhật Workspace & Cargo
- [x] Cập nhật `Cargo.toml` ở root:
  - Thay `"crates/features/desktop"`, `"crates/features/greeter"`, `"crates/features/topbar"` trong `members` và `default-members` bằng `"crates/greeter"` và `"crates/desktop-environment"`.
- [x] Tạo `crates/desktop-environment/Cargo.toml` (gộp dependencies của `desktop`, `topbar`, và phần `lock` từ `window-manager` như `pam` / `uzers` nếu có; đặt tên package/bin là `babydra-desktop-environment`).

### Bước 2: Di chuyển `greeter`
- [x] Di chuyển `crates/features/greeter` -> `crates/greeter` (`git mv`).
- [x] Kiểm tra `crates/greeter/Cargo.toml` (đảm bảo đường dẫn relative `../../libs/...` vẫn đúng vì độ sâu thư mục giảm 1 cấp: `../../../libs/...` -> `../../libs/...`).

### Bước 3: Gộp `desktop` + `topbar` + `lock` vào `crates/desktop-environment`
- [x] Di chuyển `crates/features/desktop/src/*` -> `crates/desktop-environment/src/desktop/`.
- [x] Di chuyển `crates/features/topbar/src/*` -> `crates/desktop-environment/src/topbar/`.
- [x] Di chuyển `crates/window-manager/src/modules/shell/lock/*` -> `crates/desktop-environment/src/lock/`.
- [x] Tạo `crates/desktop-environment/src/main.rs` gọi `desktop_environment::run()`.
- [x] Tạo `crates/desktop-environment/src/lib.rs`:
  - Khai báo `pub mod desktop; pub mod lock; pub mod topbar;`.
  - Hợp nhất `connect_startup` & `connect_activate` vào 1 `gtk4::Application` duy nhất.
  - Gắn `desktop::attach(&app)` và `topbar::attach(&app)` (tách từ `run()` cũ của từng crate).
  - Cập nhật `lock` để nhận `&gtk4::Application` (hoặc `gio::Application::default()`) khi hiển thị màn hình khóa.
- [x] Chuẩn hóa các `crate::...` import bên trong `desktop/`, `topbar/`, `lock/` (ví dụ `crate::bridge` -> `crate::topbar::bridge`, v.v.).

### Bước 4: Gỡ `lock` khỏi `window-manager` & nối IPC khóa màn hình
- [x] Xóa `pub(crate) mod lock;` trong `crates/window-manager/src/modules/shell/mod.rs`.
- [x] Xóa `crates/window-manager/src/modules/shell/lock/`.
- [x] Kiểm tra `crates/window-manager/Cargo.toml` để bỏ các dependency chỉ dùng cho `lock` (nếu không còn crate/module nào khác trong WM dùng).
- [x] Thêm cơ chế phát tín hiệu khóa màn hình qua protocol bus từ `crates/window-manager/src/app/models/bridge/system.rs` (`lock_screen()`) và lắng nghe tại `desktop-environment` để gọi `lock::show()`.

### Bước 5: Cập nhật Autostart, Scripts & Dọn dẹp
- [x] Xóa thư mục rỗng `crates/features/`.
- [x] Cập nhật `libs/services/src/config/models/session/autostart.rs`:
  - Đổi `vec!["babydra-desktop", "babydra-topbar"]` thành `vec!["babydra-desktop-environment"]` (và cập nhật unit test tương ứng).
- [x] Cập nhật `crates/window-manager/src/modules/shell/settings/ui/sections/system/startup/card.rs` (thay/bổ sung `babydra-desktop-environment`).
- [x] Cập nhật `scripts/06-build-install.sh`: thay `babydra-desktop` + `babydra-topbar` bằng `babydra-desktop-environment`.

### Bước 6: Kiểm tra & Xác nhận
- [x] `cargo fmt --check`
- [x] `cargo clippy --all-targets --all-features -- -D warnings`
- [x] `cargo test --workspace`
