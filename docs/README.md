# BabyDraDE — Tài liệu dự án

BabyDraDE là một môi trường desktop tối giản cho Linux/Wayland, viết bằng Rust.
Compositor chạy trực tiếp trên TTY bằng backend DRM/udev của Smithay, không
chạy trên một compositor khác. Bộ gõ tiếng Việt nằm ngay trong tiến trình
compositor. Giao diện shell (topbar, desktop, màn hình khóa) là ứng dụng GTK4
dùng layer-shell, giao tiếp với compositor qua một bus tin nhắn nội bộ trên
abstract Unix socket.

Phiên bản hiện tại: `0.1.0`.

## 1. Đọc tài liệu này theo thứ tự nào

| Tài liệu | Nội dung | Đọc khi |
|---|---|---|
| [Tổng quan và kiến trúc](architecture.md) | Mô hình tiến trình, luồng khởi động, bus IPC, nguyên tắc phân lớp | Muốn hiểu hệ thống vận hành thế nào |
| [Build và cài đặt](build-and-install.md) | Yêu cầu hệ thống, build, `install.sh`, cấu hình greetd, kiểm thử | Muốn cài hoặc chạy thử |
| [Cấu hình](configuration.md) | File cấu hình người dùng, phím tắt, vị trí file trên đĩa | Muốn thay đổi thiết lập |
| [crates/BabyDraWM](crates/BabyDraWM.md) | Compositor và window manager | Sửa phần hiển thị, cửa sổ, bàn phím/chuột |
| [crates/BabyDraDE](crates/BabyDraDE.md) | Ứng dụng shell desktop: topbar, desktop, lock screen | Sửa giao diện desktop |
| [crates/BabyDraLogin](crates/BabyDraLogin.md) | Màn hình đăng nhập (greeter) cho greetd | Sửa luồng đăng nhập |
| [libs/common](libs/common.md) | Hằng số, enum dùng chung, giao thức bus, quản lý thread | Cần định nghĩa dùng chung giữa các crate |
| [libs/ime](libs/ime.md) | Bộ gõ tiếng Anh/Việt, 9 phương pháp gõ, 17 bảng mã ra | Sửa chức năng gõ tiếng Việt |
| [libs/animation](libs/animation.md) | Hệ thống animation độc lập với tốc độ khung hình | Sửa hiệu ứng chuyển động |
| [libs/services](libs/services.md) | Dịch vụ hệ thống: cấu hình, phần cứng, mạng, clipboard, theme, i18n | Cần đọc/ghi trạng thái hệ thống |
| [libs/ui-kit](libs/ui-kit.md) | Bộ thành phần giao diện GTK4 dùng lại được | Cần thêm/sửa widget dùng chung |

Chi tiết nội bộ của từng crate nằm trong file riêng của crate đó. Tài liệu này
chỉ mô tả bức tranh toàn cảnh.

## 2. Các tiến trình trong một phiên đăng nhập

Một phiên BabyDraDE gồm ba file thực thi do workspace tạo ra:

| File thực thi | Crate | Vai trò |
|---|---|---|
| `BabyDraWM` | `crates/BabyDraWM` | Compositor + window manager. Nắm thiết bị DRM/libinput qua libseat, quản lý cửa sổ, render lên màn hình, chạy bộ gõ, và là máy chủ (router) của bus IPC. |
| `BabyDraDE` | `crates/BabyDraDE` | Ứng dụng shell. Dựng topbar, desktop, Dynamic Island, màn hình khóa bằng GTK4 layer-shell. Nhận trạng thái hệ thống qua bus, gửi lệnh ngược lại compositor. |
| `babydra-greeter` | `crates/BabyDraLogin` | Màn hình đăng nhập chạy dưới greetd trong một Wayland compositor tạm (`cage`). Xác thực qua giao thức greetd, sau đó yêu cầu greetd khởi động `BabyDraWM` thành phiên đăng nhập chính. |

Ngoài ba tiến trình trên, `BabyDraWM` còn hoạt động ở chế độ công cụ khi được
gọi với tham số dòng lệnh (`--settings`, `--filedialog-chooser`,
`--screenshot-editor`). Ở chế độ này nó chỉ mở một cửa sổ GTK rồi thoát, không
khởi động compositor. Chi tiết xem
[crates/BabyDraWM](crates/BabyDraWM.md#7-các-chế-độ-chạy).

Năm thư viện dùng chung không phải tiến trình riêng; chúng được liên kết tĩnh
vào các file thực thi kể trên:

| Thư viện | Đường dẫn | Vai trò ngắn |
|---|---|---|
| `common` | `libs/common` | Hằng số, enum, giao thức bus IPC, quản lý thread nền |
| `ime` | `libs/ime` | Lõi bộ gõ, không phụ thuộc giao diện |
| `animation` | `libs/animation` | Animation theo thời gian thực, độc lập với nhà đồ họa |
| `services` | `libs/services` | Đọc/ghi cấu hình, truy vấn hệ thống, theme, i18n |
| `ui-kit` | `libs/ui-kit` | Widget GTK4, icon, stylesheet dùng chung |

## 3. Sơ đồ quan hệ giữa các thành phần

```text
                         greetd (trên tty1)
                              |
                    chạy (qua cage, tạm thời)
                              v
                       babydra-greeter ---- xác thực thành công ----+
                              |                                   |
                              +---- greetd khởi động phiên: ------+
                                                                      v
+---------------------------------------------------- BabyDraWM (compositor, TTY chính)
|  Wayland clients <---> protocol/xdg-shell/layer-shell/text-input
|  libinput/DRM/udev <---> backend udev, render Glow, blur
|  bộ gõ (libs/ime) nằm trong tiến trình này
|  router của bus IPC (abstract socket)
+----------------------------------------------------+
                              ^  IPC có kiểu (Request/Event/Response)
                              |  abstract Unix socket, JSON theo dòng
                              v
                       BabyDraDE (shell GTK4 layer-shell)
                         topbar / desktop / lock screen
                              |
                    dùng chung: common, services, ui-kit, animation

Ứng dụng thường (terminal, trình duyệt, ...) là client Wayland của BabyDraWM,
không biết gì về BabyDraDE hay bus IPC.
```

Ý nghĩa của sơ đồ:

- `BabyDraWM` là trung tâm duy nhất tiếp xúc trực tiếp với phần cứng và với
  các cửa sổ. Mọi thao tác cửa sổ, bàn phím, chuột đều qua nó.
- `BabyDraDE` không phải compositor. Nó chỉ là một client Wayland đặc biệt
  (dùng layer-shell) vẽ shell. Nếu `BabyDraDE` tắt, cửa sổ ứng dụng vẫn chạy;
  mất topbar/desktop/lock screen.
- `babydra-greeter` chỉ tồn tại trước khi đăng nhập. Sau khi đăng nhập thành
  công, greetd khởi động `BabyDraWM` và greeter kết thúc.
- Bus IPC chỉ dành cho giao tiếp nội bộ giữa compositor và shell, không phải
  giao thức công khai cho ứng dụng ngoài.

## 4. Luồng khởi động từ lúc bật máy

```text
1. greetd chạy trên tty1, mở babydra-greeter bằng cage.
2. Người dùng nhập tên và mật khẩu trên greeter.
3. Greeter gửi yêu cầu xác thực tới greetd qua GREETD_SOCK.
4. Xác thực đúng: greetd nhận lệnh StartSession với lệnh "BabyDraWM"
   và khởi động nó với tư cách phiên đăng nhập của người dùng.
5. BabyDraWM lấy quyền thiết bị qua libseat, khởi tạo backend DRM/udev,
   phát hành Wayland socket, bật router bus IPC và gửi sự kiện CompositorReady.
6. BabyDraWM đọc danh sách autostart (mặc định có "BabyDraDE") và khởi chạy.
7. BabyDraDE kết nối bus, vẽ topbar/desktop, đăng ký nhận thay đổi cấu hình,
   trạng thái bộ gõ và yêu cầu khóa màn hình.
```

Nếu đăng nhập thất bại, greeter báo lỗi trên màn hình và giữ nguyên phiên;
không có compositor chính nào được khởi động.

## 5. Nguyên tắc kiến trúc chung

Hầu hết các crate đều theo mô hình Hexagonal Architecture (Ports & Adapters):

```text
Hệ thống bên ngoài (Wayland, DRM, GTK, file, tiến trình con)
        |                                   |
   inbound adapter                    outbound adapter
        v                                   ^
application (use case + port) ---------------+
        |
     domain (quy tắc thuần, không I/O, không framework)
```

- `domain/`: dữ liệu và quy tắc thuần của crate. Không import GTK, Smithay,
  socket hay tiến trình hệ thống.
- `application/`: điều phối use case, định nghĩa port (trait) mà use case cần.
- `adapters/inbound/`: phía điều khiển — nhận sự kiện từ bên ngoài và gọi vào
  application/domain.
- `adapters/outbound/`: phía được gọi — cài đặt port bằng cách gọi hệ thống
  bên ngoài (đọc file, gọi D-Bus, chạy tiến trình, ...).
- `bootstrap/`: nơi duy nhất nối các implementation cụ thể lại với nhau
  (composition root) trước khi vào vòng lặp sự kiện.

Nhờ đó, `libs/ime`, phần lõi của `libs/animation` và `libs/common` có thể kiểm
thử bằng dữ liệu thuần, không cần màn hình hay quyền thiết bị.

## 6. Cây thư mục gốc của dự án

```text
BabyDraDE/
├── Cargo.toml                  # Workspace: 8 crate thành viên, lint dùng chung
├── Cargo.lock                  # Khóa phiên bản dependency chính xác
├── rust-toolchain.toml         # Kênh Rust cố định (1.100.0) + rustfmt/clippy
├── rustfmt.toml / clippy.toml / deny.toml / nextest.toml / typos.toml
├── README.md                   # Giới thiệu ngắn ở thư mục gốc
├── LICENSE                     # MIT
├── install.sh                  # Điểm vào cài đặt; gọi tuần tự scripts/01..07
├── config/
│   └── default.toml            # File cấu hình mẫu minh họa (không phải file
│                               #   đang dùng trực tiếp; xem configuration.md)
├── assets/
│   ├── wallpaper/              # Hình nền mặc định
│   ├── gtk/{light,dark}/       # Theme GTK hệ thống mẫu
│   ├── font/                   # Font đóng gói (UI, mono, icon, emoji)
│   └── icons/                  # Icon cửa sổ tối thiểu (close, minimize, ...)
├── packaging/
│   └── greetd/config.toml      # Cấu hình greetd mẫu: chạy greeter trên tty1
├── scripts/                    # Các bước cài đặt, đánh số theo thứ tự chạy
│   ├── common.sh               # Hàm dùng chung (sudo/doas, thư mục, biến môi trường)
│   ├── 01-environment.sh       # Locale hệ thống về en_US.UTF-8, keymap us
│   ├── 02-gtk-theme.sh         # Đồng bộ theme GTK 3/4 theo lựa chọn dark/light
│   ├── 04-dependencies.sh      # Cài gói hệ thống bằng pacman (Arch-only), cấu hình PAM keyring
│   ├── 05-session.sh           # Nhóm video/render/seat/input, seatd, quyền TTY
│   ├── 06-build-install.sh     # cargo build --release, cài 3 binary, xdg-open shim
│   ├── 07-services.sh          # Tạo user greeter, cài /etc/greetd/config.toml
│   └── 08-portal.sh            # Routing XDG portal FileChooser sang gtk backend, dọn backend babydra cũ
├── crates/
│   ├── BabyDraWM/              # Compositor (binary BabyDraWM)
│   ├── BabyDraDE/              # Shell desktop (binary BabyDraDE)
│   └── BabyDraLogin/           # Greeter (binary babydra-greeter)
├── libs/
│   ├── common/                 # Hằng số + protocol + threading dùng chung
│   ├── ime/                    # Bộ gõ tiếng Việt/Tiếng Anh
│   ├── animation/              # Hệ thống animation
│   ├── services/               # Dịch vụ hệ thống và cấu hình
│   └── ui-kit/                 # Widget GTK dùng lại
└── docs/                       # Bộ tài liệu này
```

## 7. Tính năng chính

- Compositor Wayland trên Smithay, backend udev/DRM gốc, renderer Glow, hỗ
  trợ hardware scanout trực tiếp khi có thể.
- Bộ gõ tiếng Việt chạy trong compositor qua `zwp_text_input_v3`: 9 phương
  pháp gõ (Telex, VNI, VIQR, Microsoft, Telex 2, Telex W, Telex+VNI,
  Telex+VNI+VIQR, VNI kiểu Pháp) và 17 bảng mã đầu ra. Tiếng Anh đi qua
  nguyên trạng. Không cần daemon IME ngoài, không có popup ứng viên.
- Shell GTK4 layer-shell: topbar kèm Dynamic Island (thông báo trạng thái
  media, clipboard, ghi màn hình, pin, mạng, âm lượng, IME, chào mừng),
  màn hình desktop với lưới biểu tượng và hình nền, màn hình khóa có xác
  thực PAM.
- Công cụ chạy cùng tiến trình compositor: Settings, hộp thoại chọn file,
  trình chỉnh sửa ảnh chụp màn hình; launcher và trình chuyển cửa sổ
  (switcher) vẽ trực tiếp trong compositor.
- Bus IPC có kiểu giữa compositor và shell: router, kết nối theo peer,
  chủ đề retained (peer đến sau vẫn nhận được trạng thái gần nhất), đối
  chiếu yêu cầu/phản hồi bằng `MessageId`.
- Cấu hình TOML gồm nhiều file theo nhóm chức năng, theo dõi thay đổi và
  nạp lại trong thời gian ngắn; chi tiết ở [configuration.md](configuration.md).

Giới hạn đã biết ở phiên bản này: XWayland và trang trí cửa sổ tùy chỉnh
không bật mặc định; ứng dụng Qt5 dùng text-input v2 nên không nhận được văn
bản từ bộ gõ tích hợp (v2 khác v3).

## 8. Công nghệ nền

| Thành phần | Thư viện | Mục đích |
|---|---|---|
| Compositor | `smithay 0.7` | Giao thức Wayland, backend DRM/udev/libinput, renderer Glow |
| Bộ gõ tiếng Việt | `bamboo-core 0.6` | Thuật toán gõ Telex/VNI/... ở tầng lõi |
| Giao diện shell | `gtk4 0.11`, `gtk4-layer-shell 0.8` | Topbar, desktop, lock screen, greeter |
| Giao tiếp hệ thống | D-Bus (qua `gio`/`glib`) | Mạng, Bluetooth, tray, menu ứng dụng, nguồn âm thanh |
| Đăng nhập | `greetd_ipc 0.10` (greeter), PAM (lock screen) | Xác thực người dùng |

Phiên bản Rust được chốt trong `rust-toolchain.toml`. Các dependency trực
tiếp đều dùng license MIT trừ khi có ghi chú khác trong `Cargo.lock`.
