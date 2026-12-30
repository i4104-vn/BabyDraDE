# crates/BabyDraDE — Shell desktop

`BabyDraDE` là tiến trình shell của môi trường BabyDraDE: nó vẽ ba bề mặt
bằng GTK4 layer-shell là màn hình desktop, topbar và màn hình khóa. Nó không
phải compositor. Quản lý cửa sổ, focus, bàn phím/chuột và bộ gõ đều thuộc
`BabyDraWM`; shell chỉ hiển thị trạng thái lấy được từ hệ thống và từ bus
IPC, đồng thời gửi lệnh ngược lại cho compositor.

Crate tổ chức theo Hexagonal Architecture:

- `domain/`: mô hình dữ liệu và quy tắc thuần của shell, có thể kiểm thử
  mà không cần GTK hay hệ thống thật.
- `application/`: use case và port (trait). Giao diện không gọi trực tiếp
  `libs/services`; nó gọi các port này.
- `adapters/inbound/`: toàn bộ giao diện GTK và logic hiển thị tương tác.
- `adapters/outbound/`: cài đặt port bằng hệ thống thật (đọc file qua
  `services`, gọi tiến trình ngoài như `playerctl`/`bluetoothctl`, kết nối
  bus IPC, xác thực PAM).
- `bootstrap/`: composition root, nơi duy nhất tạo và nối các implementation
  cụ thể trước khi vào vòng lặp GTK.

Tài liệu này viết lại theo mã nguồn hiện tại của crate. Các mục 11 nêu rõ
những phần giao diện đã có nhưng backend chưa hoạt động thật, để người đọc
không lầm tưởng mọi nút bấm đều đã nối với hệ thống.

## 1. Thông tin nhanh

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `crates/BabyDraDE/` |
| Đầu ra | Binary `BabyDraDE` và thư viện nội bộ `babydrade`. `src/lib.rs` khai báo bốn module ở mức `pub(crate)`, API duy nhất lộ ra ngoài là `pub use bootstrap::run` |
| Số file nguồn | 274 file `.rs` trong `src/` |
| Phụ thuộc nội bộ | `libs/common`, `libs/services`, `libs/ui-kit`, `libs/animation` với feature `gtk` |
| Phụ thuộc ngoài | `gtk4` (feature `v4_8`), `gtk4-layer-shell 0.8`, `glib`/`gio 0.22`, `cairo-rs 0.22`, `gdk-pixbuf 0.22`, `tokio` (chỉ `sync` và `macros`), `chrono 0.4`, `dirs 5.0`, `tracing`/`tracing-subscriber` |
| Khởi động mặc định | `BabyDraWM` chạy autostart mặc định `["BabyDraDE"]` sau khi compositor sẵn sàng |
| App id GTK | `BABYDRA_APPLICATION_ID` trong `libs/common`, đồng thời là tên peer khi kết nối bus IPC |

`tokio` không dùng làm runtime chính. Nó chỉ được dùng cho kênh `mpsc` ở
helper tải trước dữ liệu, poller của Dynamic Island và dịch vụ D-Bus của
island. Vòng lặp chính vẫn là vòng lặp GTK/GLib của ứng dụng.

## 2. Ba bề mặt của shell và ranh giới trách nhiệm

| Bề mặt | File chính | Chạy khi nào | Ý nghĩa |
|---|---|---|---|
| Desktop | `adapters/inbound/desktop/` | Từ lúc shell khởi động, ở lớp `Background` | Hình nền toàn màn hình và lưới biểu tượng trên desktop |
| Topbar | `adapters/inbound/topbar/` | Từ lúc shell khởi động, ở lớp `Top` | Cụm trái (logo, ứng dụng đang hoạt động), Dynamic Island ở giữa, trạng thái và tray ở bên phải |
| Màn hình khóa | `adapters/inbound/lock/` | Chỉ khi nhận yêu cầu khóa qua bus hoặc lệnh nội bộ | Một cửa sổ khóa cho mỗi màn hình; chỉ màn hình đầu mới là màn hình nhập, các màn hình còn lại chỉ hiện đồng hồ |

Ranh giới cần giữ đúng khi sửa code:

- Shell không quyết định vị trí cửa sổ. Nó chỉ đọc cửa sổ đang hoạt động qua
  `WindowReadPort`, và yêu cầu đóng/thu nhỏ/phóng to/toàn màn hình qua
  `WindowCommandPort`.
- Shell không gõ tiếng Việt. Nó đổi ngôn ngữ/phương pháp/bảng mã qua các
  yêu cầu bus `ImeSetLanguage`, `ImeSetMethod`, `ImeSetCharset`; compositor
  trả lại sự kiện `ImeStateChanged` dạng retained.
- Shell không phải nơi duy nhất đọc hệ thống. Nhiều widget vẫn gọi các port
  đã được bootstrap truyền xuống; chỉ tầng outbound của crate này gọi các
  hàm đọc hệ thống thật trong `libs/services` hoặc tiến trình ngoài.

## 3. Khởi động và cáp nối (bootstrap)

Điểm vào:

1. `src/main.rs`: khởi tạo `tracing-subscriber` theo `RUST_LOG` (mặc định
   `info`), gọi `babydrade::run()`, rồi `common::threading::shutdown_all()`.
2. `src/lib.rs`: re-export `run` từ bootstrap.
3. `bootstrap/app.rs::run()`:
   - Đặt `GDK_BACKEND=wayland` nếu biến này chưa có giá trị.
   - Tạo `gtk4::Application` với id của dự án và cờ `NON_UNIQUE`, cho phép
     chạy nhiều lần nếu cần.
   - Khi `startup`, gọi `ui_kit::init_theme()` và
     `SystemTopbarAdapter::initialize_runtime()`.
   - Một `SystemTopbarAdapter` duy nhất được dùng đồng thời cho các vai trò
     `WindowReadPort`, `MetricsReadPort`, `TopbarReadPort` và
     `TopbarCommandPort`. `SystemDesktopAdapter`,
     `SystemRecordingAdapter` và `SystemPowerAdapter` được tạo riêng dùng
     cho từng port.
   - Hai query handler được dựng sẵn: `LeftPillQueryHandler` cho pill trái
     và `TopbarQueryHandler` cho island/status/tray.
4. Khi `activate`, hàm `attach()` gắn desktop trước, topbar sau, rồi nạp
   trước hình nền màn hình khóa, và đăng ký một timeout 50 ms trên luồng
   giao diện để rút sự kiện bus.
5. Vòng 50 ms xử lý ba loại sự kiện đã đăng ký topic:
   - `ConfigReloaded`: đánh dấu desktop cần tải lại (`desktop::bridge`) và
     nạp lại hình nền khóa.
   - `LockScreen`: đưa yêu cầu vào `LockSession` qua `bootstrap::lock`.
   - `ImeStateChanged`: phát tới các listener giao diện qua
     `topbar::bridge`.
   Sau mỗi vòng rút, nếu có yêu cầu khóa đang chờ, nó lấy yêu cầu đó và gọi
   `lock::show()`.

`bootstrap/lock.rs` giữ phiên khóa dùng chung trong một
`OnceLock<Arc<Mutex<LockSession>>>`. Ba hàm của nó là cầu nối mỏng giữa vòng
lặp GTK và use case khóa màn hình: `request()` vào hàng đợi,
`take_request()` tiêu thụ hàng đợi, `show(app, desktop)` dựng presenter và
gọi handler hiển thị. Lỗi `AlreadyActive` khi đang khóa bị nuốt lặng ở tầng
này; các lỗi khác được ghi `warn`.

## 4. Cây thư mục đầy đủ

Cây dưới đây liệt kê từng file nguồn của crate tại thời điểm viết, kèm chú thích ngắn về vai trò của từng thư mục và từng file.

```text
crates/BabyDraDE/
├── Cargo.toml                                         Định nghĩa crate shell và các phụ thuộc
└── src/
    ├── adapters/                                      Các adapter của shell: giao diện GTK ở inbound và cài đặt bằng hệ thống thật ở outbound
    │   ├── inbound/                                   Toàn bộ giao diện GTK của shell: desktop, màn hình khóa và topbar
    │   │   ├── desktop/                               Màn hình desktop của shell
    │   │   │   ├── grid/                              Lưới biểu tượng trên desktop
    │   │   │   │   ├── mod.rs                         Khai báo các module con: render, view
    │   │   │   │   ├── render.rs                      Dựng ô biểu tượng trên desktop, menu ngữ cảnh của desktop và hộp chọn hình nền
    │   │   │   │   └── view.rs                        Đặt các biểu tượng vào lưới theo vị trí đã lưu và dựng lại lưới khi chiều cao cửa sổ thay đổi
    │   │   │   ├── wallpaper/                         Widget hình nền của desktop
    │   │   │   │   ├── imp.rs                         Phần cài đặt nội bộ của widget hình nền tùy biến
    │   │   │   │   ├── mod.rs                         Khai báo các module con: imp, render, view
    │   │   │   │   ├── render.rs                      Phần bọc kiểu của GLib cho widget hình nền và giải mã ảnh thành texture
    │   │   │   │   └── view.rs                        Áp hình nền lên widget, bỏ qua phản hồi tải cũ và mờ dần hình nền ở lần áp đầu tiên
    │   │   │   ├── bridge.rs                          Cờ báo cần tải lại hình nền trên luồng giao diện khi cấu hình thay đổi
    │   │   │   ├── mod.rs                             Khai báo các module con: bridge, grid, view, wallpaper
    │   │   │   └── view.rs                            Dựng cửa sổ desktop ở lớp `Background` gồm hình nền ở dưới và lưới biểu tượng ở trên
    │   │   ├── lock/                                  Màn hình khóa của shell, gồm `runtime` của phiên khóa và phần giao diện
    │   │   │   ├── runtime/                           Vận hành phiên khóa: presenter, trạng thái, chuyển trang và media trên màn hình khóa
    │   │   │   │   ├── media/                         Media trên màn hình khóa
    │   │   │   │   │   ├── art.rs                     Vùng ảnh bìa trên màn hình khóa: ảnh quay khi đang phát và tải ảnh bìa của trình phát
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: art, sync
    │   │   │   │   │   └── sync.rs                    Đồng bộ tiến độ phát của trình phát với thẻ media trên màn hình khóa
    │   │   │   │   ├── session/                       Phiên khóa: presenter, trạng thái và chuyển đổi giữa các trang
    │   │   │   │   │   ├── handlers.rs                Xử lý phím gõ và bấm chuột trong phiên khóa
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: handlers, presenter, state, transitions
    │   │   │   │   │   ├── presenter.rs               `GtkLockPresenter`: hiện một cửa sổ khóa cho mỗi màn hình và gọi callback khi mở khóa thành công
    │   │   │   │   │   ├── state.rs                   Trạng thái hiển thị của phiên khóa: khi nào vào màn hình đen và lấy focus cho ô nhập mật khẩu
    │   │   │   │   │   └── transitions.rs             Chuyển đổi giữa các trang của màn hình khóa: mật khẩu, media và màn hình đen
    │   │   │   │   ├── black_screen.rs                Màn hình đen chỉ hiện đồng hồ, ngày và pin trên các màn hình không phải màn hình chính
    │   │   │   │   └── mod.rs                         Khai báo các module con: black_screen, media, session
    │   │   │   ├── view/                              Phần giao diện của màn hình khóa: cửa sổ, thẻ nhập, hình nền mờ và xác thực
    │   │   │   │   ├── cava/                          Mức phổ âm thanh cava trên màn hình khóa
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: render, source
    │   │   │   │   │   ├── render.rs                  Tính chiều cao từng cột để vẽ mức phổ âm thanh cava
    │   │   │   │   │   └── source.rs                  Nguồn dữ liệu cột âm thanh cava cho màn hình khóa, đọc theo nhịp polling
    │   │   │   │   ├── wallpaper/                     Hình nền đã làm mờ và avatar cho màn hình khóa
    │   │   │   │   │   ├── avatar.rs                  Avatar trên màn hình khóa: giải mã và thu nhỏ ảnh đại diện theo kích thước yêu cầu
    │   │   │   │   │   ├── blur.rs                    Làm mờ hình nền màn hình khóa theo từng bước trên dữ liệu RGBA
    │   │   │   │   │   ├── loader.rs                  `preload_wallpaper`: tải trước và lưu đệm hình nền đã làm mờ của màn hình khóa
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: avatar, blur, loader
    │   │   │   │   ├── auth.rs                        Xác thực mật khẩu nhập trên màn hình khóa và rung thẻ khi mật khẩu sai
    │   │   │   │   ├── media_card.rs                  Thẻ media trên màn hình khóa với các nút điều khiển trình phát
    │   │   │   │   ├── mod.rs                         Khai báo các module con: auth, cava, media_card, transition, wallpaper, widgets, window
    │   │   │   │   ├── transition.rs                  Widget nền của màn hình khóa và hộp chuyển động chứa nội dung ở giữa
    │   │   │   │   ├── widgets.rs                     Thẻ chính của màn hình khóa: đồng hồ, ngày, avatar, tên người dùng, ô mật khẩu và nhãn trạng thái
    │   │   │   │   └── window.rs                      Tạo cửa sổ màn hình khóa trên từng màn hình và gắn thẻ chính vào màn hình nhập
    │   │   │   └── mod.rs                             Khai báo các module con: runtime, view
    │   │   ├── topbar/                                Thanh trên của shell
    │   │   │   ├── control/                           Phần điều khiển của topbar: đồng hồ, trung tâm điều khiển, trạng thái, tray và system monitor
    │   │   │   │   ├── clock/                         Nút đồng hồ và lịch của topbar
    │   │   │   │   │   ├── calendar.rs                Lịch và danh sách thông báo hiện khi bấm vào nút đồng hồ
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: calendar, render, widget
    │   │   │   │   │   ├── render.rs                  Nút đồng hồ gồm nhãn giờ và biểu tượng chuông kèm chấm thông báo
    │   │   │   │   │   └── widget.rs                  widget đồng hồ: cập nhật nhãn giờ mỗi giây theo mẫu `%d/%m %I:%M %p`
    │   │   │   │   ├── control_center/                Trung tâm điều khiển mở từ cụm trạng thái của topbar
    │   │   │   │   │   ├── modules/                   Các ô điều khiển trong trung tâm điều khiển
    │   │   │   │   │   │   ├── device/                Các ô thiết bị trong trung tâm điều khiển
    │   │   │   │   │   │   │   ├── backlight.rs       Ô độ sáng trong trung tâm điều khiển
    │   │   │   │   │   │   │   ├── clean.rs           Ô dọn dẹp trong trung tâm điều khiển, kèm popover dọn dẹp
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: backlight, clean, storage, volume, volume_popover
    │   │   │   │   │   │   │   ├── storage.rs         Danh sách ổ đĩa trong trung tâm điều khiển
    │   │   │   │   │   │   │   ├── volume.rs          Hàng âm lượng trong trung tâm điều khiển
    │   │   │   │   │   │   │   └── volume_popover.rs  Nút mở menu âm lượng của ô âm lượng trong trung tâm điều khiển
    │   │   │   │   │   │   ├── network/               Các ô mạng trong trung tâm điều khiển
    │   │   │   │   │   │   │   ├── bluetooth.rs       Ô Bluetooth trong trung tâm điều khiển
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: bluetooth, vpn, wifi
    │   │   │   │   │   │   │   ├── vpn.rs             Ô VPN trong trung tâm điều khiển, kèm popover VPN
    │   │   │   │   │   │   │   └── wifi.rs            Ô Wi-Fi trong trung tâm điều khiển, kèm popover Wi-Fi
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: device, network, view
    │   │   │   │   │   │   └── view.rs                `create_popover_tile`: tạo ô chung cho các module của trung tâm điều khiển
    │   │   │   │   │   ├── sections/                  Các mục của trung tâm điều khiển
    │   │   │   │   │   │   ├── header.rs              Hàng tiêu đề của trung tâm điều khiển
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: header, toggle_grid
    │   │   │   │   │   │   └── toggle_grid.rs         Các ô chế độ ban đêm và không làm phiền trong lưới bật/tắt của trung tâm điều khiển
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: modal, modules, panel, sections
    │   │   │   │   │   ├── modal.rs                   Quản lý các panel đang mở của trung tâm điều khiển: đăng ký, đóng tất cả và hủy panel đang đóng
    │   │   │   │   │   └── panel.rs                   Cửa sổ panel của trung tâm điều khiển và đóng panel khi bấm ra ngoài
    │   │   │   │   ├── layout/                        Điều phối bố cục ba cụm của topbar
    │   │   │   │   │   ├── coordinator.rs             Điều phối trạng thái thu gọn và mở rộng của bố cục topbar theo thế hệ bố cục
    │   │   │   │   │   ├── island.rs                  Đo vị trí island và tray để bố cục thu gọn trước khi hai cụm chồng lên nhau
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: coordinator, island
    │   │   │   │   ├── status/                        Cụm trạng thái bên phải của topbar
    │   │   │   │   │   ├── indicators/                Các chỉ báo trạng thái của cụm phải
    │   │   │   │   │   │   ├── battery.rs             Chỉ báo pin trên cụm trạng thái
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: battery, network
    │   │   │   │   │   │   └── network.rs             Chỉ báo mạng trên cụm trạng thái
    │   │   │   │   │   ├── popover/                   Các popover của cụm trạng thái
    │   │   │   │   │   │   ├── battery.rs             Nội dung popover pin: thông tin pin được cập nhật sang widget đã dựng
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: battery, network, popovers, volume
    │   │   │   │   │   │   ├── network.rs             Nội dung popover mạng: thông tin mạng đang hoạt động và tốc độ đường truyền
    │   │   │   │   │   │   ├── popovers.rs            Điều phối các popover của cụm trạng thái: mở, đóng tất cả và thiết lập khi tạo
    │   │   │   │   │   │   └── volume.rs              Nội dung popover âm lượng: tên thiết bị xuất và mức âm lượng hiện tại
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: indicators, popover, render, section
    │   │   │   │   │   ├── render.rs                  Dựng hàng trạng thái gồm các chỉ báo của cụm phải topbar
    │   │   │   │   │   └── section.rs                 `StatusSection`: tập hợp các icon trạng thái thành cụm bên phải của topbar
    │   │   │   │   ├── system_monitor/                System monitor trên topbar
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: monitor, render
    │   │   │   │   │   ├── monitor.rs                 Icon system monitor và luồng đọc chỉ số hệ thống định kỳ cho topbar
    │   │   │   │   │   └── render.rs                  Vẽ biểu đồ chỉ số hệ thống của system monitor
    │   │   │   │   ├── tray/                          Tray trên topbar
    │   │   │   │   │   ├── controller/                Điều khiển mở rộng, thu gọn và đồng bộ của tray
    │   │   │   │   │   │   ├── animation.rs           Hoạt ảnh mở rộng và thu gọn tray theo số icon đang hiện
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: animation, state, sync
    │   │   │   │   │   │   ├── state.rs               Trạng thái và bề rộng thu gọn/đầy đủ của tray
    │   │   │   │   │   │   └── sync.rs                Đồng bộ danh sách nút tray theo danh sách mục tray đọc từ hệ thống
    │   │   │   │   │   ├── widgets/                   Các widget trên tray
    │   │   │   │   │   │   ├── ime.rs                 Widget bộ gõ trên tray: hiển thị ngôn ngữ và phương pháp gõ, kèm menu đổi bộ gõ
    │   │   │   │   │   │   ├── menu.rs                Menu ngữ cảnh của mục tray khi bấm chuột phải vào nút tray
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: ime, menu, render, temperature
    │   │   │   │   │   │   ├── render.rs              Dựng vùng tray và các nút mục tray theo bề rộng thu gọn hoặc đầy đủ
    │   │   │   │   │   │   └── temperature.rs         Widget nhiệt độ trên tray
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: controller, widgets
    │   │   │   │   ├── mod.rs                         Khai báo các module con: clock, control_center, layout, panel, status, system_monitor, tray
    │   │   │   │   └── panel.rs                       Dựng cửa sổ panel chứa cụm trạng thái và gắn tray vào topbar
    │   │   │   ├── island/                            Dynamic Island ở giữa topbar
    │   │   │   │   ├── engine/                        Bộ máy điều phối hiển thị của island
    │   │   │   │   │   ├── arbitration.rs             Phân xử độ ưu tiên khi nhiều feature cùng muốn hiện trên island
    │   │   │   │   │   ├── context.rs                 `IslandCtx`: ngữ cảnh mà feature dùng để hiện hoặc ẩn lượt hiển thị của mình trên island
    │   │   │   │   │   ├── core.rs                    `IslandEngine`: đăng ký feature và điều phối các lượt hiển thị trên capsule
    │   │   │   │   │   ├── handle.rs                  `IslandViewHandle`: tay cầm để một feature hiện, hiện trong thời gian giới hạn hoặc ẩn lượt hiển thị
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: arbitration, context, core, handle, shell
    │   │   │   │   │   └── shell.rs                   `Shell`: vỏ capsule của island, đồng bộ hai phần vỏ quanh capsule
    │   │   │   │   ├── features/                      Các feature hiện nội dung trên Dynamic Island
    │   │   │   │   │   ├── clipboard/                 Feature clipboard của island
    │   │   │   │   │   │   ├── controller/            Điều khiển clipboard của island bằng bàn phím và chuột
    │   │   │   │   │   │   │   ├── keyboard.rs        Điều khiển bằng bàn phím cho popover clipboard khi đang mở
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: keyboard, pointer
    │   │   │   │   │   │   │   └── pointer.rs         `wire`: nối hành vi chuột cho popover clipboard
    │   │   │   │   │   │   ├── ui/                    Giao diện lịch sử clipboard của island
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: popover, render, row
    │   │   │   │   │   │   │   ├── popover.rs         `ClipboardPopover`: popover lịch sử clipboard của island
    │   │   │   │   │   │   │   ├── render.rs          Vẽ danh sách lịch sử clipboard vào popover
    │   │   │   │   │   │   │   └── row.rs             `ClipboardItemRow`: một hàng mục trong lịch sử clipboard
    │   │   │   │   │   │   ├── feature.rs             `ClipboardFeature`: hiện lịch sử clipboard trên island
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: controller, feature, ui
    │   │   │   │   │   ├── media/                     Feature media của island
    │   │   │   │   │   │   ├── service/               Dịch vụ đọc dữ liệu media cho island
    │   │   │   │   │   │   │   ├── cava.rs            `CavaSource`: đọc mức phổ âm thanh thật từ tiến trình cava
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: cava, polling
    │   │   │   │   │   │   │   └── polling.rs         Đọc metadata trình phát định kỳ bằng `playerctl`
    │   │   │   │   │   │   ├── ui/                    Giao diện media của island
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: popover, render, view, visualizer
    │   │   │   │   │   │   │   ├── popover.rs         `MediaPopover`: popover của trình phát trên island
    │   │   │   │   │   │   │   ├── render.rs          Cập nhật giao diện trình phát và thanh tiến độ trong popover media
    │   │   │   │   │   │   │   ├── view.rs            Dựng các widget media của island, gồm vùng ảnh bìa của trình phát
    │   │   │   │   │   │   │   └── visualizer.rs      Vùng hiển thị mức phổ âm thanh của media trên island
    │   │   │   │   │   │   ├── feature.rs             `MediaFeature`: hiện trình phát đang chạy trên island
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: feature, service, ui
    │   │   │   │   │   ├── power/                     Feature hành động nguồn của island
    │   │   │   │   │   │   ├── controller/            Điều khiển popover nguồn bằng bàn phím
    │   │   │   │   │   │   │   ├── keyboard.rs        Điều khiển bằng bàn phím cho popover hành động nguồn
    │   │   │   │   │   │   │   └── mod.rs             Khai báo các module con: keyboard
    │   │   │   │   │   │   ├── ui/                    Giao diện hành động nguồn của island
    │   │   │   │   │   │   │   ├── button.rs          `PowerButtonWidget`: nút nguồn trên island
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: button, popover, render
    │   │   │   │   │   │   │   ├── popover.rs         `PowerPopover`: popover hành động nguồn của island
    │   │   │   │   │   │   │   └── render.rs          Đánh dấu lựa chọn đang chọn bằng phím và thực thi hành động nguồn đã chọn
    │   │   │   │   │   │   ├── feature.rs             `PowerFeature`: hiện các hành động nguồn trên island
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: controller, feature, ui
    │   │   │   │   │   ├── recording/                 Feature ghi hình của island
    │   │   │   │   │   │   ├── controller/            Điều khiển ghi hình của island
    │   │   │   │   │   │   │   ├── actions/           Các hành động ghi hình
    │   │   │   │   │   │   │   │   ├── area.rs        Các hành động chọn vùng ghi và mở thư mục bản ghi của recording
    │   │   │   │   │   │   │   │   ├── audio.rs       Các hành động tắt/bật tiếng xuất và micro khi ghi hình
    │   │   │   │   │   │   │   │   ├── lifecycle.rs   Các hành động bắt đầu, dừng và tạm dừng ghi hình
    │   │   │   │   │   │   │   │   └── mod.rs         Khai báo các module con: area, audio, lifecycle
    │   │   │   │   │   │   │   ├── input/             Đầu vào bàn phím và nối nút cho ghi hình
    │   │   │   │   │   │   │   │   ├── keyboard.rs    Điều khiển popover ghi hình bằng bàn phím
    │   │   │   │   │   │   │   │   ├── mod.rs         Khai báo các module con: keyboard, wiring
    │   │   │   │   │   │   │   │   └── wiring.rs      Nối các nút trong popover ghi hình với hành động tương ứng
    │   │   │   │   │   │   │   └── mod.rs             Khai báo các module con: actions, input
    │   │   │   │   │   │   ├── ui/                    Giao diện ghi hình của island
    │   │   │   │   │   │   │   ├── controls/          Các nút và capsule điều khiển ghi hình
    │   │   │   │   │   │   │   │   ├── button.rs      `RecordingButtonWidget`: nút điều khiển ghi hình trên island
    │   │   │   │   │   │   │   │   ├── capsule.rs     `RecordingCapsuleWidget`: capsule ghi hình với bộ đếm thời gian đã ghi
    │   │   │   │   │   │   │   │   └── mod.rs         Khai báo các module con: button, capsule
    │   │   │   │   │   │   │   ├── popover/           Các phần của popover ghi hình
    │   │   │   │   │   │   │   │   ├── header.rs      Tiêu đề của popover ghi hình
    │   │   │   │   │   │   │   │   ├── live.rs        `LiveCardWidgets`: thẻ hiển thị trực tiếp quá trình ghi trong popover
    │   │   │   │   │   │   │   │   ├── render.rs      Cập nhật dữ liệu thẻ trực tiếp và đặt lại popover ghi hình về trạng thái cấu hình
    │   │   │   │   │   │   │   │   ├── row.rs         `setting_row`: một hàng cài đặt trong popover ghi hình
    │   │   │   │   │   │   │   │   └── settings.rs    `SettingsCardWidgets`: thẻ cài đặt ghi hình gồm chọn vùng và các nút hành động
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: controls, popover
    │   │   │   │   │   │   │   └── popover.rs         `RecordingPopover`: popover ghi hình của island
    │   │   │   │   │   │   ├── feature.rs             `RecordingFeature`: hiện trạng thái ghi hình trên island
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: controller, feature, models, service, ui
    │   │   │   │   │   │   ├── models.rs              `PopoverActionsContext`: ngữ cảnh hành động dùng chung cho popover ghi hình
    │   │   │   │   │   │   └── service.rs             Đọc trạng thái ghi hình định kỳ cho island bằng một luồng nền
    │   │   │   │   │   ├── system/                    Các feature hệ thống của island
    │   │   │   │   │   │   ├── connectivity/          Các feature kết nối: Bluetooth, bộ gõ và mạng
    │   │   │   │   │   │   │   ├── bluetooth.rs       `BluetoothFeature`: hiện trạng thái Bluetooth đã kết nối trên island
    │   │   │   │   │   │   │   ├── ime.rs             `ImeFeature`: hiện thay đổi ngôn ngữ và phương pháp của bộ gõ trên island
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: bluetooth, ime, network
    │   │   │   │   │   │   │   └── network.rs         `NetworkFeature`: hiện thay đổi mạng trên island
    │   │   │   │   │   │   ├── hardware/              Các feature phần cứng: pin, độ sáng và âm lượng
    │   │   │   │   │   │   │   ├── battery.rs         `BatteryFeature`: hiện thay đổi pin và sạc trên island
    │   │   │   │   │   │   │   ├── brightness.rs      `BrightnessFeature`: hiện thay đổi độ sáng trên island
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: battery, brightness, volume
    │   │   │   │   │   │   │   └── volume.rs          `VolumeFeature`: hiện thay đổi âm lượng trên island
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: connectivity, hardware
    │   │   │   │   │   ├── welcome/                   Feature lời chào của island
    │   │   │   │   │   │   ├── feature.rs             `WelcomeFeature`: lời chào khi khởi động trên island
    │   │   │   │   │   │   ├── greeting.rs            Dựng lời chào cho `WelcomeFeature`
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: feature, greeting
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: clipboard, media, power, recording, system, welcome
    │   │   │   │   ├── services/                      Các dịch vụ nền của island: IPC và luồng đọc
    │   │   │   │   │   ├── ipc.rs                     Dịch vụ IPC của island: đăng ký trigger nhận từ bus và khởi tạo khi shell chạy
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: ipc, poller
    │   │   │   │   │   └── poller.rs                  Luồng đọc nền cho island, giữ lại kết quả đọc mới nhất
    │   │   │   │   ├── ui/                            Giao diện capsule và popover của island
    │   │   │   │   │   ├── motion/                    Chuyển động mở rộng và thu gọn của island
    │   │   │   │   │   │   ├── collapse.rs            Hoạt ảnh thu gọn capsule của island theo thời gian đã trôi
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: collapse, notch, transition
    │   │   │   │   │   │   ├── notch.rs               `NotchWidget`: widget dạng tai thỏ nằm trong capsule của island
    │   │   │   │   │   │   └── transition.rs          Áp chuyển động mở rộng và thu gọn lên capsule của island
    │   │   │   │   │   ├── popover/                   Popover dùng chung của island
    │   │   │   │   │   │   ├── animation.rs           Hoạt ảnh mở và đóng popover của island
    │   │   │   │   │   │   ├── lifecycle.rs           Thiết lập vòng đời popover của island: chế độ bàn phím của layer và kiểm tra popover khác đang mở
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: animation, lifecycle, registry, widget
    │   │   │   │   │   │   ├── registry.rs            Đăng ký các popover đang mở của island để đóng đồng loạt khi cần
    │   │   │   │   │   │   └── widget.rs              `IslandPopover`: widget popover dùng chung của island, dạng trượt hoặc dạng modal
    │   │   │   │   │   ├── capsule.rs                 `IslandCapsule`: capsule của island chứa nội dung của feature đang hiện
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: capsule, motion, popover
    │   │   │   │   ├── mod.rs                         Khai báo các module con: engine, features, registry, services, ui
    │   │   │   │   └── registry.rs                    `register_all`: đăng ký mọi feature vào island engine khi khởi động
    │   │   │   ├── system/                            Cụm trái của topbar: nút logo, pill ứng dụng đang hoạt động và menu cửa sổ
    │   │   │   │   ├── pill/                          Pill trái của topbar
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: popover, tracker, view
    │   │   │   │   │   ├── popover.rs                 `wire_windows_popover`: nối popover danh sách cửa sổ cho pill trái
    │   │   │   │   │   ├── tracker.rs                 Theo dõi cửa sổ đang hoạt động và chuyển cửa sổ khi cuộn chuột trên pill
    │   │   │   │   │   └── view.rs                    `LeftPill`: pill trái gồm nút logo và nút ứng dụng đang hoạt động kèm menu của ứng dụng
    │   │   │   │   ├── window_list/                   Danh sách cửa sổ trong popover của pill trái
    │   │   │   │   │   ├── list.rs                    Danh sách cửa sổ trong popover của pill trái, gom theo ứng dụng
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: list, submenu
    │   │   │   │   │   └── submenu.rs                 Submenu cửa sổ của từng ứng dụng trong danh sách cửa sổ của pill trái
    │   │   │   │   ├── grouping.rs                    Chuẩn hóa danh tính ứng dụng và gom các cửa sổ của cùng một ứng dụng
    │   │   │   │   ├── logo_button.rs                 `LogoButton`: nút logo mở menu thông tin máy và bốn hành động nguồn ở chân menu
    │   │   │   │   ├── menu.rs                        Menu chuột phải của nút tiêu đề ứng dụng: thu nhỏ, phóng to, toàn màn hình và đóng cửa sổ
    │   │   │   │   ├── mod.rs                         Khai báo các module con: grouping, logo_button, menu, pill, presentation, window_list
    │   │   │   │   └── presentation.rs                Nhãn mức dùng CPU/RAM của ứng dụng đang hoạt động trong pill trái, theo tiến trình của ứng dụng
    │   │   │   ├── bridge.rs                          Phát sự kiện trạng thái bộ gõ tới các listener giao diện của topbar
    │   │   │   ├── mod.rs                             Khai báo các module con: bridge, control, island, overlay, shell_gate, skeleton, system, view
    │   │   │   ├── overlay.rs                         `dismiss_all`: đóng mọi panel của trung tâm điều khiển, popover của island và menu ngữ cảnh đang mở
    │   │   │   ├── shell_gate.rs                      `TopbarHealth` và cổng hiện tray: chỉ dựng phần thật sau khi cửa sổ topbar đã hiện và đã có kết quả nạp hệ thống
    │   │   │   ├── skeleton.rs                        Khung chờ skeleton của ba ngăn topbar trong lúc tải dữ liệu lần đầu
    │   │   │   └── view.rs                            Dựng cửa sổ topbar, chạy bốn lần nạp dữ liệu khởi động và gắn ba ngăn của topbar
    │   │   ├── mod.rs                                 Khai báo các module con: desktop, lock, preload, topbar
    │   │   └── preload.rs                             `spawn_preload`: chạy một lần nạp dữ liệu trên luồng nền rồi đưa kết quả về luồng giao diện
    │   ├── outbound/                                  Cài đặt các port bằng hệ thống thật, cùng adapter giả trong bộ nhớ cho kiểm thử
    │   │   ├── in_memory/                             Adapter giả trong bộ nhớ cho kiểm thử
    │   │   │   ├── mod.rs                             Khai báo các module con: power, topbar, topbar_system
    │   │   │   ├── power.rs                           `InMemoryPowerActionPort`: port hành động nguồn ghi vào bộ nhớ, dùng cho kiểm thử
    │   │   │   ├── topbar.rs                          `InMemoryTopbarAdapter`: cài các port đọc topbar bằng dữ liệu trong bộ nhớ, dùng cho kiểm thử
    │   │   │   └── topbar_system.rs                   Phần còn lại của `InMemoryTopbarAdapter` cho các port hệ thống của topbar
    │   │   ├── island/                                Các adapter của island gọi hệ thống thật
    │   │   │   ├── clipboard.rs                       Đọc lịch sử clipboard và sao chép một mục lịch sử vào clipboard hệ thống cho island
    │   │   │   ├── mod.rs                             Khai báo các module con: clipboard, recording
    │   │   │   └── recording.rs                       `SystemRecordingAdapter`: cài `RecordingPort` bằng trạng thái ghi hình thật cho island
    │   │   ├── system/                                Adapter hệ thống thật cho shell
    │   │   │   ├── device/                            Đọc thiết bị thật: pin và Bluetooth
    │   │   │   │   ├── battery.rs                     Đọc phần trăm pin và trạng thái cắm sạc từ hệ thống
    │   │   │   │   ├── bluetooth.rs                   Đọc thiết bị Bluetooth đã kết nối và bật/tắt Bluetooth trên hệ thống
    │   │   │   │   └── mod.rs                         Khai báo các module con: battery, bluetooth
    │   │   │   ├── network/                           Đọc mạng thật cho shell
    │   │   │   │   ├── adapter.rs                     Đọc trạng thái mạng đang hoạt động và ảnh chụp mạng cho island từ hệ thống
    │   │   │   │   └── mod.rs                         Khai báo các module con: adapter
    │   │   │   ├── topbar/                            Các phần cài đặt port của `SystemTopbarAdapter`
    │   │   │   │   ├── core.rs                        `SystemTopbarAdapter` và khởi tạo runtime: đăng ký phím tắt island và gửi yêu cầu tới compositor
    │   │   │   │   ├── device.rs                      Các port âm lượng và pin của `SystemTopbarAdapter` trên hệ thống thật
    │   │   │   │   ├── media.rs                       Các port media và clipboard của `SystemTopbarAdapter` trên hệ thống thật
    │   │   │   │   ├── mod.rs                         Khai báo các module con: core, device, media, network, tray
    │   │   │   │   ├── network.rs                     Các port mạng, VPN và Bluetooth của `SystemTopbarAdapter` trên hệ thống thật
    │   │   │   │   └── tray.rs                        Các port cửa sổ đang hoạt động, tray và menu ứng dụng của `SystemTopbarAdapter` trên hệ thống thật
    │   │   │   ├── mod.rs                             Khai báo các module con: device, network, power, topbar
    │   │   │   └── power.rs                           `SystemPowerAdapter`: thực thi một `PowerAction` trên hệ thống thật
    │   │   ├── desktop.rs                             `SystemDesktopAdapter`: cài `DesktopPort` bằng thư mục desktop và hệ thống file thật
    │   │   ├── mod.rs                                 Khai báo các module con: desktop, in_memory, island, pam, protocol, system, tray
    │   │   ├── pam.rs                                 `PamPasswordVerifier`: kiểm tra một cặp tên người dùng/mật khẩu bằng PAM
    │   │   ├── protocol.rs                            Kết nối bus IPC tới compositor: giữ bus dùng chung, gửi thông báo khóa màn hình đang thoát và rút sự kiện cho shell
    │   │   └── tray.rs                                Đọc danh sách mục tray, kích hoạt mục tray và tải menu của mục tray từ hệ thống
    │   └── mod.rs                                     Khai báo các module con: inbound, outbound
    ├── application/                                   Use case và port của shell; giao diện chỉ gọi qua các port này
    │   ├── commands/                                  Các command của tầng application
    │   │   ├── lock/                                  Các command khóa màn hình
    │   │   │   ├── authenticate.rs                    `AuthenticateHandler`: gọi `PasswordVerifier` một lần và đổi kết quả thành `Granted` hoặc `Denied`
    │   │   │   ├── mod.rs                             Khai báo các module con: authenticate, request_lock, session, show_lock, take_lock_request
    │   │   │   ├── request_lock.rs                    `RequestLockCommand`: đưa yêu cầu khóa màn hình vào hàng đợi của phiên khóa
    │   │   │   ├── session.rs                         Hàm lấy phiên khóa từ `Arc<Mutex<LockSession>>`, kể cả khi mutex đã bị nhiễm độc (poisoned)
    │   │   │   ├── show_lock.rs                       `ShowLockScreenHandler`: gọi `begin_show` của phiên, tạo callback mở khóa rồi chuyển cho presenter
    │   │   │   └── take_lock_request.rs               `TakeLockRequestCommand`: lấy yêu cầu khóa đang chờ ra khỏi hàng đợi đúng một lần
    │   │   ├── topbar/                                Các command ghi của topbar
    │   │   │   ├── audio.rs                           `AudioCommandHandler`: kẹp mức âm lượng vào khoảng 0 đến 150 trước khi gọi port ghi âm lượng
    │   │   │   ├── display.rs                         `DisplayCommandHandler`: kẹp độ sáng vào khoảng 1 đến 100 trước khi gọi port ghi độ sáng
    │   │   │   └── mod.rs                             Khai báo các module con: audio, display
    │   │   ├── mod.rs                                 Khai báo các module con: lock, power, topbar
    │   │   └── power.rs                               `ExecutePowerActionHandler`: chuyển thẳng `PowerAction` xuống `PowerActionPort`
    │   ├── ports/                                     Các port mà use case cần, không tham chiếu GTK hay hệ thống thật
    │   │   ├── security/                              Các port bảo mật của shell
    │   │   │   ├── access.rs                          Các port bảo mật dùng chung: `PasswordVerifier`, `LockScreenPresenter` và `PowerActionPort`
    │   │   │   ├── mod.rs                             Khai báo các module con: access, recording
    │   │   │   └── recording.rs                       `RecordingPort`: truy vấn trạng thái ghi, chọn vùng ghi và bắt đầu/dừng/tạm dừng ghi hình
    │   │   ├── system/                                Các port hệ thống của shell
    │   │   │   ├── desktop.rs                         `DesktopPort`: mục desktop, vị trí biểu tượng, đường dẫn và nội dung hình nền, avatar cùng các thao tác file trên desktop
    │   │   │   ├── mod.rs                             Khai báo các module con: desktop, topbar, topbar_commands
    │   │   │   ├── topbar.rs                          `TopbarReadPort`: trait tổng gom mọi port đọc của topbar bằng blanket impl
    │   │   │   └── topbar_commands.rs                 `TopbarCommandPort`: trait tổng gom mọi port ghi của topbar bằng blanket impl
    │   │   ├── topbar/                                Các port nhỏ của topbar, tách theo khả năng đọc và ghi
    │   │   │   ├── audio_display.rs                   Các port đọc/ghi âm lượng, độ sáng và chế độ ban đêm của topbar
    │   │   │   ├── connectivity.rs                    Các port đọc/ghi mạng, Bluetooth và bộ gõ của topbar
    │   │   │   ├── media_clipboard.rs                 Các port đọc/ghi media và clipboard của topbar
    │   │   │   ├── metrics_battery.rs                 Các port đọc chỉ số hệ thống và pin của topbar; nhóm này không có port ghi
    │   │   │   ├── mod.rs                             Khai báo các module con: audio_display, connectivity, media_clipboard, metrics_battery, shell_tray
    │   │   │   └── shell_tray.rs                      Các port đọc/ghi cửa sổ đang hoạt động, tray, menu ứng dụng và mở ứng dụng Settings
    │   │   └── mod.rs                                 Khai báo các module con: security, system, topbar
    │   ├── queries/                                   Các query nạp dữ liệu cho giao diện
    │   │   ├── left_pill.rs                           `LeftPillQueryHandler`: nạp cửa sổ đang hoạt động và thông tin máy cho pill trái
    │   │   ├── mod.rs                                 Khai báo các module con: left_pill, topbar
    │   │   └── topbar.rs                              `TopbarQueryHandler`: ba lần nạp dữ liệu tách riêng cho island, cụm hệ thống và tray
    │   └── mod.rs                                     Khai báo các module con: commands, ports, queries
    ├── bootstrap/                                     Composition root: tạo và nối các implementation cụ thể trước khi vào vòng lặp GTK
    │   ├── app.rs                                     `run`: đặt `GDK_BACKEND=wayland` nếu chưa có, tạo GTK Application, dựng các adapter rồi gắn desktop và topbar
    │   ├── lock.rs                                    Cầu nối giữa vòng lặp GTK và use case khóa màn hình: giữ phiên khóa dùng chung, xếp hàng yêu cầu, lấy yêu cầu và hiện màn hình khóa
    │   └── mod.rs                                     Khai báo các module con: app, lock
    ├── domain/                                        Mô hình dữ liệu và quy tắc thuần của shell, không tham chiếu GTK, Smithay hay D-Bus
    │   ├── desktop/                                   Mô hình dữ liệu của desktop
    │   │   ├── entry.rs                               `DesktopEntry`: một mục trên desktop; `try_new` từ chối tên trống sau khi cắt khoảng trắng hoặc đường dẫn rỗng
    │   │   ├── grid.rs                                `max_rows` và `default_position`: tính số hàng tối đa của lưới icon và vị trí mặc định của một mục theo chỉ số
    │   │   ├── mod.rs                                 Khai báo các module con: entry, grid, wallpaper
    │   │   └── wallpaper.rs                           `should_apply`: quyết định có áp hình nền mới hay không để tránh tải và vẽ lại một hình nền không đổi
    │   ├── island/                                    Mô hình dữ liệu và quy tắc của Dynamic Island
    │   │   ├── device/                                Trạng thái thiết bị cho island: pin, Bluetooth, bộ gõ, mạng và âm lượng
    │   │   │   ├── battery.rs                         `BatteryReading` và `BatteryWatch`: giữ số đọc pin và chỉ phát thông báo ở lần chuyển trạng thái pin
    │   │   │   ├── bluetooth.rs                       `ConnectedDevice`: thiết bị Bluetooth đã kết nối gồm địa chỉ MAC, tên hiển thị và dung lượng pin tùy chọn
    │   │   │   ├── ime.rs                             `ImeSnapshot`: ngôn ngữ và phương pháp gõ hiện tại của bộ gõ
    │   │   │   ├── mod.rs                             Khai báo các module con: battery, bluetooth, ime, network, volume
    │   │   │   ├── network.rs                         `NetworkStatus` và `NetworkSnapshot`: hai mô hình mạng cho chỉ báo trạng thái và cho island
    │   │   │   └── volume.rs                          `VolumeState`: mức âm lượng và cờ tắt tiếng ở dạng dữ liệu thuần
    │   │   ├── feature/                               Dữ liệu của các feature trên island
    │   │   │   ├── clipboard.rs                       `ClipboardEntry`: một mục lịch sử clipboard gồm mime, dữ liệu, bản xem trước và mốc thời gian
    │   │   │   ├── media.rs                           `PlayerMetadata`: thông tin trình phát đang chạy và hàm đọc metadata trả về từ `playerctl`
    │   │   │   ├── mod.rs                             Khai báo các module con: clipboard, media, recording
    │   │   │   └── recording.rs                       `RecordingConfig` và `RecordingState`: cấu hình ghi hình mặc định và trạng thái ghi hình thuần dữ liệu
    │   │   ├── arbitration.rs                         `ViewCandidate` và `ordered_indices`: thứ tự thắng khi nhiều feature cùng muốn hiện trên island
    │   │   ├── mod.rs                                 Khai báo các module con: arbitration, device, feature, view_state
    │   │   └── view_state.rs                          `ViewState`: trạng thái một lượt hiển thị trên island, gồm yêu cầu chờ, hạn chót và thời gian còn lại
    │   ├── topbar/                                    Mô hình dữ liệu của topbar
    │   │   ├── host.rs                                `HostDetails`: hostname, hệ điều hành, kernel, uptime đã định dạng và tên desktop cho menu logo
    │   │   ├── menu.rs                                `MenuItem` và `MenuAction`: mô hình cây cho menu D-Bus và hành động kích hoạt một mục menu
    │   │   ├── metrics.rs                             `SystemMetrics`, `ProcessUsage`, `Temperature` và `StorageUsage`: chỉ số hệ thống ở dạng dữ liệu thuần
    │   │   ├── mod.rs                                 Khai báo các module con: host, menu, metrics, tray
    │   │   └── tray.rs                                `TrayItem`: một mục tray gồm service, đường dẫn đối tượng, tên icon, tiêu đề, trạng thái và đường dẫn menu
    │   ├── lock.rs                                    `LockSession`: máy trạng thái ba mức `Idle`, `Requested`, `Active` của màn hình khóa
    │   ├── mod.rs                                     Khai báo các module con: desktop, island, lock, motion, topbar
    │   └── motion.rs                                  Các preset chuyển động riêng của shell cho popover, island, tray, skeleton, hình nền và màn hình khóa
    ├── lib.rs                                         Khai báo bốn module của crate ở mức `pub(crate)` và xuất `bootstrap::run`
    └── main.rs                                        Điểm vào: khởi tạo tracing, gọi `babydrade::run()` rồi tắt các worker đã đăng ký
```

## 5. Tầng `domain/`

Tầng này giữ dữ liệu và quy tắc thuần của shell, không tham chiếu GTK,
Smithay hay D-Bus. Ba file ở gốc là `lock.rs` (máy trạng thái khóa),
`motion.rs` (preset chuyển động riêng của shell) và `mod.rs`.

### 5.1 Desktop: `domain/desktop/`

- `entry.rs`: `DesktopEntry` cho một mục trên desktop. `try_new` từ chối tên
  trống (sau khi cắt khoảng trắng) hoặc đường dẫn rỗng; nếu tên icon trống,
  thư mục được gán icon mặc định `folder`, file thường gán
  `text-x-generic`. `new()` là biến thể không trả `Option`: thử
  `try_new` trước, nếu không được thì vẫn tạo mục với dữ liệu thô.
- `grid.rs`: hai hàm thuần tính lưới icon. `max_rows(window_height)` trừ
  khoảng đệm trên/dưới rồi chia cho chiều cao một ô, kẹp tối thiểu bằng
  `DESKTOP_GRID_MIN_ROWS` và chiều cao tối thiểu của cửa sổ. Vị trí mặc
  định lấp đầy theo cột trước: chỉ số `index` đổi thành cột
  `index / rows` và hàng `index % rows`.
- `wallpaper.rs`: `should_apply(ready, current, next)` trả true khi chưa sẵn
  sàng lần đầu (`!ready`) hoặc đường dẫn hình nền thay đổi. Đây là quy tắc
  tránh tải và vẽ lại một hình nền không đổi.

### 5.2 Island: `domain/island/`

- `view_state.rs`: `ViewState` cho một lượt hiển thị của Dynamic Island,
  lưu bằng `Cell` trên luồng giao diện. Có bộ đếm toàn cục
  `REQUEST_SEQ` dạng `AtomicU64` và hàm `current_seq()` để so thứ tự yêu cầu
  giữa các feature. Ba trạng thái đáng chú ý: yêu cầu đã vào hàng đợi
  nhưng chưa hiển thị (`show_for` khi chưa được hiển thị thì chỉ lưu
  `remaining`, thời lượng chỉ bắt đầu đếm khi `begin_display`), đang hiển
  thị có hạn (`deadline`), và đang hiển thị vô hạn khi gọi `show()` (xóa mọi
  thời gian chờ). `end_display` giữ lại phần thời gian còn lại nếu một lượt
  khác chiếm chỗ. `expire_if_due` chỉ ẩn khi đang hiển thị và đã quá hạn.
- `arbitration.rs`: `ViewCandidate` gồm `popover_open`, `priority`,
  `request_seq` và `index`. Thứ tự thắng: popover đang mở trước, độ ưu tiên
  cao hơn trước, trong cùng độ ưu tiên thì yêu cầu cũ hơn (số thứ tự nhỏ hơn)
  trước, cuối cùng là chỉ số đăng ký nhỏ hơn.
- `device/battery.rs`: `BatteryReading` giữ phần trăm (kẹp tối đa 100),
  trạng thái sạc, chuỗi trạng thái, công suất và năng lượng hiện tại/toàn
  phần. `is_low()` đúng khi phần trăm không vượt ngưỡng
  `LOW_BATTERY_PERCENTAGE` trong hằng số dùng chung. `BatteryWatch.observe`
  chỉ phát thông báo ở lần chuyển trạng thái: lần đọc đầu tiên chỉ khởi tạo,
  cắm sạc từ trạng thái không được cấp điện phát `ChargingStarted`, pin yếu
  khi không cấp điện phát `LowBattery` một lần cho tới khi rời vùng pin yếu
  hoặc được cấp điện.
- `device/bluetooth.rs`: `ConnectedDevice` gồm địa chỉ MAC, tên hiển thị và
  dung lượng pin tùy chọn của thiết bị.
- `device/ime.rs`: `ImeSnapshot` giữ ngôn ngữ và phương pháp gõ hiện tại.
  `title(previous)` sinh tiêu đề ngắn khác với ảnh chụp trước, dùng để quyết
  định island có mở lại khi trạng thái thật sự đổi hay không.
- `device/network.rs`: hai mô hình mạng khác nhau cho hai nhu cầu. 
  `NetworkStatus` đủ cho chỉ báo trạng thái: đã kết nối, loại mạng, tên và
  địa chỉ IP. `NetworkSnapshot` nhẹ hơn cho island: đã kết nối, loại mạng,
  tên và độ mạnh tín hiệu dạng phần trăm. `signal_strength_percent` đổi
  dBm của wifi thành phần trăm theo khoảng hằng số dùng chung và kẹp
  0–100. `signal_level()` lượng tử hóa phần trăm thành ba tầng
  `WifiSignalLevel` (Low/Normal/High) của enum dùng chung để vẽ icon và
  chỉ cập nhật giao diện khi tầng đổi, nên phần trăm dao động trong cùng
  một tầng không gây vẽ lại. `has_connection_changed_from` chỉ đúng khi
  trạng thái kết nối, loại mạng hoặc tên mạng đổi so với ảnh chụp trước,
  dùng để island chỉ hiện khi vừa kết nối, ngắt kết nối hoặc chuyển mạng.
  `format_speed` định dạng byte/giây thành B/s, KB/s hoặc MB/s.
- `device/volume.rs`: `VolumeState` gồm mức âm lượng và cờ tắt tiếng.
  Tầng application kẹp mức âm lượng khi đặt, không phải tầng domain này.
- `feature/clipboard.rs`: `ClipboardEntry` gồm mime, dữ liệu, bản xem trước
  và mốc thời gian của một mục lịch sử clipboard.
- `feature/media.rs`: `PlayerMetadata` cho trình phát đang chạy (bài hát,
  nghệ sĩ, tên player, đường dẫn ảnh bìa, vị trí và độ dài theo giây).
  `parse_metadata` đọc một dòng do `playerctl` trả về theo định dạng ghép
  bằng chuỗi `|//|`; thiếu năm trường đầu thì coi như không hoạt động,
  vị trí và độ dài phân giải là micro giây nên được chia cho 1 000 000.
  `merge_transient_metadata` có cùng player thì giữ tiêu đề, nghệ sĩ và ảnh
  bìa của lần đọc trước khi lần đọc mới nhất bị thiếu trường.
  `format_time` định dạng thời lượng, giá trị không hợp lệ thành `0:00`.
- `feature/recording.rs`: `RecordingConfig` (chế độ toàn màn hình mặc định,
  60 fps, định dạng mp4, không âm thanh) và `RecordingState` (đang ghi,
  tạm dừng, đã ghi được bao nhiêu giây, tắt tiếng xuất và micro). Hai enum
  `RecordingArea`, `RecordingMode` được tái xuất từ `libs/common`, không
  định nghĩa lại tại đây.

### 5.3 Topbar: `domain/topbar/`

- `host.rs`: `HostDetails` gồm hostname, hệ điều hành, kernel, uptime đã
  định dạng và tên desktop, dùng ở menu của nút logo.
- `metrics.rs`: `SystemMetrics` gồm phần trăm CPU, RAM đã dùng/tổng, phần
  trăm GPU; `Temperature` gồm nhãn và nhiệt độ theo độ C; `StorageUsage`
  gồm điểm gắn, dung lượng đã dùng/tổng và phần trăm đã dùng.
- `tray.rs`: `TrayItem` gồm service, đường dẫn đối tượng, tên icon, tiêu
  đề, trạng thái, cờ mục có menu riêng và đường dẫn menu đó.
- `menu.rs`: `MenuItem` dạng cây cho menu D-Bus (id, nhãn, bật/tắt, hiển
  thị, là dấu phân cách, có menu con, các mục con) và `MenuAction` gồm tên
  bus và đường dẫn đối tượng để kích hoạt.

### 5.4 Khóa màn hình: `domain/lock.rs`

`LockSession` là máy trạng thái ba mức của màn hình khóa:

```text
Idle --request()--> Requested --take_request()--> Idle
Idle|Requested --begin_show()--> Active --finish()--> Idle
Active --request()/begin_show()--> lỗi AlreadyActive
```

Yêu cầu trùng khi đang `Requested` được giữ nguyên, không lỗi. Tiêu thụ
yêu cầu bằng `take_request` đưa trạng thái về `Idle` trước khi hiển thị;
`begin_show` được phép từ cả `Idle` lẫn `Requested` vì vòng lặp ở bootstrap
có thể lấy yêu cầu rồi mới hiển thị.

### 5.5 Chuyển động của shell: `domain/motion.rs`

File này là nơi duy nhất khai báo cảm giác chuyển động riêng của shell.
Nó ghép các preset có sẵn của `libs/animation` với các hằng số thời lượng
trong `libs/common`, để call site chỉ gọi hàm đặt theo hành động:

| Hàm | Hiệu ứng |
|---|---|
| `popover_enter` / `popover_exit` | Trượt xuống và mờ dần theo khoảng cách hằng số dùng chung |
| `island_expand` / `island_resize` | Đổi kích thước capsule bằng `resize_size`; nội dung mờ vào trong nửa sau khi mở |
| `island_collapse_width(start_width, start_height, elapsed)` / `island_collapse_content_opacity(elapsed)` | Thu hẹp capsule về hình tròn tính tay theo thời gian đã trôi: bề ngang nội suy đơn điệu từ chiều rộng ban đầu về chiều cao bằng easing, độ mờ nội dung về 0 trong nửa đầu. Hai hàm này không trả `AnimationSpec` mà trả số thuần để phía adapter tự áp, vì chuyển động đóng được chạy bằng đồng hồ riêng thay vì spec dựng sẵn |
| `tray_width_expand` / `tray_width_collapse` | Mở/thu chiều rộng từng ô tray, dùng `resize_width_pop` khi mở |
| `skeleton_pop` / `skeleton_icon_pop(index)` | Hiệu ứng pop cho khung chờ, mục sau trễ hơn theo chỉ số với bước trễ hằng số |
| `wallpaper_fade` | Mờ dần hình nền khi nạp lần đầu |
| `lock_enter` / `lock_exit(pose)` | Vào/ra màn hình khóa dùng preset của `libs/animation`; bản ra bắt đầu từ tư thế đã lấy mẫu |
| `lock_shake` | Rung ngang thẻ khóa khi mật khẩu sai |

Adapter chuyển động của island (`island/ui/motion/transition.rs`) dùng hai
hàm tính tay này trong nhịp đóng: mỗi nhịp nó lấy bề ngang và độ mờ theo
thời gian đã trôi rồi áp trực tiếp lên capsule và phần tử nội dung, thay vì
chạy một `AnimationSpec` dựng sẵn như khi mở.

## 6. Tầng `application/`

### 6.1 Port

Port được chia ba nhóm. Mọi trait đọc và ghi đều là trait riêng theo khả
năng, rồi được gom bằng blanket impl thành hai trait tổng của topbar trong
`ports/system/topbar.rs` và `ports/system/topbar_commands.rs`.

Nhóm `ports/security/`:

| File | Trait | Công việc |
|---|---|---|
| `lock_screen.rs` | `LockScreenPresenter` | Nhận callback khi mở khóa, trả về hiện được bề mặt khóa hay không |
| `power.rs` | `PowerActionPort` | Thực thi một `PowerAction`, trả `ApplicationError` |
| `recording.rs` | `RecordingPort` | Truy vấn trạng thái ghi, chọn vùng, bắt đầu/dừng/tạm dừng và tắt tiếng xuất/micro |
| `verifier.rs` | `PasswordVerifier` | Kiểm tra một cặp tên người dùng/mật khẩu |

Nhóm `ports/system/`:

| File | Trait | Công việc |
|---|---|---|
| `desktop.rs` | `DesktopPort` | Mục desktop, vị trí và dọn dẹp vị trí cũ, tạo thư mục/tài liệu, mở terminal và mục tiêu, đưa vào thùng rác, đường dẫn và nội dung hình nền, đặt hình nền, đường dẫn avatar |
| `topbar.rs` | `TopbarReadPort` | Trait tổng của mọi port đọc topbar, tự được suy ra cho bất kỳ kiểu nào cài đủ các port con |
| `topbar_commands.rs` | `TopbarCommandPort` | Trait tổng của mọi port ghi topbar, suy ra tương tự |

Nhóm `ports/topbar/` gồm các cặp đọc/ghi tách nhỏ:

| File | Port đọc | Port ghi |
|---|---|---|
| `audio_display.rs` | `AudioReadPort` (âm lượng, tắt tiếng, tên thiết bị xuất), `BrightnessReadPort`, `NightLightReadPort` | `AudioCommandPort`, `BrightnessCommandPort`, `NightLightCommandPort` |
| `connectivity.rs` | `NetworkReadPort` (VPN, mạng đang hoạt động, ảnh chụp mạng, tốc độ), `BluetoothReadPort` | `BluetoothCommandPort`, `ImeCommandPort` (đổi ngôn ngữ, phương pháp và bảng mã bộ gõ) |
| `media_clipboard.rs` | `MediaReadPort` (metadata dạng chuỗi, ảnh bìa), `ClipboardReadPort` (revision, bật/tắt, lịch sử, số mục tối đa) | `MediaCommandPort` (lệnh điều khiển trình phát), `ClipboardCommandPort` (chép một mục vào clipboard hệ thống) |
| `metrics_battery.rs` | `MetricsReadPort` (CPU/RAM/GPU, nhiệt độ, thông tin máy, đĩa gốc), `BatteryReadPort` | Không có port ghi |
| `shell_tray.rs` | `WindowReadPort` (cửa sổ đang hoạt động, tên hiển thị của ứng dụng), `TrayReadPort`, `AppMenuReadPort` | `WindowCommandPort`, `TrayCommandPort`, `AppMenuCommandPort`, `SettingsCommandPort` (mở ứng dụng Settings) |

Việc tách port nhỏ có một hệ quả thực tế: một adapter giả cho test chỉ phải
cài đúng nhóm port mà use case đang kiểm thử cần, thay vì cả một interface
khổng lồ. `SystemTopbarAdapter` ở outbound cài mọi port, còn
`InMemoryTopbarAdapter` cũng cài đủ mọi port nhưng ghi vào bộ nhớ trong.

### 6.2 Query

- `queries/left_pill.rs`: `LeftPillQueryHandler.execute()` đọc cửa sổ đang
  hoạt động, suy tên hiển thị của ứng dụng từ `WindowReadPort`, kèm
  `HostDetails` từ `MetricsReadPort`. Kết quả là `LeftPillPreload`, được
  pill trái dùng để vẽ ngay lần đầu mà không phải chờ một nhịp polling.
- `queries/topbar.rs`: `TopbarQueryHandler` có ba lần nạp tách riêng vì ba
  cụm giao diện xuất hiện ở ba thời điểm khác nhau:
  - `execute_island()`: âm lượng hiện tại, ảnh chụp mạng, thiết bị bluetooth
    đã kết nối, pin/cắm sạc/độ sáng và trạng thái clipboard.
  - `execute_system()`: âm lượng, mạng đang hoạt động và VPN, chỉ số hệ
    thống cho system monitor, pin.
  - `execute_tray()`: nhiệt độ CPU, danh sách nhiệt độ và mục tray.
  Mỗi lần nạp chạy các thao tác đọc chậm trên các luồng đặt tên
  `babydra-topbar-preload-task` qua `common::threading`, gom kết quả theo một
  hạn chót chung `TOPBAR_PRELOAD_TASK_TIMEOUT`. Đọc nào quá hạn thì dùng
  giá trị dự phòng của trường đó thay vì làm chậm cả topbar.

### 6.3 Command

- `commands/power.rs`: chuyển thẳng `PowerAction` xuống `PowerActionPort`.
- `commands/topbar/audio.rs`: kẹp âm lượng vào khoảng 0 đến 150 trước khi
  gọi port ghi. Mức trên 100 là cho phép quá tải âm lượng do backend quyết
  định.
- `commands/topbar/display.rs`: kẹp độ sáng vào khoảng 1 đến 100.
- `commands/lock/authenticate.rs`: gọi `PasswordVerifier` một lần và đổi
  kết quả boolean thành `Granted` hoặc `Denied`. Handler nhận verifier theo
  kiểu tham số generic, không giữ `dyn`.
- `commands/lock/request_lock.rs` và `take_lock_request.rs`: hàng đợi yêu
  cầu khóa trên `Arc<Mutex<LockSession>>`. Helper khóa phiên nằm ở
  `session.rs` và chịu cả trường hợp mutex đã bị nhiễm độc (poisoned) bằng
  cách lấy giá trị giữ bên trong.
- `commands/lock/show_lock.rs`: gọi `begin_show` của phiên, tạo callback
  mở khóa gọi `finish`, chuyển callback cho presenter. Nếu presenter báo
  không hiện được bề mặt, phiên được đưa về `Idle` và trả lỗi
  `LockScreenUnavailable`.

## 7. Tầng `adapters/inbound/`

Đây là toàn bộ giao diện GTK. Nguyên tắc chung của tầng này: không đọc hệ
thống trực tiếp, chỉ gọi các port và query handler đã tiêm. Ngoại lệ nhỏ là
một số widget tự đặt lịch polling bằng port đọc của mình sau lần vẽ đầu.

### 7.1 Helper nạp trước: `preload.rs`

`spawn_preload(thread_name, load, apply)` chạy `load` trên một luồng nền đặt
tên qua `common::threading`, bắt mọi panic trong `load` bằng `catch_unwind`
và gửi kết quả về luồng giao diện bằng kênh `tokio::sync::mpsc` có sức chứa
một phần tử. Phía giao diện nhận trong một future cục bộ của GLib.

Hệ quả quan trọng: một lần đọc đĩa hoặc D-Bus chậm không đóng băng việc vẽ,
đổi lại kết quả có thể về sau khi widget đã được tạo với dữ liệu dự phòng.
Mọi lần nạp của desktop và topbar đều đi qua helper này.

### 7.2 Desktop: `desktop/`

`view.rs::attach(app, desktop)` dựng một cửa sổ layer-shell ở lớp
`Background`, neo bốn cạnh, không vùng độc quyền và không nhận bàn phím.
Trong cửa sổ là một `GtkOverlay` gồm hình nền ở dưới và lưới biểu tượng ở
trên. Hai lần nạp đầu chạy song song qua `spawn_preload`:
`babydra-wallpaper-startup` cho hình nền và
`babydra-desktop-entries-startup` cho danh mục biểu tượng.

Hình nền (`wallpaper/`):

- `imp.rs` là phần cài đặt của widget tùy biến `WallpaperWidget`, `render.rs`
  là phần bọc kiểu của GLib và hàm giải mã byte thành texture, `view.rs` là
  logic áp hình nền. Ảnh được vẽ phủ kín theo kiểu cover: phóng tới khi vừa
  chiều rộng hoặc chiều cao và cắt phần thừa ở giữa. Chưa có texture thì nền
  là một màu tối cố định.
- `view.rs` giữ đường dẫn hiện tại và một bộ đếm tuần tự. Áp dụng bị bỏ nếu
  tuần tự mới nhỏ hơn tuần tự đã áp, để phản hồi của một lần tải cũ không đè
  lên lần tải mới hơn. Lần áp đầu tiên chạy `wallpaper_fade`; các lần đổi sau
  thay texture ngay. Quy tắc đổi hay không đổi nằm ở `domain` qua
  `should_apply`.
- Một timeout 100 ms trong `view.rs` kiểm tra cờ từ `bridge.rs` (thread-local
  `RELOAD_PENDING`). Khi cấu hình thay đổi, bootstrap đánh dấu cờ này, vòng
  kiểm tra tải lại hình nền bằng `spawn_preload` và áp dụng theo tuần tự.
- `WallpaperFreeze` là đầu cầm để có thể đóng băng việc vẽ hình nền: khi
  đóng băng, `snapshot` không vẽ gì. Bản thân `attach` hiện không giữ đầu cầm
  này cho bề mặt khác dùng tới.

Lưới biểu tượng (`grid/`):

- `view.rs` tạo một `GtkFixed`, tức vùng đặt con theo tọa độ tuyệt đối. Mỗi
  mục lấy vị trí đã lưu từ `DesktopPort.positions()` theo tên mục; mục chưa
  có vị trí thì xếp theo `domain::grid::default_position`. Mỗi lần dựng lại,
  danh sách tên hiện tại được gửi cho `cleanup_stale` để xóa vị trí của các
  mục không còn tồn tại.
- Khi chiều cao cửa sổ thay đổi và số hàng tối đa của lưới cũng đổi, lưới tự
  dựng lại tại chỗ. Sắp xếp lại theo tên là thao tác xóa toàn bộ vị trí đã
  lưu rồi dựng lại theo thứ tự mới.
- Bấm trái vào nền bỏ chọn mọi biểu tượng. Bấm phải vào nền mở menu desktop:
  tạo thư mục mới, tạo tài liệu mới, sắp xếp theo tên, đổi hình nền (mở hộp
  chọn file của GTK, chấp nhận thì gọi `set_wallpaper`), và mở terminal tại
  thư mục desktop.
- `render.rs::create_icon_widget` dựng một ô gồm icon và nhãn tên. Một lần
  bấm chọn hoặc bỏ chọn ô. Bấm đúp: thư mục thì mở terminal tại thư mục đó
  (adapter thử `alacritty` trước, rồi `foot`, thất bại mới mở bằng ứng dụng
  mặc định), file thì mở bằng ứng dụng mặc định. Bấm phải mở menu của mục:
  `Open` và `Move to Trash` hoạt động thật; `Copy`, `Cut` và `Properties`
  hiện là mục không có hành động.

### 7.3 Màn hình khóa: `lock/`

`presenter.rs` cài `LockScreenPresenter`. Khi được gọi, nó lấy danh sách
màn hình từ GDK và tạo một cửa sổ khóa cho mỗi màn hình qua
`window::create_lock_window`. Màn hình đầu tiên là màn hình chính: nhận bàn
phím ở chế độ `Exclusive` và là nơi duy nhất có thẻ nhập mật khẩu. Màn hình
còn lại ở chế độ `None`, chỉ hiện đồng hồ và ngày. Nếu danh sách màn hình
rỗng, nó tạo một cửa sổ chính dự phòng; không có đối tượng hiển thị nào thì
trả về `false`. Việc đóng cửa sổ bằng hệ thống bị chặn ở `window.rs`, nên
cách thoát duy nhất là mở khóa thành công.

`window.rs` dựng một cửa sổ ở lớp `Overlay` neo toàn màn hình. Nội dung gồm
widget nền (hình nền đã làm mờ, thêm một lớp phủ tối) và một hộp chuyển động
ở giữa. Trên màn hình chính, `widgets.rs::build_primary_card` dựng thẻ gồm
đồng hồ, ngày, avatar, tên người dùng, ô mật khẩu và nhãn trạng thái. Tên
người dùng ở đây lấy từ biến môi trường `USER`, dự phòng là chuỗi `user`;
đây là tên truyền xuống verifier, không phải ô nhập liệu. Đồng hồ cập nhật
mỗi `LOCK_CLOCK_INTERVAL_SECONDS`, nhãn ngày dùng mẫu `%A, %B %d`. Focus
được đặt vào ô mật khẩu sau một độ trễ ngắn và khi người dùng bấm vào bất kỳ
đâu trong cửa sổ.

Xác thực chạy như sau:

1. Nhấn Enter trong ô mật khẩu sẽ lấy mật khẩu ra, xóa ô, vô hiệu hóa ô và
   cờ đang xác thực chặn lần gửi thứ hai.
2. Lệnh xác thực chạy bằng `spawn_preload` với tên luồng
   `babydra-lock-auth`, gọi `AuthenticateHandler` (verifier PAM ở outbound).
3. Bị từ chối: ô được bật lại và lấy focus, thẻ rung bằng preset
   `lock_shake` dưới sự quản lý của một `AnimationGeneration` mới cho mỗi lần
   sai, nhãn trạng thái đổi sang thông báo sai và tự đặt lại về bình thường
   sau `LOCK_STATUS_RESET`.
4. Được chấp nhận: presenter gọi callback một lần duy nhất. Nếu gửi được yêu
   cầu `LockTransition{exiting: true}` tới compositor qua bus, cửa sổ bị hủy
   sau thời gian mờ ra rồi mới gọi callback kết thúc phiên. Nếu không gửi
   được, presenter tự chạy chuyển động ngược của hiệu ứng vào rồi mới hủy.

`transition.rs` đóng gói cặp widget nền và hộp nội dung thành
`LockTransition` dùng `LockScreenMotion` của `libs/animation`. Nếu bus đã
kết nối được compositor, hiệu ứng vào được coi là do compositor điều khiển
nên shell hiện bề mặt ngay; ngược lại shell tự chạy hiệu ứng vào.

`wallpaper.rs` giải mã hình nền bằng `PixbufLoader`, thu nhỏ cạnh dài tối đa
960 px, làm mờ hộp hai lượt với bán kính 10, rồi mới thành texture. Kết quả
được cache theo đường dẫn trong một biến thread-local, có cờ tránh tải trùng
lúc. `preload_wallpaper` được gọi lúc shell khởi động và mỗi lần cấu hình
đổi, nhờ đó khi khóa màn hình thì hình nền thường đã sẵn sàng. Avatar dùng
một cache riêng theo đường dẫn và kích thước yêu cầu, thiếu avatar thì hiện
icon mặc định.

### 7.4 Topbar: `topbar/view.rs`

`attach` tạo cửa sổ topbar ở lớp `Top`, neo ba cạnh trên/trái/phải với
khoảng lề và vùng độc quyền theo hằng số dùng chung, không nhận bàn phím.
Bố cục là một `CenterBox` ba ngăn. Mỗi ngăn bắt đầu bằng một khung chờ
(skeleton) trong `skeleton.rs` đặt trong một `GtkStack` chuyển cảnh bằng
crossfade 80 ms. Nút đồng hồ là widget thật ngay từ khung chờ bên phải,
không phải là phần chờ tải.

Việc dựng phần thật bị điều tiết bởi hai cổng:

- `TopbarHealth` chỉ thành lành tính một lần đầu tiên cửa sổ được map. Trước
  khi cửa sổ hiện, mọi phần thật đều hoãn lại. Đây là cách tránh popover và
  layout đo kích thước trên cửa sổ chưa có bề mặt thật.
- `StatusGate` nhận kết quả nạp hệ thống và nạp tray. Cụm trạng thái bên
  phải chỉ được tạo khi cổng lành tính và đã có kết quả nạp hệ thống, sau đó
  các icon của nó được hiện theo kiểu `reveal_icons_left_to_right` (những
  widget mang lớp `status-icon` hoặc `panel-tray-item-btn`, mỗi icon trễ hơn
  icon trước một bước hằng số). Tray chỉ gắn thêm sau khi cụm trạng thái đã
  tồn tại và có kết quả nạp tray.

Bốn lần nạp chạy song song qua `spawn_preload` với các tên luồng
`babydra-topbar-left-startup`, `babydra-topbar-island-startup`,
`babydra-topbar-system-startup` và `babydra-topbar-tray-startup`. Pill trái
và island thay khung chờ của ngăn mình ngay khi về; cụm trạng thái và tray
đi qua cổng ở trên.

Các lớp phủ tương tác được điều phối ở ba chỗ:

- Bấm chuột lên cửa sổ topbar đóng popover island nằm ngoài điểm bấm
  và mọi menu ngữ cảnh đang mở.
- `overlay.rs` là hàm dùng chung `dismiss_all`: đóng mọi panel của trung
  tâm điều khiển và popover của island, rồi đóng menu ngữ cảnh.
- Một cửa sổ lớp-phủ-phía-dưới (dismiss layer) chỉ hiện khi đang có menu
  ngữ cảnh mở, nhờ móc khả năng hiển thị của ui-kit. Bấm vào nó đóng menu và
  popover island. Trước khi bất kỳ panel nào mở, móc before-open gọi
  `dismiss_panels_and_island_popovers` để không có hai lớp phủ cùng mở.

### 7.5 Cụm trái topbar: `topbar/system/`

- `buttons/logo_button.rs`: nút logo. Bấm trái hoặc phải đều mở cùng một
  menu gồm khối thông tin máy (hostname, hệ điều hành, kernel, thời gian
  hoạt động, tên desktop lấy từ `HostDetails`) và bốn nút chân: tắt máy,
  khởi động lại, ngủ và đăng xuất, đi qua `ExecutePowerActionHandler`.
- `buttons/pill.rs`: `LeftPill` gồm nút logo và một pill chứa `AppMenu`.
  Khả năng hiển thị của pill được ràng buộc với khả năng hiển thị của
  app-menu, nên không có cửa sổ đang hoạt động thì pill biến mất. Chuột
  phải vào pill mở menu cửa sổ: khi ứng dụng đang hoạt động có từ hai cửa
  sổ trở lên, danh sách cửa sổ của cùng ứng dụng hiện trên cùng kèm icon
  của ứng dụng trước title (in đậm ở cửa sổ đang hoạt động) và nút đóng
  từng cửa sổ ở cuối hàng, bấm
  vào hàng thì chuyển tới cửa sổ đó; bên dưới ngăn cách là New Window,
  Close Window (cửa sổ đang hoạt động) và Close All Windows.
- `app_menu/widget.rs`: hiển thị ứng dụng đang hoạt động và menu của ứng
  dụng đó. Một timeout 150 ms kiểm tra cửa sổ đang hoạt động qua
  `WindowReadPort`. Đổi danh tính ứng dụng (app id cộng trạng thái ổn định
  theo `identity.rs`) thì tăng một bộ đếm thế hệ, xóa menubar cũ và tìm lại
  dịch vụ menu qua `find_app_menu_service`. Đổi tiêu đề mà danh tính không ổn
  định thì cập nhật tên và icon. Nếu chưa tìm được dịch vụ menu, việc tìm
  được thử lại tối đa số lần hằng số, mỗi lần cách nhau ít nhất một giây,
  và kết quả của một lần tìm cũ bị bỏ qua khi thế hệ đã đổi.
- `app_menu/dbus.rs`: thực hiện việc tìm và tải menu, `render.rs` dựng các
  hàng menu từ `MenuItem`, `menu.rs` dựng menu chuột phải của nút tiêu đề:
  tiêu đề ứng dụng chỉ để đọc, rồi thu nhỏ, phóng to, toàn màn hình gửi qua
  `WindowCommandPort`, và đóng cửa sổ theo app id cộng tiêu đề.
- `identity.rs`: chuẩn hóa danh tính ứng dụng để quyết định khi nào đổi cửa
  sổ được tính là đổi ứng dụng thật, có kiểm thử tại chỗ.

### 7.6 Cụm phải: đồng hồ, trạng thái, màn hình hệ thống và tray

Đồng hồ (`control/clock/`):

- `render.rs::build_clock_ui` dựng nút gồm nhãn giờ và biểu tượng chuông
  kèm chấm đỏ mặc định ẩn.
- `widget.rs::create_clock_widget` cập nhật nhãn mỗi giây theo mẫu
  `%d/%m %I:%M %p`. Bấm mở lịch: đóng mọi panel đang mở trước, nếu lịch đang
  mở thì chỉ đóng mà không mở lại.
- `calendar.rs` dựng cửa sổ panel kích thước hằng số gồm nhãn ngày hiện tại
  định dạng qua khóa dịch `weekday.*`, `month.*`, `panel.date_format`,
  một widget lịch tháng của GTK và một danh sách thông báo có nút xóa hết.
  Danh sách này hiện chỉ luôn dựng trạng thái trống; chưa có nguồn thông
  báo nào đổ vào nó.

Chỉ báo trạng thái (`control/status/`):

- `render.rs::build_status_row` dựng hàng icon gồm khiên VPN (chỉ hiện khi
  đang có VPN), icon mạng, icon âm lượng (đổi hình khi tắt tiếng), icon
  system monitor và chỉ báo pin nếu thiết bị có pin.
- `indicators/network.rs`: một poller riêng mỗi 2 giây đổi qua lại giữa
  icon wifi và biểu tượng ethernet vẽ bằng cairo tùy loại mạng và trạng thái
  kết nối. Icon wifi được chọn theo tầng `WifiSignalLevel` và chỉ vẽ lại
  khi loại mạng, trạng thái kết nối hoặc tầng tín hiệu đổi.
- `indicators/battery.rs`: nếu lần nạp đầu không có pin thì không tạo widget;
  nếu có, một poller mỗi 10 giây đọc lại và chỉ vẽ lại khi số đọc đổi. Vẽ
  bằng `ui-kit::drawing::draw_cairo_battery` theo phần trăm và trạng thái sạc.
- `section.rs::create_status_icons` gắn các popover của từng icon và biến
  cả hàng thành nút mở trung tâm điều khiển: bấm vào hàng trước tiên đóng
  các popover trạng thái, đóng mọi panel; nếu trung tâm đang mở thì dừng ở
  đó, nếu chưa thì tạo cửa sổ trung tâm điều khiển mới.
- `popover/popovers.rs` dựng bốn popover dạng tooltip cho VPN, mạng, âm
  lượng và pin, gắn cập nhật khi hover, và một timer 2 giây chỉ làm mới các
  popover đang hiện đồng thời cập nhật khả năng thấy của icon khiên VPN.
  Các hàm dựng nội dung chi tiết nằm ở `popover/network.rs` (tốc độ tải lên
  và xuống, màu theo tốc độ), `popover/volume.rs` (âm lượng, trạng thái tắt
  tiếng, tên thiết bị xuất đã được rút gọn) và `popover/battery.rs` (phần
  trăm, trạng thái, công suất và thời lượng ước lượng khi có số liệu).
  `popdown_all()` đóng tất cả popover trạng thái.

System monitor (`control/system_monitor/`):

- `monitor.rs::create_monitor_icon` vẽ một vùng 20×16 bằng hai thanh ngang
  cho CPU và RAM. Một poller mỗi 1 giây đọc chỉ số mới: icon chỉ vẽ lại khi
  CPU hoặc RAM đổi từ nửa phần trăm trở lên; lịch sử 30 điểm gần nhất của
  CPU, RAM và GPU được giữ trong bộ nhớ.
- Hover vào icon đóng các lớp phủ khác và mở popover biểu đồ (`render.rs`)
  với ba biểu đồ lịch sử và nhãn phần trăm hiện tại; rời hover thì đóng.

Tray (`control/tray/`):

- `controller/mod.rs`: bộ điều khiển tray. Lần đầu đồng bộ từ dữ liệu nạp
  trước, sau đó timeout 500 ms đọc lại danh mục tray và chỉ đồng bộ khi danh
  mục đổi. Đổi cửa sổ đang hoạt động trong lúc đang có menu mở thì đóng menu.
- `controller/sync.rs`: đối chiếu danh mục mới/cũ theo khóa
  `(service, path)`. Mục còn giữ nguyên được tái dùng nút bấm cũ chỉ cập nhật
  khi icon hoặc tiêu đề đổi; mục mới tạo nút và gắn cử chỉ bấm; mục mất bị
  gỡ khỏi hàng. Thứ tự nút được sắp lại theo danh mục mới. Chiều rộng thu gọn
  và mở rộng được tính lại từ số mục, bề ngang đo được của từng icon và bề
  ngang cố định của hai nút phụ.
- `render.rs`: dựng hàng chứa và nút cho từng mục, cập nhật icon và tiêu đề
  khi cần, tính chiều rộng thu gọn và đầy đủ theo số lượng hiển thị tối đa ở
  chế độ thu gọn.
- `menu.rs`: gắn cử chỉ cho nút tray. Bấm trái kích hoạt mục tại tọa độ bấm;
  bấm phải tải mục menu của mục đó qua `TrayReadPort` và hiện thành menu
  ngữ cảnh, chọn mục thì kích hoạt qua `TrayCommandPort`.
- `ime.rs`: nút chữ `EN` hoặc `VI` nằm ở đầu tray. Bấm mở menu chọn ngôn ngữ
  tiếng Anh hoặc tiếng Việt; khi đang ở tiếng Việt, menu có thêm hai mục con
  chọn kiểu gõ và bảng mã theo danh sách hằng số dùng chung, mỗi mục con
  đánh dấu lựa chọn hiện tại. Lựa chọn được áp ngay vào nhãn ở tầng giao
  diện và gửi xuống compositor qua `ImeCommandPort`. Trạng thái còn được cập
  nhật ngược khi nhận `ImeStateChanged` qua `topbar::bridge`, nên đổi bộ gõ
  ở nơi khác cũng đổi nhãn này.
- `temperature.rs`: nút nhiệt độ với tooltip liệt kê các cảm biến quan
  trọng và nhiệt độ CPU định dạng rút gọn, dữ liệu ban đầu từ lần nạp tray.
- `control/layout.rs`: `LayoutCoordinator` điều phối bề ngang tray. Hover
  vào tray làm tray mở rộng hết các icon, rời chuột hẹn thu gọn sau khoảng
  ân hạn hover nếu không có menu đang mở. Việc thu gọn bị hoãn khi có menu.
  Mỗi nhịp kiểm tra, nếu tray mở rộng mà mép trái chiếu ra của nó chạm vào
  Dynamic Island đang mở thì island bị ẩn, và được khôi phục sau một độ trễ
  khi không còn chạm nữa. Mép phải của island được đo trên widget con đang
  hiển thị của stack trung tâm (chính capsule), không phải trên toàn bộ
  bề ngang ngăn giữa của `CenterBox`; mép đo được gần nhất được nhớ lại để
  vẫn so sánh được trong lúc island đang bị ẩn. Mục được hiển thị trong tray được tính theo bề
  ngang đích thu gọn/đầy đủ trừ đi bề ngang cố định của nút IME và nút nhiệt độ.

### 7.7 Trung tâm điều khiển: `control/control_center/`

Cửa sổ trung tâm điều khiển được tạo bởi `modal.rs::create_cc_window` trên
nền của `panel.rs::build_control_center`, rồi lắp nội dung theo một thứ tự cố
định trong `rebuild_cc_contents`: hàng đầu (`sections/header.rs`, nút đổi
theme sáng/tối và nút mở ứng dụng Settings), lưới ô bật tắt nhanh, hàng âm
lượng, hàng độ sáng, rồi danh sách đĩa.

Lưới bật tắt (`sections/toggle_grid.rs`) gồm:

- Ô wifi: ô bật/tắt chính và một nút màu mở popover liệt kê các mạng đã quét
  để chọn kết nối (`modules/network/wifi.rs`).
- Ô bluetooth: bật/tắt bluetooth kèm nhãn phụ là tên thiết bị đầu tiên đã
  kết nối khi có (`modules/network/bluetooth.rs`).
- Ô VPN: ô dạng popover liệt kê kết nối VPN và bật/tắt từng kết nối
  (`modules/network/vpn.rs`).
- Ô dọn dẹp: popover dạng tile tĩnh hiện các mục System Cache, Journal Logs
  và Trash Bin đều ghi 0 B, nút xóa hết chỉ đóng popover. Đây là giao diện
  trưng bày chưa nối hành động dọn dẹp thật (`modules/device/clean.rs`).
- Ô không làm phiền: ô vuông với icon chuông tắt và một closure rỗng, chưa
  đổi trạng thái hệ thống thật (`create_dnd_tile`).
- Ô ánh sáng ban đêm: đọc trạng thái hiện tại và bật/tắt khi bấm
  (`create_night_tile`).

Các ô popover đều đi qua `modules/view.rs::create_popover_tile` và có một
hành vi chung: cửa sổ trung tâm không tự đóng khi một popover con đang mở,
kể cả khi cửa sổ mất focus; nó đóng khi popover đóng mà con trỏ không còn ở
trong cửa sổ, hoặc khi bấm ra ngoài qua `setup_click_outside_dismiss` trong
`panel.rs`.

Hàng âm lượng (`modules/device/volume.rs`) gồm slider có nhãn phần trăm,
gắn thay đổi vào `AudioCommandHandler` ở tầng application qua port ghi, và
một popover chọn thiết bị đầu ra. Hàng độ sáng
(`modules/device/backlight.rs`) tương tự với slider độ sáng hiển thị icon
theo khoảng giá trị. Danh sách đĩa (`modules/device/storage.rs`) đọc từ
`MetricsReadPort` và hiện dung lượng đã dùng trên tổng dung lượng ở định
dạng dễ đọc. `modules/device/topbar.rs::update_topbar_volume_state` đồng bộ
hình icon âm lượng trên hàng trạng thái mỗi khi âm lượng đổi từ trung tâm
điều khiển.

Quản lý các cửa sổ panel dùng chung một sổ đăng ký thread-local trong
`modal.rs` (`OPEN_PANELS`): `register_panel` đóng mọi lớp phủ trước khi ghi
cửa sổ mới vào sổ, `unregister_panel` gỡ khi đóng, `close_all_panels` đóng
toàn bộ. Đây cũng là sổ mà cửa sổ lịch đi qua.

### 7.8 Dynamic Island: `island/`

Island là capsule ở giữa topbar, mở rộng để hiện một thông báo hệ thống tại
một thời điểm. Ba lớp của nó tách bạch như sau:

Engine (`engine/`):

- `feature.rs`: trait `IslandFeature`. Mỗi feature có `id`, `priority`
  (mặc định 50), `size` mặc định theo hằng số capsule, `hover_keep`,
  `capsule_class`, `is_alive`, `is_popover_open`, và các mốc vòng đời
  `build(ctx)`, `tick(ctx)`, `on_show`, `on_hide`, `on_click`. Phần lớn
  hành vi mặc định là rỗng; feature chỉ cài phần nó cần.
- `handle.rs`: `IslandViewHandle` là đầu cầm kế bên một `ViewState`, với
  năm thao tác `show`, `show_for`, `hide`, `override_show_for`,
  `release_override`. Lớp thứ nhất và lớp ghi đè hiện cùng đi vào
  `state.show_for` ở tầng domain; sự khác nhau nằm ở cách engine xử lý lượt
  chọn thủ công.
- `context.rs`: `IslandCtx` là ngữ cảnh một lượt gọi, gồm capsule chứa
  feature, handle của feature, tham chiếu yếu tới engine và id của feature.
  Từ đây feature có thể hiện/ẩn lượt của mình, đóng mọi popover của island,
  gắn bộ điều khiển bàn phím lên cả popover, hộp popover, capsule và cửa sổ
  gốc, và đăng ký một trigger theo id bằng `on_trigger`.
- `core.rs`: `IslandEngine` giữ vỏ capsule (hai dấu ngoặc hai bên, hộp nội
  dung, theo dõi hover) và danh sách `ViewRecord` gồm feature, hộp chứa của
  feature và trạng thái của nó. `register_feature` gọi `build` ngay khi đăng
  ký để tạo widget, gói vào một hộp ẩn ban đầu. Mỗi nhịp `tick` gọi
  `arbitration::refresh_requests`, cho mọi feature `tick` một lượt, rồi xếp
  lại các yêu cầu đang chờ. Thứ tự chọn lượt hiển thị: nếu người dùng đã cuộn để chọn
  thủ công một lượt, lựa chọn thủ công thắng cho tới khi một yêu cầu tự
  động có độ ưu tiên cao hơn và số thứ tự mới hơn đến. Đổi lượt hiển thị gọi
  `ui::transition::apply_transition`, và trong lúc không animating, kích
  thước capsule được thực thi theo kích thước feature đang hiển thị. Dấu
  ngoặc hai bên chỉ hiện khi có từ hai lượt chờ trở lên.
- `arbitration.rs` (phía adapter): `refresh_requests` biến trạng thái sống
  của feature, popover đang mở, và hover có giữ được đặt hay không thành yêu
  cầu vào `ViewState`; các lượt không còn lý do hiển thị thì kiểm tra hết hạn
  theo thời gian hiện tại. `ordered_requests` thu thập các lượt đang được yêu
  cầu thành `ViewCandidate` rồi ủy thác thứ tự cho hàm thuần ở domain.

UI (`ui/`):

- `capsule.rs::IslandCapsule::new` là điểm lắp ráp: tạo engine trong
  `Rc<RefCell<>>` với tham chiếu yếu ngược về chính nó, gọi `ipc::init()`,
  gắn bấm chuột vào capsule (bấm chuyển sự kiện tới `on_click` của feature
  đang hiển thị), gắn cuộn dọc để chuyển lượt bằng `cycle_stack` (xuống một
  lượt hoặc lên một lượt trong ngăn xếp đã xếp hạng, quay vòng), đăng ký mọi
  feature, rồi đặt một timeout 250 ms gọi `tick` liên tục. Thuật ngữ
  "is_open" mà layout tray dùng để tránh đè lên island đọc trực tiếp
  `displayed` tại đây.
- `motion/notch.rs`: `NotchWidget` là khung một dòng gồm icon, tiêu đề và
  giá trị phụ, dùng cho các feature thông báo ngắn. `motion/transition.rs`
  là hàm chuyển trạng thái thực thi hiệu ứng mở/đóng/đổi lượt lên capsule
  bằng preset trong `domain/motion.rs`, với trạng thái animating ngăn nhịp
  tick cắt ngang giữa chừng.
- `popover/`: `IslandPopover` là khối popover của một feature, có hai dạng
  tạo sẵn là trượt và modal; sổ đăng ký trong `registry.rs` cho phép đóng mọi
  popover và đóng popover nằm ngoài điểm bấm. `widget.rs` giữ vòng đời
  hiện/ẩn, `lifecycle.rs` các chuyển trạng thái khi đóng mở, `animation.rs`
  hiệu ứng kèm theo.

Dịch vụ (`services/`):

- `poller.rs`: hai helper chạy nền. `spawn_poller` chạy một hàm đọc theo
  khoảng thời gian trên luồng `common::threading`, gửi giá trị mới nhất về
  luồng giao diện và chỉ giữ lại giá trị mới nhất nếu bên giao diện đang bận
  (các giá trị trung gian bị bỏ qua). Tên poller được chiếm độc nhất trong bộ
  nhớ của tiến trình: gọi trùng tên cùng một poller lần hai thì không tạo
  thêm luồng. `spawn_cached_poller` cùng cơ chế nhưng trả về một ô
  `Rc<RefCell<T>>` luôn chứa giá trị gần nhất cho nơi cần đọc đồng bộ thay vì
  nhận theo callback.
- `ipc.rs` **không phải** bus IPC của compositor. Đây là một dịch vụ D-Bus
  nội bộ trên bus phiên, với tên bus, đường dẫn đối tượng và interface theo
  hằng số dùng chung, sở hữu trên một luồng riêng tự chạy vòng lặp GLib của
  nó (`babydra-island-ipc`). Các phương thức của nó ánh xạ sang ba chủ đề
  kích hoạt: clipboard (hiện hoặc tắt), nguồn (hiện hoặc tắt) và ghi hình
  (hiện). Khi một phương thức tới, nó gửi lệnh qua kênh về luồng giao diện,
  nơi các callback đã đăng ký bằng `ctx.on_trigger` được gọi. Đăng ký dịch vụ
  thất bại thì thử lại tối đa số lần hằng số với độ trễ, quá số lần thì bỏ
  cuộc và chỉ ghi cảnh báo; island vẫn dùng được bằng chuột và phím.

Phím tắt mở island hoạt động ngược chiều với dịch vụ trên: lúc
`SystemTopbarAdapter::initialize_runtime()` chạy, outbound đăng ký từng
phím tắt trong danh sách hằng số với compositor qua `ShortcutClient` của
bus. Mỗi phím tắt là một lệnh bên ngoài chạy `gdbus call` tới chính dịch vụ
D-Bus nói trên, nên phím tắt đi đường: phím cứng của compositor, tiến trình
con `gdbus`, dịch vụ D-Bus của shell, rồi callback của feature.

Các feature (`features/`, thứ tự đăng ký trong `registry.rs`):

| Feature | id | Nguồn dữ liệu | Hiện gì |
|---|---|---|---|
| Welcome | `welcome` | Không có | Lời chào kèm tên người dùng lấy từ biến môi trường `USER`, hiện ghi đè trong thời lượng chào mừng ngay khi đăng ký |
| Power | (trong `power/feature.rs`) | Nút bấm người dùng hoặc trigger D-Bus | Các nút nguồn dạng popover; chọn một nút gọi `ExecutePowerActionHandler` |
| Volume | (trong `system/hardware/volume.rs`) | Poller đọc `AudioReadPort` | Capsule âm lượng hiện khi mức hoặc tắt tiếng đổi |
| Brightness | (trong `system/hardware/brightness.rs`) | Poller đọc `BrightnessReadPort` | Capsule độ sáng khi giá trị đổi |
| Ime | `system_ime` | Sự kiện `ImeStateChanged` qua bridge | Hiện tiêu đề rút gọn của trạng thái bộ gõ mới khi khác trạng thái trước |
| Network | (trong `system/connectivity/network.rs`) | Poller ảnh chụp mạng | Capsule mạng khi vừa kết nối, ngắt kết nối hoặc chuyển mạng/loại mạng; dao động phần trăm tín hiệu chỉ lặng lẽ cập nhật icon theo tầng khi tầng đổi, không mở capsule |
| Bluetooth | (trong `system/connectivity/bluetooth.rs`) | Poller thiết bị đã kết nối | Capsule bluetooth khi tập thiết bị đổi |
| Battery | (trong `system/hardware/battery.rs`) | Poller pin và AC qua nút đọc | Capsule pin, với thông báo bắt đầu sạc và pin yếu do `BatteryWatch` quyết định |
| Clipboard | (trong `clipboard/feature.rs`) | Đọc revision trong nhịp tick của engine và trigger D-Bus | Popover lịch sử clipboard; điều khiển bàn phím và con trỏ chọn và chép mục về clipboard hệ thống |
| Recording | `recording` | Poller trạng thái ghi có cache | Capsule và popover ghi hình; xem mục 11 về backend chưa triển khai |
| Media | (trong `media/feature.rs`) | Poller metadata trình phát có cache | Tên bài hát, nghệ sĩ, điều khiển phát/dừng/chuyển bài và hàng sóng âm của visualizer (mức thật từ CAVA khi có nhị phân `cava`, sóng giả lập khi không) |

Một feature hoàn chỉnh thường gồm `feature.rs` nối engine, thư mục `ui/`
cho bề mặt của nó, thư mục `controller/` khi cần xử lý bàn phím/con trỏ,
và `service/` khi cần poller riêng. Media giữ poller metadata trong
`media/service/polling.rs` bằng `spawn_playerctl_polling`. Recording giữ
poller trạng thái trong `recording/service.rs` bằng `spawn_recording_polling`.
Clipboard tách controller bàn phím, controller con trỏ và các hàng trong
popover. Các feature thuộc hệ thống gói chung trong thư mục `system/` rồi
tách tiếp `connectivity/` và `hardware/`.

### 7.9 Bộ gõ phía giao diện: `topbar/bridge.rs`

Bridge này không chứa bộ gõ. Nó là một danh sách listener thread-local
trong luồng giao diện, nhận sự kiện `ImeStateChanged` từ vòng rút bus 50 ms
của bootstrap và gọi lần lượt mọi listener đã đăng ký bằng `on_ime_event`.
Hai nơi đăng ký hiện hữu là nút IME trong tray và feature IME của island.
Danh sách chỉ thêm, không có thao tác gỡ, vì cả hai nơi đăng ký này sống suốt
tuổi thọ của shell.

## 8. Tầng `adapters/outbound/`

### 8.1 Bus của shell: `protocol.rs`

`bus()` giữ một kết nối bus dùng chung trong `OnceLock`. Kết nối đầu tiên
đăng nhập với tên của ứng dụng shell và đăng ký ba chủ đề cần thiết cho sự
chạy của giao diện: cấu hình đã nạp lại, trạng thái bộ gõ và khóa màn hình.
Các hàm còn lại chỉ là cửa sổ hẹp trên client trong `libs/services`:

- `drain()` lấy toàn bộ tin đang chờ và chỉ giữ lại các tin sự kiện giải mã
  được thành `Event` của giao thức dùng chung. Đây là đường vào duy nhất của
  vòng lặp 50 ms.
- `is_compositor_connected()` trả lời có kết nối tới compositor được hay
  không; gọi hàm này cũng thử tạo kết nối nếu chưa có. Màn hình khóa dựa vào
  kết quả này để quyết định tự chạy hiệu ứng vào hay coi compositor đã điều
  khiển hiệu ứng.
- `notify_lock_exiting()` gửi yêu cầu đồng bộ `LockTransition{exiting: true}`
  tới peer có tên `wm` của compositor để thông báo màn hình khóa đang ra,
  và chỉ trả true khi compositor xác nhận.

### 8.2 Desktop và xác thực

`desktop.rs::SystemDesktopAdapter` cài `DesktopPort` bằng `libs/services`:

- Danh mục biểu tượng từ `fetch_desktop_entries`, vị trí từ
  `config::desktop_layout` với các thao tác dọn mục cũ, xóa hết (và ghi
  xuống đĩa ngay), tạo thư mục/tài liệu mới trên thư mục Desktop với tên
  không trùng bằng cách thêm hậu tố đếm.
- Terminal mở bằng `alacritty --working-directory`, lỗi thì thử `foot`, cả
  hai đều có cùng đối số thư mục làm việc.
- Mở mục tiêu qua hàm mở dùng chung của `services` (nối với `.desktop`
  entry); đưa vào thùng rác qua `gio::File.trash`.
- Hình nền đọc/ghi qua `services::wallpaper`; nội dung hình nền chưa đặt
  đường dẫn thì lấy các byte hình nền mặc định đóng gói.
- Avatar là file có tên cố định `avatar.png` trong thư mục cấu hình Babydra
  của người dùng hiện tại, chỉ có giá trị khi file tồn tại trên đĩa.

`pam.rs::PamPasswordVerifier` cài `PasswordVerifier` bằng cách chuyển thẳng
một cặp tên người dùng và mật khẩu xuống `services::auth::verify_password`,
tức PAM của hệ thống. Đây là ranh giới duy nhất của crate chạm vào PAM.

### 8.3 Adapter topbar: `system/topbar/`

Một adapter duy nhất `SystemTopbarAdapter` cài mọi port topbar, được chia
file theo nhóm port:

| File | Cài các port | Cách lấy dữ liệu thật |
|---|---|---|
| `core.rs` | Không cài port trực tiếp cho giao diện; giữ `NetworkReader` có mutex dùng cho tốc độ mạng, và `initialize_runtime()` | Tạo thư mục cấu hình, đăng ký phím tắt island một lần duy nhất qua `ShortcutClient`, hẹn `start_tray_host` ở nhịp giao diện đầu tiên. Hàm phụ `send_wm_request` gửi một yêu cầu đồng bộ tới peer `wm` |
| `device.rs` | Âm lượng đọc/ghi, pin đọc, độ sáng đọc/ghi | `services::system::volume`, `device/battery.rs` của crate này, `BacklightReader` của services. Đọc độ sáng thất bại trả 80% làm dự phòng |
| `network.rs` | Mạng đọc, bluetooth đọc/ghi, ánh sáng ban đêm đọc/ghi, IME ghi | Adapter mạng riêng trong `system/network/`, `device/bluetooth.rs`, `device/night_light.rs`. Ba thao tác IME gửi yêu cầu bus tới compositor qua `send_wm_request` |
| `media.rs` | Clipboard đọc/ghi, media đọc/ghi, chỉ số hệ thống đọc | `island/clipboard.rs`, `island/media.rs`, các reader hệ thống của services. Điều khiển media chạy tiến trình `playerctl` với lệnh nhận được |
| `tray.rs` | Cửa sổ đọc/ghi, tray đọc/ghi, menu ứng dụng đọc/ghi, mở Settings | Các hàm tray và dbus_menu của `services`, cửa sổ đang hoạt động qua `services` rồi lệnh cửa sổ một phần qua bus. Mở Settings chạy trên luồng phụ trợ tên `babydra-settings-launch` và thử lần lượt: lệnh `babydra-settings` trong PATH, file cùng tên cạnh file thực thi hiện tại, rồi `~/.local/bin/babydra-settings` |

Đọc cửa sổ đang hoạt động phục vụ pill trái và app menu đi qua chính
adapter này, dù dữ liệu của nó cũng được compositor duy trì trên bus. Khi
bộ gõ cần đổi, chỉ có đường bus: không có đường tắt nào trong shell tự soạn
chữ.

### 8.4 Đọc/thao tác thiết bị: `system/device/` và `system/network/`

- `device/battery.rs`: dùng `BatteryReader` của services cho dung lượng,
  trạng thái sạc, công suất và năng lượng. Trạng thái cắm sạc ở phần cứng
  được xác định bằng cách quét `/sys/class/power_supply` tìm nguồn loại
  `Mains` hoặc `AC` có `online` là `1`.
- `device/bluetooth.rs`: chạy tiến trình con `bluetoothctl` với thời gian
  chờ có giới hạn. Stdout của tiến trình con được một luồng nền đọc hết vào
  bộ nhớ để tránh tiến trình con bị treo vì đầy ống; quá thời gian chờ thì
  tiến trình bị giết. Danh sách thiết bị đã kết nối được phân tích từ đầu ra
  của `bluetoothctl devices Connected`; trạng thái bật được đọc từ
  `Powered: yes` trong `bluetoothctl show`. Toàn bộ thao tác này đồng bộ và
  có thể chậm, đó là lý do các lần đọc của nó nằm sau poller hoặc preload.
- `device/night_light.rs`: trạng thái bật được suy từ việc tiến trình
  `gammastep` hoặc `wl-gammarelay` có đang chạy hay không bằng `pgrep -x`.
  Bật thì chạy `gammastep -O 4500 -b 1.0:1.0`; tắt thì chỉ `pkill -x
  gammastep`. Lưu ý điểm không đối xứng: `wl-gammarelay` được tính là đang
  bật nhưng không được lệnh tắt này dừng.
- `network/adapter.rs`: trạng thái mạng từ `get_active_network_info` của
  services, gồm cả địa chỉ IP và tên giao diện. Độ mạnh của wifi lấy từ cột
  `SIGNAL` của dòng đang kết nối trong `nmcli dev wifi list ifname <giao diện>`
  (không rescan); khi nmcli không trả được thì đọc mức dBm từ
  `/proc/net/wireless` rồi đổi sang phần trăm bằng quy tắc ở domain. Không
  phải wifi thì độ mạnh là 0.

### 8.5 Nguồn điện máy: `system/power.rs`

`SystemPowerAdapter` ánh xạ `PowerAction` xuống hai họ lệnh. Tắt máy, khởi
động lại và ngủ đi qua đối số `systemctl` của enum dùng chung. Đăng xuất
không có đối số systemctl tương ứng: nếu có `XDG_SESSION_ID`, nó chạy
`loginctl terminate-session <id>`; nếu không có, nó chạy
`pkill -fi babydrade` để tự kết thúc shell. Lỗi khởi chạy tiến trình được đổi
thành `PowerActionFailed` kèm nguyên văn lỗi của hệ điều hành.

### 8.6 Island ở outbound: `island/`

- `clipboard.rs`: lịch sử clipboard được ánh xạ từ dịch vụ clipboard dùng
  chung sang `domain::island::ClipboardEntry`. Số revision là một hàm băm
  lăn trên toàn bộ bản xem trước và mốc thời gian của lịch sử, được cache
  có hạn theo thời gian trong bộ nhớ thread-local; có hàm hủy cache
  này khi ghi mục mới. Chép một mục vào hệ thống chạy `wl-copy` nạp dữ liệu vào
  stdin, đồng thời ghi lại vào lịch sử dùng chung.
- `media.rs`: metadata lấy bằng `playerctl metadata --format` với mẫu định
  dạng hằng số dùng chung, trả về đúng một dòng để domain phân tích. Điều
  khiển phát/dừng nằm ở port ghi của adapter topbar như đã nói. Ảnh bìa:
  đường dẫn `file://` và đường dẫn tuyệt đối được đọc trên đĩa; URL bắt đầu
  bằng `http` được tải bằng `curl -s -L --max-time 5`; còn lại trả về một
  vec rỗng đóng gói sẵn.
- `recording.rs`: xem mục 11. Adapter này hiện là khung chưa triển khai
  backend ghi.

### 8.7 Adapter giả cho kiểm thử: `in_memory/`

Module chỉ được biên dịch khi cấu hình test (`#[cfg(test)] pub mod
in_memory` trong `outbound/mod.rs`), không phải một phần của tiến trình
chạy thật:

- `InMemoryPowerActionPort`: ghi lại mọi hành động nguồn đã gọi vào một
  danh sách, hoặc luôn thất bại với thông điệp cấu hình sẵn.
- `InMemoryTopbarAdapter`: cài mọi port topbar với trạng thái nằm trong các
  `Mutex`, các lệnh ghi cập nhật lại trạng thái đã đọc. Dùng cho test của
  query `LeftPill`/`Topbar`, command âm lượng, độ sáng, và nguồn điện.

### 8.8 Chuyển đổi tray và menu: `tray.rs`

File này là cầu nối thuần túy giữa mô hình domain và các dịch vụ của
`libs/services`: nó đổi `TrayItem` của domain sang kiểu tray của services
khi kích hoạt, đổi cây `DbusMenuItem` đệ quy sang `MenuItem` của domain cho
cả menu tray lẫn menu ứng dụng, và chuyển `MenuAction` trở lại kiểu tham
chiếu hành động của services khi kích hoạt một mục menu.

## 9. Cách thức hoạt động tổng hợp

### 9.1 Khởi động

```text
main.rs
  tracing theo RUST_LOG
  babydrade::run()                                  bootstrap/app.rs
    startup hook (một lần)
      ui_kit::init_theme()
      SystemTopbarAdapter::initialize_runtime()
        đảm bảo thư mục cấu hình Babydra
        đăng ký phím tắt island với compositor qua bus (ShortcutClient)
        hẹn start_tray_host() ở timeout 0 của GLib
    activate (mỗi lần kích hoạt của GTK)
      desktop::attach        cửa sổ nền + hai lần tải nền song song
      topbar::attach         khung chờ ba ngăn + bốn lần tải nền song song
      lock::preload_wallpaper tải nền mờ của màn hình khóa trước
      timeout 50 ms           vòng rút sự kiện bus và xử lý yêu cầu khóa
```

Khởi động không chờ bus sẵn sàng. Lần rút đầu tiên gọi `protocol::bus()` mới
thật sự kết nối tới compositor và đăng ký các chủ đề. Nếu compositor chưa
lên, `drain()` trả danh sách rỗng và vòng lặp thử lại ở nhịp sau.

### 9.2 Ba nhịp làm mới dữ liệu

Dữ liệu trên giao diện đi theo ba nhịp độc lập nhau:

1. Nạp trước một lần: các query ở tầng application chạy từng thao tác đọc
   trên luồng nền và có hạn chót chung. Nhịp này lấp đầy khung chờ bằng dữ
   liệu thật đúng thời điểm widget xuất hiện.
2. Polling theo tính năng: mỗi chỉ báo tự poll với nhịp riêng của nó
   (âm lượng, pin, độ sáng, mạng, bluetooth, media, clipboard và tray).
   Triệu chứng chung là chỉ sửa giao diện khi giá trị thật sự đổi, bằng
   cách so với giá trị trước khi vẽ lại.
3. Sự kiện đẩy: thay đổi cấu hình, trạng thái bộ gõ và yêu cầu khóa màn hình
   được compositor phát qua bus và được xử lý ở vòng 50 ms. Các refresh của
   desktop và chỉ báo IME là kết quả trực tiếp của nhịp này.

Ngoại lệ so với mô hình ba nhịp trên là các timer của từng widget cụ thể:
đồng hồ topbar 1 giây, kiểm tra tray 500 ms, kiểm tra cửa sổ đang hoạt động
cho app menu 150 ms, kiểm tra cờ tải lại hình nền 100 ms, làm mới popover
trạng thái đang hiện 2 giây, nhịp tick của island 250 ms, và kiểm tra
bố cục tray tính theo thời gian nghỉ trong `LayoutCoordinator`.

### 9.3 Khóa và mở khóa

```text
sự kiện LockScreen trên bus
  -> vòng 50 ms: lock::request() vào hàng đợi của LockSession
  -> (cùng vòng) take_request() tiêu thụ hàng đợi
  -> lock::show(app, desktop)
       GtkLockPresenter mang AuthenticateHandler(PamPasswordVerifier)
       ShowLockScreenHandler.begin_show()       Idle|Requested -> Active
       presenter.present(on_unlocked)
         một cửa sổ khóa cho mỗi màn hình, màn hình chính nhập mật khẩu
         Enter -> spawn_preload("babydra-lock-auth")
           Granted -> on_unlock()
             notify_lock_exiting() tới peer "wm" được
               -> chờ mờ ra, hủy cửa sổ, rồi callback finish()
             không được
               -> tự chạy chuyển động ngược, hủy cửa sổ, callback finish()
           Denied  -> mở lại ô nhập, nạp hiệu ứng rung, hẹn đặt lại trạng thái
       present() == false -> finish(), trả lỗi LockScreenUnavailable
```

Điểm cần chú ý khi gỡ lỗi khóa màn hình: hai đường ra có thứ tự thông báo
rất khác nhau. Trường hợp đầu tiên thông báo cho compositor trước, để
compositor có thể tự chạy chuyển động ra của nó; trường hợp thứ hai shell tự
chạy ngược hiệu ứng vào. Việc khóa đang được coi là do compositor điều khiển
hay không được quyết định ngay lúc tạo cửa sổ bằng
`protocol::is_compositor_connected()` trong `window.rs`.

### 9.4 Dynamic Island một nhịp tick

```text
mỗi 250 ms: IslandCapsule -> IslandEngine.tick(rc)
  refresh_requests    alive || popover mở || (đang hover và feature cho giữ)
                        -> state.request()    ngược lại -> expire_if_due(now)
  tick của từng feature: đọc dữ liệu của nó, có thể gọi ctx.show_for/override
  ordered_requests    các lượt đang được yêu cầu, xếp theo arbitration
  chọn lượt thắng:     lựa chọn thủ công nếu còn hợp lệ, ngược lại lượt đầu
  nếu lượt thắng khác lượt đang hiển thị:
                        apply_transition (mở rộng/thu hẹp capsule, đổi nội dung)
```

Bấm vào capsule gọi `on_click` của lượt đang hiển thị, trong các feature đó
thường là đóng/mở popover của chính nó. Cuộn trên capsule chọn thủ công lượt
kế tiếp hoặc lượt trước trong ngăn xếp đang chờ; lựa chọn thủ công này bị
thay thế khi một yêu cầu tự động có độ ưu tiên cao hơn và số thứ tự mới hơn
đến, hoặc khi lượt đã chọn không còn trong ngăn xếp.

### 9.5 Mở và đóng lớp phủ

Thứ tự ưu tiên khi mở một lớp phủ mới hiện tại là: mở một panel (lịch hoặc
trung tâm điều khiển) đóng mọi panel khác và đóng popover của island trước,
qua `register_panel`. Mở một menu ngữ cảnh làm cửa sổ bắt lấy chuột (dismiss layer) hiển thị.
Bấm ra ngoài topbar đóng popover của island nằm ngoài điểm bấm và menu ngữ
cảnh, nhưng không tự đóng panel đang hoạt động, panel tự đóng theo điều kiện
riêng của nó (mất focus và không có popover con, hoặc bấm ra ngoài vùng bắt
của chính panel).

## 10. Phụ thuộc và liên hệ

| Loại | Chi tiết |
|---|---|
| Workspace | `common` cho giao thức bus, hằng số, enum và quản lý thread; `services` cho toàn bộ truy vấn hệ thống, cấu hình, bus client, clipboard, tray và xác thực PAM; `ui-kit` cho widget, icon, stylesheet, hình học popover và cửa sổ layer-shell; `animation` (feature `gtk`) cho toàn bộ chuyển động trên widget GTK |
| Tiến trình ngoài được gọi | `playerctl`, `curl`, `wl-copy`, `bluetoothctl`, `iw`, `pgrep`, `pkill`, `gammastep`, `alacritty`, `foot`, `systemctl`, `loginctl`, `gdbus` (qua các lệnh phím tắt island), `slurp` và `xrandr` (chỉ ở adapter ghi hình) |
| Qua bus với `BabyDraWM` | Nhận `ConfigReloaded`, `LockScreen`, `ImeStateChanged`; gửi yêu cầu đổi bộ gõ, hành động cửa sổ, đăng ký phím tắt island và thông báo `LockTransition` khi thoát màn hình khóa |
| Qua bus phiên với chính nó | Dịch vụ D-Bus của island nhận lệnh hiện/tắt clipboard, nguồn và ghi hình từ các phím tắt do chính shell đăng ký; đây không phải là bus của compositor |
| Không phụ thuộc | Crate `BabyDraLogin` không được dùng làm thư viện và crate `ime` không được liên kết; bộ gõ chỉ được đổi qua bus |

## 11. Hiện trạng cần biết khi đọc và sửa

Phần này liệt kê các chỗ giao diện đã có sẵn nhưng hành động chưa nối tới hệ
thống ở bản hiện tại. Đây là ghi nhận trung thực của mã nguồn, không phải
lỗi của tài liệu:

- **Ghi hình chưa có backend.** `outbound/island/recording.rs` cài
  `RecordingPort` ở dạng khung: `is_recording()` luôn trả false,
  `elapsed_secs()` luôn 0, và `start`, `stop`, `toggle_pause` đều trả lỗi
  `RecordingError::Unavailable`; hai hàm tắt tiếng xuất/micro trả false.
  Giao diện của feature ghi hình vẫn đầy đủ (capsule, popover cấu hình,
  chọn vùng, hẹn giờ), nhưng bấm bắt đầu sẽ nhận lỗi không khả dụng.
  Hai hàm phụ duy nhất có hành vi thật là `select_geometry()` chạy
  `slurp` để chọn vùng và `display_output_names()` chạy `xrandr --query`
  (một công cụ của X11) với dự phòng là `Display 1`; thư mục ghi là thư mục
  video của người dùng, dự phòng thư mục nhà rồi thư mục tạm.
- **Ô không làm phiền** trong trung tâm điều khiển không đổi trạng thái nào:
  callback của nó là một closure rỗng.
- **Ô dọn dẹp** hiện số 0 B cố định cho cả ba mục và nút xóa chỉ đóng
  popover.
- **Danh sách thông báo** trong cửa sổ lịch luôn ở trạng thái trống; chưa có
  nguồn thông báo nào được nối vào.
- **Menu chuột phải của biểu tượng desktop**: `Copy`, `Cut`, `Properties`
  không có hành động. `Open` và `Move to Trash` hoạt động.
- **Chỉ báo pin tắt khi không có pin lúc khởi động.** `create_battery_w`
  trả `None` khi lần nạp đầu không có số đọc pin, và không có poller nào
  được khởi động để phát hiện pin xuất hiện sau. Máy tính để bàn không có
  pin sẽ không bao giờ thấy chỉ báo này trong phiên đó.
- **Đèn ban đêm tắt không đối xứng.** Kiểm tra trạng thái chấp nhận cả
  `gammastep` và `wl-gammarelay`, nhưng lệnh tắt chỉ giết `gammastep`.
- **Mở khóa khi bus mất kết nối** đi đường tự chạy ngược hiệu ứng trong
  shell thay vì để compositor điều khiển. Đây là hành vi có chủ đích, nhưng
  là điểm cần kiểm tra khi chẩn đoán việc cửa sổ khóa không đóng đúng cách.

## 12. Kiểm thử

Test tự động trong crate nằm rải rác tại các module thuần:

| Nhóm | File có test | Bao phủ chính |
|---|---|---|
| Domain desktop | `entry.rs`, `grid.rs`, `wallpaper.rs` | Từ chối mục rỗng, icon dự phòng, tính số hàng và vị trí lưới, quyết định áp hình nền |
| Domain island | `view_state.rs`, `arbitration.rs`, `device/battery.rs`, `device/network.rs`, `device/ime.rs`, `device/volume.rs`, `feature/media.rs` | Hết hạn theo thời gian hiển thị, thứ tự arbitrate, thông báo pin một lần, đổi dBm sang phần trăm, phân tích metadata playerctl |
| Domain khóa | `lock.rs`, `motion.rs` | Các chuyển trạng thái của `LockSession`, đối xứng giữa mở rộng và thu hẹp của island |
| Application | `commands/lock/*.rs`, `commands/power.rs`, `commands/topbar/audio.rs`, `display.rs`, `queries/left_pill.rs`, `queries/topbar.rs` | Hàng đợi khóa, hiển thị bị từ chối đặt lại phiên, kẹp khoảng giá trị, giá trị dự phòng khi nạp quá hạn |
| Inbound | `topbar/view.rs`, `control/layout.rs`, `control/status/popover/volume.rs`, `control/tray/render.rs`, `system/app_menu/identity.rs` | Chuyển trạng thái lành tính một lần, chiếu mép trái khi tray mở rộng, tính bề ngang tray và chuẩn hóa danh tính ứng dụng |

Các test của application dùng adapter `in_memory/` ở outbound. Giao diện
GTK, cửa sổ layer-shell, bus tới compositor và PAM cần môi trường phiên
thật để kiểm thử đầu-cuối, không có trong bộ test tự động thông thường.

```sh
cargo test -p BabyDraDE
```
