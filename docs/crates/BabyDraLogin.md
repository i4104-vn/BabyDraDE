# crates/BabyDraLogin — Màn hình đăng nhập (babydra-greeter)

`BabyDraLogin` tạo ra file thực thi `babydra-greeter`: màn hình đăng nhập
chạy dưới greetd trước khi người dùng vào phiên. Greeter chạy trong một
Wayland compositor tạm do cage cung cấp, xác thực tài khoản qua giao thức
greetd, rồi yêu cầu greetd khởi động compositor chính `BabyDraWM`.

Greeter không phải một phần của compositor chính và không kết nối bus IPC
của phiên. Nó chỉ tồn tại từ lúc greetd mở phiên mặc định tới khi đăng nhập
thành công (hoặc bị đóng), và nhận cấu hình hiển thị/avatar của người dùng
từ thư mục nhà tương ứng.

## 1. Thông tin nhanh

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `crates/BabyDraLogin/` |
| File thực thi | `babydra-greeter` (binary duy nhất, không có thư viện công khai) |
| App id GTK | `org.babydrade.greeter` |
| Phụ thuộc nội bộ | `libs/common`, `libs/services`, `libs/ui-kit` |
| Phụ thuộc ngoài chính | `gtk4`, `gtk4-layer-shell`, `greetd_ipc 0.10`, `wayland-client`/`wayland-protocols-wlr` (kiểm tra/hiển thị layer), `serde_json`, `chrono` |
| Điều kiện chạy đúng | Biến môi trường `GREETD_SOCK` do greetd cấp; thiếu biến này greeter vẫn mở nhưng đăng nhập sẽ lỗi |

## 2. Vai trò trong hệ thống

```text
greetd (tty1, user greeter)
   -> cage -s -- babydra-greeter
        hiển thị màn hình đăng nhập (layer-shell)
        thu tên/mật khẩu, gửi qua GREETD_SOCK
        greetd xác thực bằng PAM phía greetd
   -> thành công: greetd nhận StartSession("BabyDraWM")
   -> greetd khởi động BabyDraWM với tư cách phiên của người dùng
   greeter kết thúc, cage đóng compositor tạm
```

Ý nghĩa của tách greeter thành tiến trình riêng: mã giao diện đăng nhập và
mật khẩu không nằm trong compositor chính, compositor không cần chạy với
quyền/tuổi thọ của greeter, và greetd có thể thay greeter khác mà không đổi
compositor.

## 3. Cây thư mục

```text
crates/BabyDraLogin/
├── resources/              Tài nguyên của greeter
│   └── greeter.css         CSS riêng cho màn hình đăng nhập
├── Cargo.toml              Định nghĩa crate greeter và các phụ thuộc
└── src/
    ├── orientation/        Đặt hướng màn hình trước khi dựng giao diện
    │   ├── apply.rs        Áp hướng màn hình đã chọn lên các output
    │   ├── auto.rs         Tự động xoay màn hình theo cảm biến khi đọc được cảm biến
    │   ├── config.rs       Đọc hướng màn hình đã cấu hình của người dùng
    │   ├── mod.rs          Khai báo các module con: apply, auto, config, outputs, tests
    │   ├── outputs.rs      Liệt kê các output Wayland của phiên tạm thời và lắng nghe thay đổi của chúng
    │   └── tests.rs        Kiểm thử việc đổi hướng của output
    ├── ui/                 Giao diện GTK của màn hình đăng nhập
    │   ├── application/    Dựng cửa sổ greeter và nối hành vi cho giao diện
    │   │   ├── handler.rs  Nối đồng hồ, chuyển từ màn hình chào sang form đăng nhập, nút nguồn và luồng đăng nhập
    │   │   ├── mod.rs      Khai báo các module con: handler, render
    │   │   └── render.rs   Dựng cửa sổ layer-shell toàn màn hình, hình nền theo người dùng và đặt tên `GreeterWidgets` cho các widget đã dựng
    │   ├── widgets/        Các widget của màn hình đăng nhập
    │   │   ├── avatar.rs   Ảnh đại diện của người dùng, xén tròn
    │   │   ├── login.rs    Form đăng nhập: danh sách người dùng hệ thống để chọn, ô nhập mật khẩu và dòng hiển thị lỗi
    │   │   ├── mod.rs      Khai báo các module con: avatar, login, splash, top_bar
    │   │   ├── splash.rs   Màn hình chào ngắn hiển thị trước khi form đăng nhập sẵn sàng
    │   │   └── top_bar.rs  Thanh trên: đồng hồ, ngày tháng và nút nguồn
    │   └── mod.rs          Khai báo các module con: application, widgets
    ├── auth.rs             Giao tiếp với greetd qua socket: `CreateSession`, trả lời các bước xác thực, `StartSession` và `CancelSession`
    ├── config.rs           Người dùng đăng nhập lần cuối, đường dẫn cấu hình, hình nền khóa và avatar theo từng người dùng
    └── main.rs             Điểm vào: khởi tạo log, cảnh báo khi thiếu `GREETD_SOCK`, tạo GTK Application rồi dựng giao diện
```

## 4. Mô tả từng phần

### 4.1 Điểm vào (`main.rs`)

Khởi tạo tracing theo `RUST_LOG` (mặc định `info`); nếu `GREETD_SOCK` chưa
đặt, ghi cảnh báo vì đăng nhập sẽ không thực hiện được cho tới khi chạy dưới
greetd. Trên `activate`, thứ tự là: áp hướng màn hình (`orientation::apply()`),
dựng giao diện (`build_greeter_ui`), gắn handler, rồi mới `present()` cửa sổ.
Thứ tự này tránh việc cửa sổ xuất hiện với hướng xoay sai trong khoảnh khắc
đầu. Cuối chương trình, `common::threading::shutdown_all()` dừng các worker
đã đăng ký.

### 4.2 Xác thực (`auth.rs`)

Đây là phần lõi nghiệp vụ của crate. Giao tiếp với greetd là socket Unix
tại đường dẫn trong `GREETD_SOCK`, đóng khung bằng độ dài 4 byte native phía
trước payload JSON, giới hạn kích thước phản hồi theo hằng số trong
`common::constants::greeter` (`GREETER_MAX_RESPONSE_BYTES`).

Luồng đăng nhập (`do_login`):

1. Kết nối socket; nếu biến `GREETD_SOCK` thiếu thì trả lỗi rõ ràng.
2. Gửi `CancelSession` để dọn phiên xác thực cũ còn treo từ lần bấm trước.
3. Gửi `CreateSession{ username }`.
4. Vòng lặp từng bước theo `GreeterAuthStep`:
   - `Ready` (greetd trả `Success`): chuyển sang bắt đầu phiên.
   - `Answer` (thông điệp loại Visible/Secret): gửi mật khẩu vừa nhập bằng
     `PostAuthMessageResponse{ response: Some(password) }`.
   - `Acknowledge` (Info/Error): xác nhận bằng `response: None`.
   - `Failed`: dừng và trả lỗi kèm giai đoạn (CreateSession/Authentication)
     và mô tả của greetd để hiển thị.
   Số bước bị giới hạn bởi `GREETER_MAX_AUTH_STEPS`; quá giới hạn coi như
   greetd lặp prompts bất thường và hủy.
5. Khi sẵn sàng, gửi `StartSession` với lệnh phiên suy ra từ biến môi trường
   `BABYDRADE_GREETER_SESSION`, mặc định là `BabyDraWM`. Lệnh được tách
   theo khoảng trắng thành mảng đối số (đã có test).
6. Nếu bất kỳ bước nào trước `StartSession` thất bại, gửi lại `CancelSession`
   để greetd không giữ phiên xác thực treo.

Hàm phụ `auth_step()` tách việc ánh xạ phản hồi của greetd thành bước xử lý,
nhờ vậy test trong `auth.rs` phủ đủ các loại thông điệp mà không cần socket.

### 4.3 Cấu hình theo người dùng (`config.rs`)

Greeter chạy với tư cách user hệ thống `greeter`, không có nhà riêng của
người sắp đăng nhập. Việc đọc cấu hình của người đó đi qua ba bước:

- Tên người dùng lần cuối được đọc/ghi ở file `last_user` trong thư mục
  `.babydra` của chính tiến trình greeter (thư mục nhà của user `greeter`
  mà greetd dùng khi chạy greeter, tức `/var/lib/greetd` theo cấu hình đóng
  gói hiện tại). File này chỉ dùng để điền sẵn ô tên ở lần mở greeter sau.
  Giá trị được cắt khoảng trắng và bỏ qua nếu rỗng; ghi thành công thì lần
  đăng nhập sau không cần gõ lại tên.
- Để tìm nhà của người dùng, đọc `/etc/passwd` (`GREETER_PASSWD_PATH`) sau
  khi kiểm tra tên hợp lệ (`valid_username`); đăng nhập bằng tên có ký tự
  lạ bị từ chối ở tầng đọc cấu hình.
- Từ thư mục nhà đó, suy ra đường dẫn cấu hình hiển thị
  (`display.toml`), cấu hình khóa màn hình (mục `[lockscreen]` trong
  `babydra.toml`) và avatar
  bằng các hàm trong `libs/services`. Hình nền khóa ưu tiên trường
  `background` của cấu hình khóa, nếu thiếu thì dùng hình nền desktop.

### 4.4 Hướng màn hình (`orientation/`)

Trước khi vẽ, greeter phải đặt các output về đúng hướng người dùng đã lưu,
kẻo màn hình bị xoay sai lúc mới mở:

- `outputs.rs` liệt kê output Wayland của phiên tạm hiện tại.
- `config.rs` đọc hướng đã cấu hình của người dùng (`DisplayConfig`).
- `auto.rs` lấy hướng tự động từ cảm biến khi có cảm biến khả dụng.
- `apply.rs` áp kết quả lên output qua giao thức liên quan; `tests.rs` phủ
  phần chọn hướng thuần không cần thiết bị.

### 4.5 Giao diện (`ui/`)

- `application/render.rs`: dựng cửa sổ layer-shell toàn màn hình, gồm thanh
  trên, khu vực giữa (avatar, tên người dùng, form đăng nhập hoặc splash mở
  đầu) và các chỉ báo dưới cùng. Dùng stylesheet của `ui-kit` cộng
  `resources/greeter.css`.
- `application/handler.rs`: gắn hành vi — `Enter` gửi form, chuyển focus
  giữa trường tên và mật khẩu, khóa nút trong lúc đang xác thực, hiển thị
  lỗi trả về từ `auth.rs` ngay trên form, lưu `last_user` khi thành công.
  Việc gọi `do_login` chạy ở luồng phụ trợ của GTK để cửa sổ
  không đơ trong lúc chờ greetd; kết quả được đưa về luồng giao diện trước
  khi cập nhật widget.
- `widgets/avatar.rs`: hiển thị avatar xén tròn; thiếu avatar thì hiện chữ
  cái đầu hoặc icon dự phòng của ui-kit.
- `widgets/login.rs`: bố cục form đăng nhập (trường tên, trường mật khẩu ẩn
  ký tự, dòng trạng thái).
- `widgets/splash.rs`: lớp mở đầu ngắn gọn hiển thị trước khi form sẵn sàng,
  tránh cảm giác cửa sổ trống lúc khởi động.
- `widgets/top_bar.rs`: đồng hồ và ngày tháng, có thể kèm chỉ báo nguồn/phiên
  ở mức tối thiểu.

## 5. Cách thức hoạt động

```text
greetd -> cage -> babydra-greeter main
  -> orientation::apply (đọc cấu hình hướng theo last_user/cảm biến)
  -> build_greeter_ui + setup_handlers -> window.present()
  -> người dùng nhập -> handler gọi do_login ở luồng phụ trợ
       -> CancelSession -> CreateSession -> trả lời từng bước
       -> StartSession(BabyDraWM)  (mặc định)
  -> handler nhận kết quả ở luồng giao diện
       thành công: greetd chuyển phiên, tiến trình greeter kết thúc theo vòng đời cage
       thất bại: hiện lỗi nguyên văn của greetd, giữ form để thử lại
```

Một lần xác thực thất bại không làm greeter thoát; người dùng sửa mật khẩu
và thử lại được. Phiên xác thực treo ở phía greetd luôn được hủy trước mỗi
lần thử mới và khi lần thử hiện tại lỗi.

## 6. Phụ thuộc và liên hệ

- Nội bộ: `common` (hằng số greeter, enum bước xác thực, threading),
  `services` (cấu hình của người dùng sắp đăng nhập, theme/i18n tối thiểu),
  `ui-kit` (widget, icon, layer-shell helper).
- Ngoài: giao thức greetd qua `greetd_ipc`, GTK4 layer-shell, client
  Wayland tối thiểu để liệt kê output.
- Không phụ thuộc `BabyDraWM`/`BabyDraDE` làm thư viện; liên hệ duy nhất là
  chuỗi khởi động qua greetd và tên lệnh phiên mặc định.

## 7. Kiểm thử

Test hiện có phủ ánh xạ bước xác thực (`auth_step`), mặc định lệnh phiên
và tách đối số lệnh từ biến cấu hình. Phần giao diện cần môi trường GTK và
greetd thật để kiểm thử đầu-cuối. Chạy `cargo test -p babydra-greeter`.
