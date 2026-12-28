# Build, cài đặt và kiểm thử

Tài liệu này mô tả cách dựng dự án từ mã nguồn, cài đặt bằng script đi kèm,
và các lệnh kiểm tra thường dùng. Cách chạy phiên đăng nhập do greetd khởi
động được mô tả ở mục 4.

## 1. Yêu cầu

| Hạng mục | Yêu cầu |
|---|---|
| Hệ điều hành | Linux, có TTY thật và quyền truy cập thiết bị DRM qua libseat (thường cần thuộc các nhóm `video`, `render`, `seat`, `input`) |
| Rust | Kênh được chốt trong `rust-toolchain.toml` (`1.100.0`, kèm `rustfmt` và `clippy`) |
| Thư viện hệ thống khi build | Wayland, xkbcommon, EGL/GLES, DRM, GBM, libinput, libseat, GTK4, cairo, Pango, PipeWire — script `04-dependencies.sh` cài theo họ distro đang dùng |
| Dịch vụ đăng nhập | `greetd` cho màn hình đăng nhập; `cage` để chạy greeter dạng layer-shell |
| Công cụ hỗ trợ | `wl-clipboard` cho clipboard; `seatd` hoặc cơ chế libseat tương đương của hệ thống |

Dự án không hỗ trợ chạy compositor trong một phiên đồ họa khác như cửa sổ
thử nghiệm thông thường. `BabyDraWM` yêu cầu quyền thiết bị trên TTY.

## 2. Build từ mã nguồn

Chạy tại thư mục gốc của repository:

```sh
cargo build --release
cargo test --workspace
```

Kết quả build nằm trong `target/release/`:

| File | Nguồn |
|---|---|
| `BabyDraWM` | `crates/BabyDraWM` |
| `BabyDraDE` | `crates/BabyDraDE` |
| `babydra-greeter` | `crates/BabyDraLogin` |

Chỉ build một crate khi đang sửa riêng crate đó, ví dụ
`cargo build -p BabyDraWM --bin BabyDraWM`. Workspace mặc định
(`default-members` trong `Cargo.toml` gốc) gồm các binary và
`libs/animation`, `libs/common`; các thư viện còn lại được build theo khi
dependency cần tới.

Lệnh kiểm tra theo quy ước đóng góp của dự án:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Một số test IPC cần quyền tạo abstract socket hoặc truy cập môi trường đồ
họa. Khi chạy trong sandbox hạn chế, test kết nối có thể thất bại vì quyền
mặc dù code không đổi; nên phân biệt lỗi quyền với lỗi logic khi đọc kết quả.

## 3. Cài đặt bằng install.sh

`./install.sh` chạy lần lượt các script trong `scripts/` và dừng ngay khi một
bước thất bại:

| Bước | Việc thực hiện |
|---|---|
| `01-environment.sh` | Đặt locale hệ thống về `en_US.UTF-8`, keymap console `us` nếu file cấu hình còn trống/giá trị cũ |
| `02-gtk-theme.sh` | Chọn biến thể theme `dark`/`light` (biến môi trường `BABYDRADE_GTK_THEME`, hoặc `settings.ini` hiện có, mặc định dark) và đồng bộ cấu hình GTK 3/4 |
| `04-dependencies.sh` | Cài gói hệ thống cần thiết bằng pacman (chỉ hỗ trợ Arch Linux và các bản dẫn xuất dùng pacman); bỏ qua bước này nếu truyền `--skip-deps` |
| `05-session.sh` | Thêm user vào nhóm `video/render/seat/input`, khởi chạy `seatd` nếu có; bỏ qua trên máy đã có phiên đồ họa |
| `06-build-install.sh` | `cargo build --release --workspace`, xóa binary cũ cùng tên đã đổi trước đây, cài ba binary vào thư mục hệ thống có quyền ghi và `~/.local/bin`, tạo liên kết `window-manager` và shim `xdg-open` trỏ vào `BabyDraWM` |
| `07-services.sh` | Tạo user hệ thống `greeter` nếu chưa có, cài cấu hình greetd vào `/etc/greetd/config.toml` từ `packaging/greetd/config.toml` |
| `08-portal.sh` | Cấu hình XDG portal (`FileChooser=gtk`, bỏ backend `babydra` cũ đã hỏng và `Inhibit=none`) vào `~/.config/xdg-desktop-portal/portals.conf` và `/etc/xdg/xdg-desktop-portal/portals.conf`, xóa đăng ký backend cũ, restart `xdg-desktop-portal` nếu đang chạy |

Tùy chọn của `install.sh`:

| Tùy chọn | Ý nghĩa |
|---|---|
| `--install-deps` / `-i` | Ép cài lại dependency dù script phát hiện đã có |
| `--skip-deps` | Bỏ qua bước cài gói hệ thống trong `04-dependencies.sh` |

Script dùng `sudo` hoặc `doas` khi cần quyền root (`scripts/common.sh`).
`install.sh` không tự đăng nhập hay khởi động compositor; sau khi cài xong,
khởi động lại máy hoặc dịch vụ greetd để phiên mới dùng binary vừa cài.

### Icon theme cho app/folder (Fluent, ngoài repo)

Icon app, folder và MIME trong launcher/file dialog lấy từ icon theme hệ
thống của GTK (`gtk-icon-theme-name`), không nhúng trong binary. Cấu hình
GTK do `02-gtk-theme.sh` đồng bộ (`assets/gtk/{dark,light}/settings.ini`)
chỉ sẵn `Fluent-dark`/`Fluent` — cài thêm icon theme
[Fluent của vinceliuice](https://github.com/vinceliuice/Fluent-icon-theme)
(GPL-3.0, cài ngoài repo MIT này) vào `~/.local/share/icons`:

```sh
git clone https://github.com/vinceliuice/Fluent-icon-theme.git
cd Fluent-icon-theme && ./install.sh
```

Lệnh trên cài cả `Fluent` và `Fluent-dark` (folder vàng chuẩn Windows 11).
Chưa cài thì GTK tự rơi về theme kế thừa (thường là Adwaita/hicolor).
Đổi theme khác (Colloid, Win11/Papirus...) trong
Settings → Appearance → BỘ ICON; lựa chọn được ghi vào
`gtk-icon-theme-name` trong `~/.config/gtk-{3,4}.0/settings.ini` và áp dụng
ngay. Icon shell built-in (97 glyph đơn sắc trong `libs/ui-kit/assets`)
là Microsoft Fluent System Icons (MIT), xem
`libs/ui-kit/assets/FLUENT-ICONS.md`.

## 4. Cấu hình greetd

File mẫu trong repository là `packaging/greetd/config.toml`:

```toml
[terminal]
vt = 1

[default_session]
command = "cage -s -- /usr/local/bin/babydra-greeter"
user = "greeter"
```

Ý nghĩa: greetd mở phiên mặc định trên VT1 bằng cage, trong đó chạy greeter
với tư cách user `greeter`. Khi xác thựcสำเร็จ, greeter gửi lệnh
`StartSession` với chương trình mặc định `BabyDraWM` (đổi bằng biến môi
trường `BABYDRADE_GREETER_SESSION` trên tiến trình greeter). greetd sau đó
khởi động `BabyDraWM` với tư cách user đã đăng nhập.

Đường dẫn binary trong cấu hình mẫu là minh họa. `07-services.sh` sẽ tìm
`babydra-greeter` đã cài và ghi đường dẫn tuyệt đối tương ứng khi tạo
`/etc/greetd/config.toml`.

## 5. Chạy thử thủ công từng phần

Không có chế độ cửa sổ chạy thử cho compositor. Các cách chạy thực tế:

| Mục đích | Cách làm |
|---|---|
| Chạy greeter để kiểm tra đăng nhập | Để greetd/cage khởi động như mục 4; đặt máy ở TTY chạy greetd và đăng nhập thử |
| Chạy compositor trực tiếp từ TTY | Từ console đăng nhập bằng user mục tiêu (không qua greeter), chạy `BabyDraWM`. Cần quyền libseat đối với thiết bị DRM/input |
| Chạy shell trong phiên đã có compositor | `BabyDraDE` là autostart mặc định của compositor. Chạy tay bằng lệnh `BabyDraDE` từ một terminal trong phiên |
| Mở Settings/file dialog/screenshot editor | `BabyDraWM --settings`, `BabyDraWM --filedialog-chooser ...` (xem tài liệu crate), hoặc các lối tắt/mục menu tương ứng trong shell; lệnh `xdg-open` đã cài cũng dẫn vào filedialog |
| Kiểm tra một thư viện riêng | `cargo test -p <crate>` tương ứng; không cần quyền thiết bị đối với `ime`, `common`, phần lõi của `animation` |

Biến môi trường đáng chú ý: `RUST_LOG` điều khiển mức log (mặc định `info`
ở compositor), `GREETD_SOCK` do greetd cấp cho greeter, `XDG_RUNTIME_DIR`
được compositor tự tạo thư mục dự phòng nếu thiếu.

## 6. Gỡ cài đặt và cập nhật

Cập nhật: chạy lại `./install.sh` từ thư mục gốc; binary cũ được ghi đè, cấu
hình người dùng trong `~/.babydra/` được giữ nguyên.

Gỡ thủ công: xóa ba binary đã cài (`BabyDraWM`, `BabyDraDE`,
`babydra-greeter`) khỏi các thư mục bin hệ thống và `~/.local/bin`, xóa liên
kết `window-manager`/`xdg-open` do script tạo, xóa `portals.conf` và
`labwc-portals.conf` do `08-portal.sh` tạo trong
`~/.config/xdg-desktop-portal/` và `/etc/xdg/xdg-desktop-portal/`, và khôi
phục cấu hình greetd trước đây từ `/etc/greetd/`. Dữ liệu cấu hình người dùng nằm hoàn toàn trong
`~/.babydra/`; xem [configuration.md](configuration.md).
