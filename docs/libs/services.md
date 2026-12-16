# libs/services — Dịch vụ hệ thống, cấu hình, theme và i18n

`services` là tầng truy cập hệ thống dùng chung của dự án: nó đọc/ghi cấu
hình TOML của người dùng, truy vấn phần cứng và mạng, nói chuyện với D-Bus,
quản lý clipboard/tray/menu của ứng dụng, đọc theme hệ thống và cung cấp
chuỗi dịch thuật cho giao diện. Ba binary đều dùng crate này thay vì tự viết
truy vấn hệ thống riêng, nên cùng một thông tin (pin, âm lượng, màn hình
đang hoạt động) được đọc thống nhất ở mọi nơi.

Crate này cố ý là thư viện phẳng theo chức năng, không theo Hexagonal
Architecture như hai binary lớn: mỗi module là một nhóm hàm/trait nhỏ quanh
một khả năng hệ thống, và các adapter trong binary chỉ mỏng quanh chúng.

## 1. Thông tin nhanh

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `libs/services/` |
| Phụ thuộc nội bộ | `libs/common` (feature `serde`) |
| Phụ thuộc ngoài chính | `gio`/`glib` (D-Bus), `cairo-rs`, `cursor-icon`, `notify` (theo dõi file), `serde`/`toml`, `dirs`, `url` |
| Nơi tiêu thụ | Cả ba binary và `libs/ui-kit` |

## 2. Cây thư mục

```text
libs/services/
├── Cargo.toml
└── src/
    ├── lib.rs                 # Re-export: config models, desktop, i18n trans,
    │                          #   hệ thống filedialog, ui (theme/tray/i18n)
    ├── auth.rs                # verify_password bằng PAM (màn hình khóa)
    ├── cava/                  # Visualizer phổ âm thanh CAVA cho nhạc
    │   ├── mod.rs             # Re-export API công khai của module
    │   ├── service.rs         # CavaService: chạy tiến trình cava, đọc frame nền
    │   ├── config.rs          # CavaConfig: sinh file cấu hình raw ASCII
    │   ├── frame.rs           # SpectrumFrame: mức đã chuẩn hóa 0..=1, downsample
    │   ├── error.rs           # CavaError
    │   └── tests.rs
    ├── config/                # Cấu hình người dùng trong ~/.babydra/
    │   ├── mod.rs             # Đường dẫn + hàm load/save các nhóm cấu hình
    │   ├── desktop_layout.rs  # Vị trí biểu tượng desktop (đọc/ghi theo entry)
    │   ├── models/
    │   │   ├── mod.rs         # Gom và re-export các model theo nhóm
    │   │   ├── appearance/    # blur.rs, cursor.rs, desktop.rs, display.rs, wallpaper.rs
    │   │   ├── input/         # gestures.rs, mouse.rs, touchpad.rs
    │   │   ├── session/       # autostart.rs, babydra.rs, lockscreen.rs, notification.rs
    │   │   └── system/        # clipboard.rs, power.rs
    │   ├── settings/
    │   │   ├── mod.rs
    │   │   ├── paths.rs       # Mọi đường dẫn dưới ~/.babydra (tập trung)
    │   │   ├── sections.rs    # load_*/save_* cho từng file theo nhóm
    │   │   └── setup.rs       # ensure_babydra_dirs: tạo thư mục cần thiết
    │   └── store/
    │       ├── mod.rs
    │       ├── io.rs          # Đọc/ghi file cấu hình xuống đĩa
    │       ├── sections.rs    # Đọc/migrate từng section, giữ khóa lạ khi ghi
    │       └── tests.rs
    ├── desktop/               # Dịch vụ cho màn hình desktop shell
    │   ├── mod.rs             # DesktopEntry, desktop_dir, fetch_desktop_entries
    │   ├── wallpaper.rs       # WallpaperMode, lấy/đặt hình nền
    │   ├── files/             # handler.rs (scan_home), models.rs, tests.rs
    │   └── screenshot/        # handler.rs: đường dẫn, lưu PNG, copy clipboard, notify
    ├── protocol/              # Client bus IPC về phía shell
    │   ├── mod.rs             # Re-export protocol của common + Bus
    │   ├── bus.rs             # Bus::connect (Hello/Welcome), reader thread
    │   ├── bus_io.rs          # send/request/response/publish/subscribe/recv...
    │   ├── state.rs           # Hàng đợi inbox, peer, pending theo MessageId
    │   └── tests.rs
    ├── sensors/               # Cảm biến xoay màn hình
    │   ├── mod.rs
    │   ├── tracker.rs         # RotationTracker: trọng lực -> góc xoay, đếm bước
    │   ├── worker.rs          # RotationWorker chạy nền trên common::threading
    │   ├── driver/
    │   │   ├── traits.rs      # RotationDriver, nhịp polling mặc định
    │   │   ├── factory.rs     # DriverFactory với driver tích hợp sẵn
    │   │   ├── manager.rs     # DriverManager quản lý vòng đời driver
    │   │   ├── selection.rs   # DriverSelection: chọn driver theo cấu hình
    │   │   └── tests.rs
    │   └── proxy/
    │       ├── mod.rs
    │       ├── client.rs      # Client cảm biến qua proxy/D-Bus
    │       └── sensor.rs      # Mô hình cảm biến phía client
    ├── system/                # Truy vấn và điều khiển hệ thống
    │   ├── mod.rs             # SystemService/SystemSnapshot gộp các reader
    │   ├── monitor.rs         # MonitorSnapshot CPU/RAM tổng hợp
    │   ├── certificates.rs    # CA trong hệ thống: liệt kê, cài, gỡ
    │   ├── clipboard.rs       # Lịch sử clipboard dùng chung (file + chọn lựa)
    │   ├── env.rs             # Biến môi trường của phiên (đọc/ghi file env)
    │   ├── temperature.rs     # Nguồn nhiệt độ CPU/bo mạch
    │   ├── volume.rs          # Âm lượng qua backend phát hiện (PipeWire/Pulse)
    │   ├── vpn.rs             # Kết nối VPN: trạng thái, danh sách, bật/tắt, import/xóa
    │   ├── wifi.rs            # Wifi: trạng thái radio, quét, kết nối/ngắt, quên mạng
    │   ├── hardware/          # backlight.rs, battery.rs, thermal.rs
    │   ├── host/              # info.rs (HostInfo), uptime.rs
    │   ├── network/           # mod.rs, ssid.rs, stats.rs, tests.rs
    │   ├── resources/         # cpu.rs, memory.rs, disk.rs
    │   ├── dbus_menu/         # Menu ứng dụng qua D-Bus/AT-SPI
    │   │   ├── mod.rs
    │   │   ├── models.rs      # DbusMenuItem, MenuActionRef
    │   │   ├── fetch.rs       # Lấy menu và kích hoạt mục cho app đang focus
    │   │   ├── parse.rs
    │   │   ├── discovery/     # app_id.rs, bus_names.rs, candidates.rs,
    │   │   │                  #   paths.rs, quality.rs: tìm service menu của app
    │   │   └── atspi/         # connection.rs, discovery.rs, ids.rs, menu.rs, tests.rs
    │   ├── filedialog/        # Logic duyệt file cho hộp thoại chọn file
    │   │   ├── mod.rs
    │   │   ├── browse.rs      # Khai báo browse/filter và browse/places
    │   │   ├── browse/        # filter.rs (khớp pattern), places.rs (QuickAccess)
    │   │   └── open/          # mod.rs, desktop_entry.rs, launch.rs, target.rs, tests.rs
    │   ├── shortcuts/         # Client phím tắt qua bus (đăng ký/danh sách)
    │   │   ├── mod.rs
    │   │   ├── api.rs         # ShortcutClient
    │   │   ├── api/           # client.rs, error.rs, snapshot.rs
    │   │   ├── transport/     # error.rs, mod.rs, response.rs, state.rs
    │   │   └── tests.rs
    │   └── window/            # Thông tin cửa sổ đang hoạt động
    │       ├── mod.rs
    │       ├── actions.rs     # Gửi lệnh đóng/thu nhỏ/phóng to/toàn màn hình qua bus
    │       ├── active/        # mod.rs, probe.rs, state.rs, watcher.rs
    │       ├── identity/      # cache.rs, catalogue.rs, process.rs, resolve.rs
    │       └── tests.rs
    └── ui/
        ├── mod.rs
        ├── i18n/              # Dịch thuật theo namespace
        │   ├── mod.rs         # get/set locale, persist, watch thay đổi, trans()
        │   ├── locales.rs     # Nạp JSON đã nhúng cho từng namespace
        │   ├── tests.rs
        │   └── locales/       # common|desktop|explore|file_dialog|greeter|
        │                      #   launcher|recorder|settings / {en,vi}.json
        ├── theme/             # Đọc theme hệ thống
        │   ├── mod.rs         # GtkThemeReader, re-export các nhóm con
        │   ├── model.rs       # GtkThemeConfig, DesktopTheme
        │   ├── gtk/           # css.rs, reader.rs, writer.rs (settings.ini GTK4)
        │   ├── cursor/        # reader.rs, loader.rs, xcursor.rs, mod.rs
        │   └── icons/         # reader.rs: danh sách theme/path icon
        └── tray/              # System tray (StatusNotifier)
            ├── mod.rs         # TrayItem, start_tray_host, get_tray_items, activate
            ├── discovery.rs
            ├── items.rs
            ├── registration.rs
            └── watcher.rs
```

## 3. Mô tả từng phần

### 3.1 Cấu hình (`config/`)

Đây là phần được dùng nhiều nhất. Đường dẫn tập trung trong
`settings/paths.rs` (xem bảng ở [configuration.md](../configuration.md#1-vị-trí-các-file)).
`config/mod.rs` re-export toàn bộ đường dẫn và các hàm
`load_*_config`/`save_*_config` theo nhóm, nên call site chỉ cần
`services::config::load_display_config()` mà không cần biết file nằm đâu.

Store ở `config/store/` chịu trách nhiệm đọc/ghi từng section TOML, migrate
định dạng cũ và giữ nguyên khóa lạ khi ghi lại một section. Nhờ vậy, sửa một
nhóm trong Settings không xóa các khóa do người dùng tự thêm vào file.

`desktop_layout.rs` lưu vị trí biểu tượng desktop theo từng mục, có cơ chế
đánh dấu bẩn (`flush_if_dirty`) để chỉ ghi đĩa khi thực sự thay đổi.

### 3.2 Client bus IPC (`protocol/`)

`Bus` là phía client của bus mô tả ở
[architecture.md](../architecture.md#3-bus-ipc-giữa-compositor-và-shell).
`Bus::connect(name)` mở kết nối tới router, gửi `Hello`, chờ `Welcome` kèm
danh sách peer, rồi chạy một reader thread đặt tên
`bus-reader-<name>` qua `common::threading`. Các thao tác gửi nằm trong
`bus_io.rs`: `send`, `request` (chờ phản hồi theo `MessageId` với timeout),
`respond`, `publish`, `publish_retained`, `subscribe`/`unsubscribe`,
`try_recv`/`recv_timeout`/`drain`, `peers`. Inbox, peer và các yêu cầu đang
chờ được quản lý trong `state.rs`; yêu cầu quá hạn được chuyển thành
`Incoming::Timeout` khi dọn hàng đợi.

Shell dùng client này cho mọi giao tiếp với compositor; công cụ trong
`BabyDraWM` khi chạy độc lập cũng dùng các kiểu giao thức tương ứng từ
`common` phía router.

### 3.3 Hệ thống (`system/`)

Nhóm này trả dữ liệu đã chuẩn hóa cho topbar, island và Settings:

| Module | Trả về / làm |
|---|---|
| `monitor.rs`, `resources/` | CPU, RAM, swap, đĩa (tổng/đã dùng/trống), theo từng đường dẫn hay toàn máy |
| `hardware/` | Đèn nền màn hình (đọc/đặt phần trăm), pin (phần trăm, trạng thái, công suất), vùng nhiệt |
| `temperature.rs` | Nhiệt độ CPU và các nguồn quan trọng từ cảm biến hệ thống |
| `volume.rs` | Tự phát hiện backend âm thanh, đọc/đặt âm lượng và tắt tiếng, tên thiết bị đầu ra đang hoạt động |
| `network/` | Loại mạng đang kích hoạt, SSID, thống kê giao diện và định dạng tốc độ |
| `wifi.rs`, `vpn.rs` | Bật/tắt radio, quét và kết nối wifi; trạng thái và vận hành kết nối VPN |
| `host/` | Thông tin máy (tên, phiên bản...) và thời gian hoạt động kèm định dạng đọc được |
| `certificates.rs` | Danh sách chứng chỉ CA của hệ thống, cài thêm, gỡ bỏ |
| `env.rs` | Biến môi trường lưu trong file riêng, có đọc/ghi bền vững |
| `clipboard.rs` | Chọn lựa clipboard hiện tại theo mime ưu tiên và lịch sử do shell duy trì |
| `window/` | Cửa sổ đang hoạt động (app id, tiêu đề, pid) bằng probe/watcher trên bus + tra cứu tiến trình; gửi lệnh cửa sổ (đóng, thu nhỏ, ...) bằng bus |
| `dbus_menu/` | Menu của ứng dụng đang focus: tìm service bằng ứng viên theo app id/tên bus/độ tin cậy, lấy cây menu qua cả D-BusMenu và AT-SPI dự phòng, kích hoạt mục |
| `shortcuts/` | Client đăng ký/hủy/liệt kê phím tắt qua bus, gồm snapshot toàn bộ binding hiện tại |
| `filedialog/` | Phần logic không thuộc giao diện của hộp thoại chọn file: duyệt thư mục, lọc theo pattern, nơi truy cập nhanh, mở đối tượng bằng .desktop entry |

`SystemService` trong `system/mod.rs` là điểm gom: nó giữ các reader CPU,
bộ nhớ, pin, đèn nền, nhiệt, đĩa, mạng, uptime và trả về `SystemSnapshot`
thuận tiện cho một lần làm tươi giao diện.

### 3.4 Cảm biến xoay màn hình (`sensors/`)

`RotationTracker` biến vector trọng lực thành hướng màn hình và đếm bước
đạp/xê dịch khi cần. Driver được chọn qua `DriverFactory`/`DriverSelection`:
có driver tích hợp đọc trực tiếp thiết bị và driver client qua proxy khi hệ
thống cung cấp cảm biến qua D-Bus. `RotationWorker` chạy việc đọc theo nhịp
trên thread nền có quản lý. Compositor dùng kết quả này trong module
`auto_rotate` của nó; greeter dùng cấu hình hướng đã lưu để áp dụng trước khi
vẽ khi cảm biến chưa sẵn sàng. Xem
[crates/BabyDraWM.md](../crates/BabyDraWM.md#85-tự-động-xoay-màn-hình).

### 3.5 Desktop (`desktop/`)

- `mod.rs` liệt kê các mục `.desktop` trong thư mục Desktop của người dùng
  (`fetch_desktop_entries`).
- `files/` quét cây thư mục nhà có giới hạn độ sâu/số mục để explorer/launcher
  liệt kê nhanh mà không quét toàn bộ đĩa.
- `wallpaper.rs` quản lý thư mục hình nền trong `~/.babydra/wallpaper/`,
  có hình nền mặc định nhúng sẵn và các chế độ hiển thị.
- `screenshot/` xử lý đầu ra ảnh chụp: đường dẫn mặc định, lưu PNG, chép vào
  clipboard, gửi thông báo hoàn tất.

### 3.6 Giao diện (`ui/`)

- `i18n/`: hàm `trans(namespace, key)` tra chuỗi theo locale đang chọn, có
  cơ chế theo dõi thay đổi cấu hình locale để giao diện tự vẽ lại. Dữ liệu
  là JSON nhúng sẵn theo từng namespace (common, desktop, explore,
  file_dialog, greeter, launcher, recorder, settings) với bản `vi` và `en`.
  Thêm ngôn ngữ mới nghĩa là thêm thư mục locale và đăng ký trong
  `locales.rs`.
- `theme/`: `GtkThemeReader` đọc theme GTK (đường dẫn CSS, `settings.ini`),
  theme con trỏ (kể cả phân tích file XCursor và nạp khung hình con trỏ) và
  theme icon (danh sách theme khả dụng, đường dẫn tìm kiếm).
- `tray/`: host StatusNotifier — khám phá ứng dụng tray, duy trì danh sách
  mục, đăng ký với watcher và kích hoạt mục khi người dùng bấm.

### 3.7 Visualizer CAVA cho âm nhạc (`cava/`)

`CavaService::spawn(config)` chạy tiến trình ngoài `cava -p <file cấu hình>`
và đọc stdout của nó trên thread nền `babydra-cava` (qua
`common::threading`). Đây là nhị phân tùy chọn ở runtime: kiểm tra bằng
`cava::is_available()`; khi không có, `spawn` trả `CavaError::Unavailable`.
Visualizer của island (`media/service/cava.rs` trong `BabyDraDE`) dùng nó ở
chế độ vòng đời theo trạng thái phát: chỉ chạy tiến trình khi nhạc đang
phát, dừng khi tạm dừng/dừng hẳn. Chỉ khi nhị phân `cava` không được cài
(is_program_available trả false) visualizer mới rơi về animation sóng giả
lập của `libs/animation` cho phiên phát đó; khi đã cài, nó luôn dùng cava —
kể cả lúc đang khởi động hay tiến trình kết thúc giữa chừng (thanh đứng ở
mức tối thiểu và thử khởi động lại sau khoảng giãn cách).

`CavaConfig` sinh file cấu hình khi caller không đưa đường dẫn riêng:
`method = raw`, `data_format = ascii`, `channels = mono` (trung bình hai
kênh), `sleep_timer = 0`, ghi vào `~/.cache/babydra/cava.conf` (dự phòng
thư mục tạm) — file `~/.config/cava/config` của người dùng không bị ghi đè.
Đặt `config_path` thì file đó được dùng nguyên trạng; service chỉ phân tích
theo delimiter/max range đã cấu hình. Phương thức lấy âm thanh
(`CavaInputMethod`: pulse, pipewire, alsa, fifo, jack, ...) và `source`
tùy chọn; để trống thì CAVA dùng mặc định theo bản dựng.

Mỗi frame stdout là một hàng số nguyên cách nhau bởi `bar_delimiter`
(mặc định `;`), kết thúc bằng `frame_delimiter` (mặc định newline).
`SpectrumFrame` chuẩn hóa chúng về mức `0.0..=1.0` theo
`ascii_max_range`, có `level(index)` cho từng cột và
`downsampled(target)` chia đều số cột cho các visualizer ít cột (ví dụ
5 cột của island). Caller lấy frame mới nhất không chặn bằng
`latest()` (bỏ các frame cũ trong hàng đợi) hoặc từng frame bằng
`try_recv()`; dừng bằng `stop()` hoặc thả service, tiến trình con sẽ bị
dừng và thu hồi.

### 3.8 Xác thực (`auth.rs`)

`verify_password(user, password)` dùng PAM để kiểm tra mật khẩu cho màn
hình khóa của shell. Đây là ranh giới duy nhất của crate này tiếp xúc PAM;
luồng đăng nhập đầu tiên của greeter đi qua giao thức greetd riêng, xem
[crates/BabyDraLogin.md](../crates/BabyDraLogin.md).

## 4. Cách thức hoạt động

Crate này không sở hữu vòng lặp sự kiện chính. Hai loại hành vi nó cung cấp:

1. Truy vấn đồng bộ theo yêu cầu: các reader trong `system/` đọc file
   `/proc`, `/sys`, D-Bus hoặc chạy lệnh hệ thống ngay tại thời điểm gọi.
   Shell gọi chúng theo nhịp làm tươi (polling) hoặc khi có sự kiện.
2. Theo dõi nền có chu kỳ: reader thread của bus, worker cảm biến, watcher
   file cấu hình (`notify`), watcher tray/window và reader của CAVA chạy
   trên thread do `common::threading` quản lý, đẩy dữ liệu mới về hàng đợi
   để luồng giao diện xử lý.

Hầu hết hàm truy vấn trả giá trị mặc định an toàn (âm lượng 0, pin rỗng,
mạng disconnected) khi hệ thống không cung cấp thông tin, thay vì trả lỗi
làm dừng giao diện.

## 5. Phụ thuộc và liên hệ

- Nội bộ: `libs/common` (giao thức, hằng số, threading).
- Ngoài: `gio`/`glib` cho D-Bus và tiện ích GLib, `cairo-rs` dùng trong
  đọc ảnh/theme, `cursor-icon` cho con trỏ, `notify` cho watcher file,
  `serde`/`toml` cho cấu hình, `dirs` cho đường dẫn nhà.
- Được dùng bởi cả ba binary (qua các adapter mỏng của chúng) và bởi
  `libs/ui-kit` (icons, theme, i18n). Khi một truy vấn hệ thống mới xuất
  hiện ở nhiều nơi, đặt ở đây một lần.

## 6. Kiểm thử

Các module thuần dễ kiểm thử nhất là store cấu hình (đọc/ghi section,
migrate), tracker cảm biến (vector trọng lực cho trước), lọc file dialog,
phân tích menu và i18n (tra khóa thiếu/thừa giữa hai locale). Test cần
quyền hệ thống (wifi, VPN, chứng chỉ) không nằm trong bộ test tự động thông
thường. Chạy `cargo test -p services`.
