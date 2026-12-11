# crates/BabyDraDE — Ứng dụng shell desktop

`BabyDraDE` là file thực thi shell của môi trường: nó vẽ topbar, màn hình
desktop và màn hình khóa bằng GTK4 layer-shell. Nó không phải compositor —
cửa sổ ứng dụng do `BabyDraWM` quản lý, còn shell chỉ hiển thị trạng thái hệ
thống và gửi lệnh ngược lại qua bus IPC.

Crate được tổ chức theo Hexagonal Architecture: `domain/` giữ mô hình dữ
liệu thuần của shell, `application/` định nghĩa use case và port,
`adapters/inbound/` là toàn bộ giao diện GTK, `adapters/outbound/` cài đặt
các port bằng cách gọi `libs/services` và bus, `bootstrap/` nối mọi thứ lại.

## 1. Thông tin nhanh

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `crates/BabyDraDE/` |
| File thực thi & thư viện | Binary `BabyDraDE`, thư viện `babydrade` |
| Phụ thuộc nội bộ | `libs/common`, `libs/services`, `libs/ui-kit`, `libs/animation` (feature `gtk`) |
| Phụ thuộc ngoài chính | `gtk4`, `gtk4-layer-shell`, `glib`/`gio`, `cairo-rs`, `gdk-pixbuf`, `tokio` (sync/macros), `chrono`, `dirs` |
| Kích thước | 246 file `.rs` trong `src/` |
| Khởi động mặc định | Được `BabyDraWM` chạy theo autostart khi compositor khởi động (xem [configuration.md](../configuration.md#1-vị-trí-các-file)) |

## 2. Vị trí trong hệ thống

```text
BabyDraWM (compositor)                BabyDraDE (shell này)
  router bus  <--- abstract socket --->  adapters/outbound/protocol (rút sự kiện)
        ^                                      |
        |  cửa sổ, focus, IME state            v
        +--------------  inbound GTK  <--- application (query/command)
                              |                     ^
                              v                     |
                        topbar/island/desktop/lock  |
                              ^                     |
                              +---- outbound adapters (services, D-Bus, PAM)
```

Luồng dữ liệu điển hình: dữ liệu hệ thống (pin, âm lượng, mạng, cửa sổ đang
focus, media đang phát) được đọc ở outbound adapter hoặc nhận qua bus, đi
qua một query trong `application/`, rồi inbound adapter vẽ lại đúng phần
giao diện liên quan.

## 3. Cây thư mục

```text
crates/BabyDraDE/
├── Cargo.toml
└── src/
    ├── main.rs                  # Khởi tạo tracing, gọi babydrade::run(),
    │                            #   đóng threading khi thoát
    ├── lib.rs                   # pub mod adapters/application/bootstrap/domain;
    │                            #   re-export bootstrap::run
    ├── bootstrap/               # Composition root — nơi duy nhất nối implementation
    │   ├── mod.rs               # run() = app::run; re-export lock request/show take
    │   ├── app.rs               # Dựng AppRuntime (query, port, adapter hệ thống),
    │   │                        #   gắn desktop/topbar/lock, vòng rút sự kiện bus 50 ms
    │   └── lock.rs              # Phiên khóa dùng chung (OnceLock<LockSession>),
    │                            #   nối presenter + PamPasswordVerifier
    ├── domain/                  # Mô hình và quy tắc thuần của shell
    │   ├── mod.rs
    │   ├── motion.rs            # Preset chuyển động riêng của shell (popover,
    │   │                        #   island, tray, skeleton, wallpaper, lock)
    │   ├── lock.rs              # LockSession: trạng thái phiên khóa, hàng đợi yêu cầu
    │   ├── ports.rs             # PasswordVerifier (port xác thực mật khẩu)
    │   ├── desktop/
    │   │   ├── mod.rs
    │   │   ├── entry.rs         # DesktopEntry: tên, đường dẫn, icon, is_dir
    │   │   ├── grid.rs          # Số hàng tối đa, vị trí mặc định của lưới icon
    │   │   └── wallpaper.rs     # should_apply: có áp hình nền mới hay không
    │   ├── island/
    │   │   ├── mod.rs
    │   │   ├── arbitration.rs   # ViewCandidate + thứ tự ưu tiên khi nhiều
    │   │   │                    #   thông báo island cùng muốn hiển thị
    │   │   ├── view_state.rs    # ViewState: yêu cầu hiển thị, hết hạn, sequence
    │   │   ├── device/          # battery.rs, bluetooth.rs, ime.rs, network.rs, volume.rs
    │   │   └── feature/         # clipboard.rs, media.rs, recording.rs
    │   └── topbar/
    │       ├── mod.rs
    │       ├── host.rs          # HostDetails cho mục thông tin máy
    │       ├── menu.rs          # MenuAction, MenuItem của menu topbar
    │       ├── metrics.rs       # SystemMetrics, Temperature, StorageUsage
    │       └── tray.rs          # TrayItem của khay hệ thống
    ├── application/             # Use case + port
    │   ├── mod.rs
    │   ├── commands/
    │   │   ├── mod.rs
    │   │   ├── power.rs         # ExecutePowerActionCommand/Handler
    │   │   ├── lock/            # RequestLock, ShowLockScreen, Authenticate,
    │   │   │                    #   TakeLockRequest (+ session)
    │   │   └── topbar/          # audio.rs (âm lượng/mute), display.rs (độ sáng)
    │   ├── queries/
    │   │   ├── mod.rs
    │   │   ├── left_pill.rs     # LeftPillQueryHandler: preload pill trái topbar
    │   │   └── topbar.rs        # TopbarQueryHandler: island/system/tray preload
    │   └── ports/
    │       ├── mod.rs           # Gom các nhóm port con
    │       ├── security/        # lock_screen.rs (LockScreenPresenter),
    │       │                    #   power.rs (PowerActionPort), recording.rs (RecordingPort)
    │       ├── system/          # capture.rs, desktop.rs, topbar.rs (đọc),
    │       │                    #   topbar_commands.rs (ghi)
    │       └── topbar/          # audio_display.rs, connectivity.rs,
    │                            #   media_clipboard.rs, metrics_battery.rs, shell_tray.rs
    └── adapters/
        ├── mod.rs
        ├── inbound/             # Toàn bộ giao diện GTK (điều khiển hệ thống)
        │   ├── mod.rs
        │   ├── preload.rs       # Nạp trước dữ liệu topbar/desktop lúc khởi động
        │   ├── desktop/
        │   │   ├── mod.rs       # attach(app, port)
        │   │   ├── bridge.rs    # Cờ nạp lại khi nhận ConfigReloaded
        │   │   ├── view.rs      # Bố cục desktop tổng thể
        │   │   ├── grid/        # mod.rs, view.rs (DesktopGrid), render.rs (icon widget)
        │   │   └── wallpaper/   # mod.rs, imp.rs, view.rs,
        │   │                    #   render.rs — hình nền vẽ bằng widget tùy biến
        │   ├── lock/
        │   │   ├── mod.rs
        │   │   ├── presenter.rs # GtkLockPresenter: cài port LockScreenPresenter
        │   │   ├── window.rs    # Cửa sổ khóa layer-shell
        │   │   ├── widgets.rs   # Ô nhập mật khẩu, avatar, dòng trạng thái
        │   │   ├── transition.rs# Hiệu ứng vào/ra của màn hình khóa
        │   │   └── wallpaper.rs # Nạp trước hình nền khóa (preload_wallpaper)
        │   └── topbar/
        │       ├── mod.rs       # attach: dựng topbar đầy đủ
        │       ├── bridge.rs    # Chuyển Event::ImeStateChanged của bus thành
        │       │                #   cập nhật chỉ báo IME
        │       ├── view.rs      # Bố cục tổng thể topbar
        │       ├── skeleton.rs  # Khung chờ lúc topbar mới khởi động
        │       ├── overlay.rs   # Lớp phủ cho panel/popover trên topbar
        │       ├── control/     # Cụm điều khiển bên phải topbar
        │       │   ├── mod.rs
        │       │   ├── layout.rs / panel.rs
        │       │   ├── clock/           # mod.rs, widget.rs, calendar.rs, render.rs
        │       │   ├── control_center/  # Center điều khiển: modal, panel,
        │       │   │                    #   modules/{device,network}, sections/
        │       │   ├── status/          # Trạng thái: indicators/ (battery, network)
        │       │   │                    #   và popover/ (battery, network, volume)
        │       │   ├── system_monitor/  # mod.rs, monitor.rs, render.rs (biểu đồ)
        │       │   └── tray/            # controller, ime, menu, temperature, render
        │       ├── island/      # Dynamic Island: engine điều phối hiển thị thông báo
        │       │   ├── mod.rs
        │       │   ├── registry.rs        # register_all(gắn mọi feature)
        │       │   ├── engine/            # mod, arbitration, builder, context,
        │       │   │                      #   feature (trait), handle
        │       │   ├── services/          # mod, ipc (trigger qua bus), poller
        │       │   ├── ui/                # capsule, motion/, popover/
        │       │   └── features/          # clipboard/, media/, power/,
        │       │                          #   recording/, system/, welcome/, default
        │       └── system/      # Phần bên trái topbar
        │           ├── mod.rs
        │           ├── buttons.rs       # logo_button, pill
        │           └── app_menu/        # mod, dbus, identity, menu, render, widget
        └── outbound/            # Cài đặt port bằng hệ thống thật
            ├── mod.rs
            ├── protocol.rs      # Kết nối bus (services::protocol::Bus) + drain()
            ├── pam.rs           # PamPasswordVerifier: PasswordVerifier qua PAM
            ├── capture.rs       # SystemCaptureAdapter (CapturePort)
            ├── desktop.rs       # SystemDesktopAdapter (DesktopPort)
            ├── tray.rs          # Đọc/kích hoạt mục tray và menu ứng dụng
            ├── in_memory/       # Adapter giả cho test: power.rs, topbar.rs
            ├── island/
            │   ├── mod.rs
            │   ├── clipboard.rs # Lịch sử clipboard, revision, sao chép vào hệ thống
            │   ├── media.rs     # Metadata media + artwork qua polling
            │   └── recording.rs # SystemRecordingAdapter (độ dài, trạng thái)
            └── system/
                ├── mod.rs
                ├── topbar.rs            # SystemTopbarAdapter: cài nhiều port đọc
                ├── power.rs             # SystemPowerAdapter (systemctl)
                ├── device/              # battery.rs, bluetooth.rs, night_light.rs
                └── network/             # Adapter mạng (status/snapshot)
```

## 4. Mô tả từng phần

### 4.1 `domain/`

- `desktop/entry.rs`: mục biểu tượng trên desktop. Kiểm tra tên/đường dẫn/
  icon và phân biệt thư mục bằng `try_new` (loại mục không hợp lệ).
- `desktop/grid.rs`: quy tắc lưới — số hàng tối đa suy từ kích thước màn
  hình và vị trí mặc định cho mục mới.
- `desktop/wallpaper.rs`: `should_apply` quyết định hình nền mới có khác
  hình nền đang hiển thị hay không, tránh vẽ lại thừa.
- `island/device/*` và `island/feature/*`: dữ liệu thuần cho từng loại thông
  báo island (đọc pin, thiết bị bluetooth đã kết nối, ảnh chụp nhanh IME,
  trạng thái mạng/băng thông, âm lượng, mục clipboard, metadata trình phát,
  cấu hình ghi hình). Class "Watch" trong `battery.rs` tính thời điểm nên
  nhắc pin yếu.
- `island/arbitration.rs` + `view_state.rs`: khi nhiều sự kiện cùng muốn mở
  island (ví dụ vừa đổi âm lượng vừa pin yếu), module này sắp xếp ứng viên
  theo độ ưu tiên và quản lý lượt hiển thị (sequence, thời gian hết hạn).
- `topbar/metrics.rs`, `host.rs`, `tray.rs`, `menu.rs`: mô hình dữ liệu cho
  system monitor, mục thông tin máy, khay hệ thống và menu ngữ cảnh.
- `lock.rs`: `LockSession` giữ trạng thái phiên khóa và yêu cầu khóa đang
  chờ; máy trạng thái ở đây được test không cần GTK.
- `motion.rs`: preset chuyển động riêng của shell (đăng ký tập trung tại
  một nơi): popover vào/ra, island mở rộng/thu hẹp/đổi kích thước, tray màn
  hình rộng/thu hẹp, skeleton pop, fade hình nền, lock vào/ra. Gọi site chỉ
  gọi hàm đặt tên theo hành động.

### 4.2 `application/`

- Query: `LeftPillQueryHandler` và `TopbarQueryHandler` đóng gói việc nạp
  trước dữ liệu cho topbar (pill trái, island, hệ thống, tray). Tách query
  khỏi widget giúp dữ liệu được nạp một lần ở bootstrap rồi truyền xuống
  các bề mặt thay vì mỗi widget tự truy vấn.
- Command: khóa màn hình theo từng bước tách riêng (request -> take ->
  show -> authenticate), lệnh nguồn (power), lệnh âm lượng/độ sáng của
  topbar. Mỗi command có handler nhận port của nó và trả `ApplicationError`.
- Port: các trait đọc/ghi tách theo nhóm khả năng (audio/display,
  connectivity, media/clipboard, metrics/battery, shell/tray, security).
  Adapter inbound không gọi trực tiếp `services`; chúng gọi port, giúp test
  bằng adapter `in_memory/`.

### 4.3 `adapters/inbound/desktop/`

- `mod.rs::attach(app, port)` dựng bề mặt desktop layer-shell và gắn
  wallpaper phía dưới lưới biểu tượng.
- `wallpaper/`: widget hình nền tùy biến (`imp.rs`, `render.rs`) tải texture
  từ file, hỗ trợ đóng băng khung hình nền khi cần chụp màn hình khóa.
- `grid/`: lưới biểu tượng desktop; mỗi mục có widget icon, click mở ứng
  dụng/thư mục, kéo thả cập nhật vị trí qua `services::config::desktop_layout`.
- `bridge.rs`: cờ `take_reload` cho vòng lặp chính biết cấu hình desktop cần
  dựng lại sau `ConfigReloaded`.

### 4.4 `adapters/inbound/lock/`

Màn hình khóa là một cửa sổ layer-shell riêng, chỉ được hiện khi có yêu cầu:

- `presenter.rs`: `GtkLockPresenter` cài `LockScreenPresenter` của
  application — hiển thị bề mặt, chờ nhập, gọi `AuthenticateHandler` với
  `PamPasswordVerifier`, báo kết quả về cho session.
- `window.rs`, `widgets.rs`: bố cục — hình nền mờ dần, đồng hồ, avatar, ô
  mật khẩu, dòng trạng thái và thông báo lỗi xác thực.
- `transition.rs`: hiệu ứng vào/ra dùng preset trong `domain/motion.rs` +
  `libs/animation` (backdrop zoom, card trượt/thở).
- `wallpaper.rs::preload_wallpaper(port)`: tải trước hình nền khóa bằng
  `CapturePort`/`DesktopPort` ngay khi shell khởi động và mỗi lần cấu hình
  đổi, để lúc khóa không phải chờ đọc đĩa.

Tại sao cần nền đã nạp trước: nếu đọc file hình nền tại thời điểm khóa, độ
trễ và lỗi đọc file sẽ hiện ra đúng lúc người dùng đang chờ mở khóa.

### 4.5 `adapters/inbound/topbar/`

- `mod.rs::attach(...)` dựng toàn bộ topbar: pill trái, cụm điều khiển
  phải, island ở giữa, và đăng ký dọn dẹp khi panel đóng.
- `system/`: bên trái topbar — nút logo mở menu/launcher, pill hiển thị ứng
  dụng đang hoạt động, `app_menu/` nạp menu D-Bus của ứng dụng focus
  (xác định danh tính tiến trình/cửa sổ trong `identity.rs`), tải menu qua
  nhiều nguồn trong `dbus.rs`, vẽ thành các hàng menu.
- `control/clock/`: đồng hồ dạng pill, bấm mở lịch tháng.
- `control/status/`: các chỉ báo nhỏ bên phải (pin, mạng, âm lượng...) kèm
  popover chi tiết cho từng chỉ báo (`popover/battery|network|volume.rs`),
  có cơ chế đóng mọi popover (`popdown_all`).
- `control/system_monitor/`: biểu đồ sống CPU/RAM/đĩa/nhiệt độ trong panel
  trượt, dùng `drawing::chart` của ui-kit.
- `control/control_center/`: trung tâm điều khiển dạng modal: lưới toggle
  nhanh (wifi, bluetooth, vpn, ánh sáng ban đêm, không làm phiền), slider
  âm lượng/độ sáng, danh sách đĩa, điều khiển tray ở `device/topbar.rs`.
- `control/tray/`: khay ứng dụng nền; mỗi mục có icon, menu chuột phải và
  kích hoạt qua `services::ui::tray`. `ime.rs` là mục chỉ báo bộ gõ trên
  tray, `temperature.rs` hiển thị nhiệt độ tóm tắt.
- `skeleton.rs`: khung chờ topbar lúc mới gắn, thay bằng nội dung thật khi
  query preload trả dữ liệu — tránh topbar trống nhấp nháy.
- `bridge.rs`: nhận `Event::ImeStateChanged` từ bus (qua vòng rút sự kiện
  50 ms ở bootstrap) và cập nhật chỉ báo IME trên topbar/island.

### 4.6 Dynamic Island (`adapters/inbound/topbar/island/`)

Island là capsule ở giữa topbar, mở rộng thành popover khi có thông báo hệ
thống quan trọng. Kiến trúc con chia ba phần:

- Engine (`engine/`): `IslandEngine` giữ capsule và danh sách feature đã
  đăng ký. `IslandCtx` là ngữ cảnh một lượt hiển thị (hiện trong bao lâu,
  có bị hover không, gắn bàn phím). `IslandFeature` là trait mỗi loại thông
  báo cài đặt. `arbitration` trong domain quyết định thông báo nào thắng khi
  nhiều cái cùng đến.
- Services (`services/`): `ipc.rs` đăng ký các trigger theo bus (ví dụ đổi
  độ sáng/âm lượng từ phím cứng phát lên island), `poller.rs` là helper
  polling có cache cho dữ liệu thay đổi chậm (pin, nhiệt độ).
- Features (`features/`): clipboard (popover lịch sử + điều khiển bàn phím/
  chuột), media (metadata và visualizer sóng âm, polling playerctl),
  power (nút tắt/khởi động lại/đăng xuất), recording (điều khiển ghi màn
  hình gồm chọn vùng, âm thanh, bắt đầu/dừng/tạm dừng, popover cài đặt),
  system (kết nối: mạng/bluetooth/IME; phần cứng: pin/độ sáng/âm lượng),
  welcome (lời chào khi mở island lần đầu), default (trạng thái mặc định
  khi không có thông báo nào).

Mỗi feature có cấu trúc con nhất quán `feature.rs` + `ui/` + (khi cần)
`controller/` và `service/`, nên thêm một loại thông báo mới là thêm một
feature và đăng ký trong `registry.rs::register_all`, không sửa engine.

UI của island (`ui/capsule.rs`, `ui/motion/`, `ui/popover/`) chịu trách
nhiệm hình dạng notch/capsule và chuyển động mở rộng bằng preset trong
`domain/motion.rs`; logic quyết định hiển thị gì nằm ở engine/domain chứ
không ở widget.

### 4.7 `adapters/outbound/`

Nơi duy nhất trong shell gọi hệ thống thật:

- `protocol.rs`: kết nối `services::protocol::Bus`, hàm `drain()` lấy các
  sự kiện đã tới hàng đợi để vòng 50 ms ở bootstrap xử lý.
- `system/topbar.rs`: `SystemTopbarAdapter` cài nhiều port đọc cùng lúc
  (cửa sổ, metrics, pin, mạng, bluetooth, âm lượng, độ sáng, tray, menu,
  clipboard, media) bằng cách ủy quyền cho `libs/services` tương ứng.
  `initialize_runtime()` khởi tạo các poller dùng chung khi shell bật.
- `system/device/*`, `system/network/`: đọc pin qua `device/battery.rs`
  (kèm trạng thái AC), bluetooth qua `device/bluetooth.rs`, ánh sáng ban
  đêm qua `night_light.rs`, trạng thái mạng qua `network/adapter.rs`.
- `system/power.rs`: `SystemPowerAdapter` chạy lệnh nguồn qua `systemctl`.
- `pam.rs`: `PamPasswordVerifier` cài `PasswordVerifier` (domain port) bằng
  thư viện PAM của hệ thống qua `services::auth`.
- `desktop.rs`, `capture.rs`: cảng desktop (lấy danh mục, hình nền) và chụp
  màn hình phục vụ nền khóa.
- `tray.rs`: đọc danh sách tray, kích hoạt mục và mở menu ứng dụng cho
  một mục tray.
- `island/*`: lịch sử clipboard và `copy_to_system`, metadata/artwork
  media, adapter ghi màn hình (`SystemRecordingAdapter`: trạng thái, thời
  lượng, thư mục đích).
- `in_memory/`: các adapter giả ghi lại lệnh đã gọi, dùng cho test của
  application mà không cần hệ thống thật (`failing`/`recorded` cho power).

## 5. Cách thức hoạt động

### 5.1 Khởi động

```text
main.rs -> tracing -> babydrade::run()                  (bootstrap/app.rs)
  -> GTK Application (GDK_BACKEND=wayland nếu chưa đặt)
  -> startup: ui_kit::init_theme() + SystemTopbarAdapter::initialize_runtime()
  -> activate -> attach():
       desktop::attach(app, desktop_port)
       topbar::attach(app, left_pill_query, topbar_query, topbar_reader,
                      power_action, topbar_commands, desktop_port, recording_port)
       lock::preload_wallpaper(desktop_port)
       timeout 50 ms: drain bus
           ConfigReloaded   -> đánh dấu tải lại desktop + nạp lại hình nền khóa
           LockScreen       -> lock::request() (đưa yêu cầu vào LockSession)
           ImeStateChanged  -> topbar::bridge cập nhật chỉ báo IME
           (có yêu cầu khóa được lấy) -> lock::show() dựng presenter và hiện
```

### 5.2 Làm tươi dữ liệu

Dữ liệu topbar đi theo hai đường, không trộn lẫn:

1. Đẩy theo sự kiện: thay đổi cấu hình, trạng thái bộ gõ, yêu cầu khóa màn
   hình đến qua bus và được xử lý ở vòng 50 ms.
2. Kéo theo nhịp: các poller trong outbound/island services đọc lại pin,
   nhiệt độ, media, mạng theo chu kỳ và chỉ phát thay đổi khi giá trị thật
   sự đổi, giảm tải cho D-Bus và tránh vẽ lại thừa.

### 5.3 Khóa màn hình

```text
phím tắt / lệnh nguồn / sự kiện LockScreen
  -> RequestLockHandler (domain LockSession nhận yêu cầu, từ chối trùng)
  -> vòng 50 ms lấy yêu cầu -> ShowLockScreenHandler
      -> GtkLockPresenter hiện bề mặt khóa layer-shell (nền đã preload)
      -> người dùng gõ mật khẩu -> AuthenticateHandler + PamPasswordVerifier
           đúng: session.finish, presenter đóng bề mặt
           sai quá số lần cấu hình: presenter giữ bề mặt, báo lỗi, thử lại
```

### 5.4 Dynamic Island

Poller/IPC trigger phát một ứng viên hiển thị về engine; arbitration của
domain chấm độ ưu tiên so với thứ tự đăng ký và thời gian advisory của các
feature; engine mở capsule bằng motion đã cấu hình, hiện popover của feature
thắng, và tự đóng khi hết thời gian hoặc bị hủy bởi tương tác mới. Các nút
hoàn toàn do từng feature tự gắn handler; engine chỉ điều phối khung hiển
thị.

## 6. Phụ thuộc và liên hệ

- Nội bộ: `common` (protocol/enums/hằng số), `services` (hầu hết truy vấn hệ
  thống và bus client), `ui-kit` (widget/theme/icon), `animation` (chuyển
  động GTK).
- Qua bus với `BabyDraWM`: lệnh cửa sổ, đăng ký phím tắt tạm thời, đăng ký
  IME state, nhận `ConfigReloaded`, `LockScreen`, `CompositorReady`.
- Không phụ thuộc crate `BabyDraLogin` hay `ime` (bộ gõ nằm ở compositor;
  shell chỉ hiển thị trạng thái qua sự kiện).

## 7. Kiểm thử

Test tập trung ở domain (lock session, view state/arbitration, entry/grid
desktop), application với adapter `in_memory`, và một số helper outbound
(bluetooth, night light). Giao diện GTK cần môi trường Wayland để kiểm
thử trực quan. Chạy `cargo test -p BabyDraDE`.
