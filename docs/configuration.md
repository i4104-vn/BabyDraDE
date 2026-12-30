# Cấu hình

BabyDraDE lưu cấu hình người dùng trong thư mục `~/.babydra/`. Mỗi nhóm chức
năng là một file TOML riêng. Khi sửa file, các tiến trình liên quan nạp lại
mà không cần khởi động lại phiên trong đa số trường hợp; thay đổi cấu hình
được phát lên bus để shell và compositor đồng bộ.

Lưu ý: `crates/BabyDraWM/resources/default.toml` là file mẫu minh
họa định dạng cũ/ngắn gọn của compositor, không phải file được chương trình đọc trực tiếp
khi chạy. Nguồn sự thật là các model trong `libs/services/src/config/models/`
và các đường dẫn trong `libs/services/src/config/settings/paths.rs`.

## 1. Vị trí các file

Thư mục gốc: `~/.babydra/` (lấy từ `$HOME`, dự phòng qua thư viện home của hệ
thống). Thư mục con `configs/` chứa các file theo nhóm:

| File | Nhóm mô hình | Nội dung chính |
|---|---|---|
| `~/.babydra/babydra.toml` | `BabyDraConfig` | Cấu hình tổng/session ở mức gốc, gồm mục `[lockscreen]` (hình nền, avatar và bật/tắt thanh CAVA của màn hình khóa) |
| `~/.babydra/configs/display.toml` | `DisplayConfig` | Màn hình theo từng output: hướng xoay (orientation) của từng màn hình, màn hình chính |
| `~/.babydra/configs/desktop.toml` | `DesktopConfig` | Bố cục biểu tượng desktop, mục menu chuột phải tùy chỉnh |
| `~/.babydra/configs/clipboard.toml` | `ClipboardConfig` | Lịch sử clipboard |
| `~/.babydra/configs/blur.toml` | `BlurConfig` | Làm mờ nền cửa sổ |
| `~/.babydra/configs/cursor.toml` | `CursorConfig` | Theme và kích thước con trỏ |
| `~/.babydra/configs/input.toml` | `GestureConfig`, `MouseConfig`, `TouchpadConfig` | Cử chỉ, chuột, touchpad |
| `~/.babydra/configs/keymap.toml` | `ShortcutManifest` | Phím tắt toàn hệ thống (xem mục 3) |
| file autostart trong `babydra.toml`/mục session | `AutostartConfig` | Lệnh chạy khi compositor khởi động; mặc định `["BabyDraDE"]` |
| `~/.babydra/last_user` | (file thường do greeter ghi) | Người dùng đăng nhập gần nhất, greeter dùng để điền sẵn |
| `~/.babydra/logs/window-manager.log` | — | Log của compositor |
| `~/.babydra/wallpaper/` | `WallpaperConfig` | Thư mục hình nền người dùng tự thêm |

Các đường dẫn trên được tập trung trong
`libs/services/src/config/settings/paths.rs`. Hàm `ensure_babydra_dirs` tạo
các thư mục cần thiết khi cần. Ngoài ra còn có khóa cũ `~/.babydra/keymap.toml`
được đọc dạng tương thích nếu file mới chưa tồn tại.

## 2. Nhóm cấu hình theo model

Định nghĩa model nằm trong `libs/services/src/config/models/` theo ba nhóm:

| Nhóm | Model | Điều khiển |
|---|---|---|
| `appearance/` | `BlurConfig` | Hiệu ứng blur cho cửa sổ thuộc danh sách ứng dụng đã cấu hình |
| | `CursorConfig` | Theme con trỏ, kích thước, điểm nóng (hotspot) |
| | `DesktopConfig` (+ `CustomContextItem`) | Bố cục desktop, mục menu chuột phải tùy chỉnh |
| | `DisplayConfig` (+ `DisplayMonitorSetting`, `MonitorOrientation`) | Hướng xoay từng màn hình; greeter dùng để áp dụng trước khi vẽ |
| | `WallpaperConfig` (`WallpaperMode`) | Hình nền desktop và màn hình khóa |
| `input/` | `GestureConfig` | Ngưỡng và hành vi cử chỉ cảm ứng/touchpad |
| | `MouseConfig` | Cuộn tự nhiên, tốc độ, giả lập nút giữa |
| | `TouchpadConfig` | Chạm để bấm, kéo bằng một ngón, khóa khi gõ, tốc độ, ánh xạ nút |
| `session/` | `AutostartConfig` | Danh sách lệnh autostart; tự chuyển các lệnh cũ `babydra-desktop`/`babydra-topbar`/`babydra-desktop-environment` thành `BabyDraDE` duy nhất một lần |
| | `BabyDraConfig` | Cấu hình gốc của phiên trong `babydra.toml`, gồm mục `[lockscreen]` |
| | `LockscreenConfig` | Avatar, hình nền khóa màn hình và `cava_enabled` (bật/tắt thanh CAVA, mặc định bật) trong mục `[lockscreen]` của `babydra.toml` |
| | `NotificationConfig` | Thông báo |
| `system/` | `ClipboardConfig` | Lịch sử clipboard |
| | `PowerConfig` | Nguồn/tiết kiệm năng lượng |

Khi một file TOML bị thiếu hoặc không đọc được, code thường dùng giá trị mặc
định của model (`Default`) thay vì dừng chương trình. Khi ghi, các section
không thuộc model đang sửa được giữ nguyên (`save_root_preserving_unknown`
trong store của `libs/services`).

## 3. Phím tắt

Phím tắt toàn hệ thống được khai báo trong `keymap.toml` và nạp bởi
`ShortcutService` của compositor (crate `BabyDraWM`), theo dõi thay đổi file
để nạp lại. File mẫu đóng gói trong crate là
`crates/BabyDraWM/resources/keymap.toml` với mục `[shortcuts]` trống để minh
họa định dạng; phím tắt mặc định trong thực tế do danh sách mặc định của
model/dịch vụ cung cấp khi file chưa có.

Về ý nghĩa, mỗi binding gồm tổ hợp phím (modifier + phím) và một lệnh
(`launch:<chương trình>`, thao tác cửa sổ, chuyển workspace,
`system:quit`, ...). Shell cũng có thể đăng ký phím tắt tạm thời qua bus
(`ShortcutRegister`/`ShortcutUnregister` theo `owner`), ví dụ khi một panel
đang mở cần phím tắt riêng; compositor gỡ các binding này khi owner ngắt
kết nối.

## 4. Cấu hình mẫu của compositor

`crates/BabyDraWM/resources/default.toml` cho thấy hình dạng phím tắt và màu sắc ở một thời điểm
khai báo cũ: terminal mặc định, launcher, viền/titlebar, và các binding
`Super+Return`, `Super+Q`, `Super+F/M/H`, `Super+Tab`, `Super+1..4`,
`Super+D`, `Super+Shift+Q`,... Đừng chép file này nguyên văn vào
`~/.babydra/` kỳ vọng nó có hiệu lực toàn bộ; hãy sửa đúng file theo nhóm ở
mục 1, hoặc dùng ứng dụng Settings trong shell (mở bằng `BabyDraWM
--settings`) để thay đổi có kiểm tra.

## 5. Cấu hình bộ gõ

Bộ gõ nằm trong compositor (`libs/ime`). Ngôn ngữ, phương pháp gõ và bảng mã
đầu ra đang dùng được đổi qua shell/topbar hoặc qua bus
(`ImeSetLanguage`, `ImeSetMethod`, `ImeSetCharset`); compositor phát lại
`ImeStateChanged` dạng retained để các lần mở shell sau vẫn thấy trạng thái
hiện tại. Tiếng Anh không qua bước biến đổi nào. Chi tiết phương pháp và
bảng mã xem [libs/ime.md](libs/ime.md).

## 6. Theme và ngôn ngữ giao diện

- Theme GTK sáng/tối của hệ thống được `libs/services` đọc từ
  `settings.ini` của GTK4 và bộ CSS của theme đang chọn; `libs/ui-kit` nạp
  stylesheet riêng của dự án theo chế độ đó. Script cài đặt
  `02-gtk-theme.sh` đồng bộ sẵn ở bước cài.
- Ngôn ngữ giao diện (locale) do `libs/services` quản lý: cấu hình được lưu
  theo người dùng, `trans` tra chuỗi theo namespace (common, desktop,
  launcher, settings, greeter, ...). Xem
  [libs/services.md](libs/services.md#36-giao-diện-ui).
- Con trỏ chuột dùng theme đọc được từ cấu hình hệ thống; kích thước có thể
  ghi đè trong `cursor.toml`.

## 7. Cách sửa cấu hình an toàn

1. Đóng ứng dụng Settings nếu đang mở để tránh ghi đè lẫn nhau.
2. Sao chép file sắp sửa sang tên `.bak` cùng thư mục.
3. Sửa theo đúng tên trường của model tương ứng; TOML sai định dạng sẽ khiến
   nhóm đó quay về mặc định ở lần nạp kế tiếp.
4. Quan sát log (`~/.babydra/logs/window-manager.log` đối với compositor) nếu
   thay đổi không có tác dụng sau vài giây.
5. Xóa file tùy chọn để quay về mặc định là cách khôi phục đơn giản nhất cho
   từng nhóm.
