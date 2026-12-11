# Kiến trúc tổng thể

Tài liệu này mô tả cách các tiến trình và crate phối hợp khi hệ thống đang
chạy. File riêng của từng crate mô tả cấu trúc nội bộ của crate đó; ở đây chỉ
tập trung vào ranh giới giữa các crate.

## 1. Mô hình tiến trình

| Tiến trình | Chạy khi nào | Quyền/truy cập | Ngừng khi |
|---|---|---|---|
| `greetd` | Từ lúc khởi động hệ thống, trên tty1 | Hệ thống (root daemon) | Tắt máy |
| `cage + babydra-greeter` | Trước đăng nhập | User `greeter`, compositor tạm của cage | Đăng nhập thành công (greetd chuyển sang phiên người dùng) |
| `BabyDraWM` | Sau đăng nhập, là phiên chính | Người dùng đăng nhập; quyền thiết bị qua libseat (DRM, libinput) | Đăng xuất hoặc tắt compositor |
| `BabyDraDE` | Được `BabyDraWM` khởi chạy theo autostart (mặc định) | Người dùng đăng nhập; client Wayland thường | `BabyDraWM` tắt hoặc tiến trình bị đóng riêng |
| Ứng dụng người dùng | Người dùng mở | Client Wayland của `BabyDraWM` | Đóng cửa sổ/chương trình |

Điểm quan trọng: chỉ `BabyDraWM` nắm quyền phần cứng hiển thị và bàn
phím/chuột. `BabyDraDE` và ứng dụng thường đều là client Wayland; chúng không
đọc trực tiếp `/dev/dri` hay thiết bị nhập.

Ngoài phiên chính, cùng một file thực thi `BabyDraWM` còn có các chế độ công
cụ một lần (`--settings`, `--filedialog-chooser`, `--screenshot-editor`).
Các chế độ này mở cửa sổ GTK trong phiên Wayland hiện có rồi thoát; chúng
không mở compositor mới. Xem
[crates/BabyDraWM.md](crates/BabyDraWM.md#7-các-chế-độ-chạy).

## 2. Luồng khởi động chi tiết

```text
greetd (tty1)
  -> cage -s -- babydra-greeter
       greeter đọc cấu hình của người dùng lần cuối (last_user),
       avatar/hình nền khóa nếu có, áp dụng hướng màn hình đã lưu
       người dùng nhập mật khẩu -> greeter gọi greetd qua GREETD_SOCK:
           CancelSession (dọn phiên cũ nếu còn)
           CreateSession -> trả lời các bước xác thực -> StartSession("BabyDraWM")
  -> greetd khởi động BabyDraWM với tư cách phiên của người dùng

BabyDraWM:
  1. Khởi tạo tracing (log ra stdout và ~/.babydra/logs/window-manager.log).
  2. Kiểm tra tham số dòng lệnh: nếu là chế độ công cụ thì chạy công cụ rồi thoát.
  3. Đảm bảo XDG_RUNTIME_DIR tồn tại (tự tạo thư mục dự phòng nếu thiếu).
  4. Dựng trạng thái: ShortcutService (đọc keymap.toml, theo dõi file),
     EventLoop calloop, Display Smithay, router bus IPC.
  5. Bật môi trường cho ứng dụng con (WAYLAND_DISPLAY, GDK_BACKEND,
     QT_QPA_PLATFORM, MOZ_ENABLE_WAYLAND, ...; xóa các biến IM-module ngoài
     vì bộ gõ nằm trong compositor).
  6. Khởi tạo backend udev/DRM qua libseat: liệt kê GPU/output/thiết bị nhập,
     dựng renderer Glow. Nếu không lấy được quyền thiết bị, compositor dừng.
  7. Xuất Wayland socket, gửi sự kiện CompositorReady lên bus,
     bật tự động xoay màn hình theo cảm biến (auto_rotate).
  8. Chạy autostart mặc định ["BabyDraDE"] bằng ProcessLauncher.
  9. Vào vòng lặp calloop: nhận sự kiện Wayland/input/DRM/IPC và render.

BabyDraDE:
  1. Song song với compositor, không chặn khởi động của compositor.
  2. Khởi tạo theme GTK, tạo các cổng dữ liệu hệ thống (đọc trực tiếp qua
     services hoặc qua bus tùy loại dữ liệu).
  3. Gắn desktop và topbar lên app GTK; nạp trước hình nền màn hình khóa.
  4. Kết nối bus IPC; mỗi 50 ms rút các sự kiện đến (ConfigReloaded,
     LockScreen, ImeStateChanged) và xử lý trên luồng giao diện GTK.
```

Nếu `BabyDraDE` khởi động trước compositor hoặc bus chưa sẵn sàng, nó vẫn vẽ
được shell cơ bản và nhận dữ liệu muộn hơn qua các chủ đề retained của bus
(xem mục 3). Thiết kế này tránh phụ thuộc cứng vào thứ tự khởi động.

## 3. Bus IPC giữa compositor và shell

Bus là kênh liên tiến trình có kiểu, chạy trên abstract Unix socket (không
phải file trên đĩa). Định nghĩa gói tin nằm trong `libs/common/src/protocol/`
và được `libs/services` bọc lại thành client `Bus` tiện dùng. Router nằm trong
`BabyDraWM` (`adapters/inbound/ipc/` và phía host ở
`adapters/inbound/compositor/app/bus/`).

### 3.1 Khái niệm chính

| Khái niệm | Ý nghĩa |
|---|---|
| Peer | Một tiến trình đã kết nối, có tên, ví dụ shell đăng ký khi khởi động |
| `Envelope` | Khung truyền dẫn: phiên bản giao thức, `id`, nguồn, đích, loại (Request/Response/Event/Error), cờ retained, TTL, payload JSON |
| `MessageId` | Số định danh mỗi tin; phản hồi mang cùng id với yêu cầu để đối chiếu |
| Topic | Kênh phát theo chủ đề, ví dụ cấu hình đã nạp lại, trạng thái bộ gõ, khóa màn hình |
| Retained | Router giữ lại tin mới nhất của chủ đề một thời gian; peer kết nối sau sẽ nhận ngay trạng thái hiện tại thay vì phải chờ sự kiện tiếp theo |
| Control | Tin điều khiển kết nối: Hello/Welcome, Subscribe/Unsubscribe, PeerJoined/PeerLeft |

### 3.2 Cách một yêu cầu đi qua bus

```text
BabyDraDE (client Bus trong libs/services)
  -> Request { ImeSetMethod { method: "telex" } } kèm MessageId mới
  -> router trong BabyDraWM chuyển cho bridge của compositor
  -> compositor đổi bộ gõ, xóa preedit đang treo
  -> Response::Ok { request_id } trả về đúng MessageId
  -> compositor phát Event::ImeStateChanged lên topic IME (retained)
  -> BabyDraDE nhận event, cập nhật chỉ báo trên topbar/Dynamic Island
```

Các loại `Request`/`Response`/`Event` chính được định nghĩa trong
`libs/common/src/protocol/models.rs`: thao tác cửa sổ (đóng, thu nhỏ, phóng
to, toàn màn hình), con trỏ, đăng ký/gỡ phím tắt, chạy lệnh, đổi ngôn ngữ/
phương pháp/bảng mã bộ gõ, chuyển trạng thái khóa màn hình, ping. Phản hồi
gồm `Ok`, `Shortcuts`, `ActiveWindow`, `Error` kèm `request_id` tương ứng.

### 3.3 Giới hạn thực tế

- Payload là JSON một dòng trên socket; tin quá lớn bị từ chối theo hằng số
  `MAX_MESSAGE_BYTES` trong `libs/common/src/constants/runtime/protocol.rs`.
- Yêu cầu có thời gian chờ (`REQUEST_TIMEOUT`); hết thời gian, client nhận
  `Incoming::Timeout` thay vì treo vô hạn.
- Bus chỉ dùng trong một phiên đăng nhập của một người dùng. Không dùng nó
  như dịch vụ hệ thống cho tiến trình khác người dùng.

## 4. Đường dữ liệu hiển thị và nhập liệu

```text
Phần cứng (GPU, màn hình, bàn phím/chuột/cảm ứng)
  |  udev/DRM/libinput qua libseat
  v
BabyDraWM platform (udev) -> vòng lặp calloop
  |  Nhận Wayland buffer từ client, hit-test, focus, gesture, phím tắt
  v
modules/render + modules/window + overlays
  |  Dựng frame: cửa sổ -> layer-shell (topbar/desktop/lock) -> overlay
  |  (launcher, switcher, chụp màn hình) -> blur hậu kỳ nếu bật
  v
Glow renderer -> DRM scanout (hoặc buffer fallback)

Nhập liệu:
  thiết bị -> modules/input (keyboard/pointer/touch/touchpad)
           -> nếu phím thuộc bộ gõ: libs/ime xử lý, trả preedit/commit
              qua text-input v3 cho client đang focus; phím không thuộc
              vùng soạn được chuyển tiếp nguyên trạng cho client
           -> nếu thuộc phím tắt: application::shortcuts xử lý trong compositor
           -> còn lại: chuyển sự kiện tới cửa sổ đang focus, kể cả kéo/thả,
              cử chỉ cạnh màn hình, xoay màn hình tự động
```

Bộ gõ nằm trong compositor vì quyết định chuyển tiếp phím phải xảy ra trước
cửa sổ nhận phím. Hệ quả: ứng dụng chỉ cần hỗ trợ `text-input` v3 để nhận
preedit; ứng dụng không hỗ trợ sẽ nhận commit/text thông thường như các
compositor khác.

Shell (`BabyDraDE`) nằm trên cùng một đường hiển thị dưới dạng layer-shell
surface. Nó vẽ topbar/desktop bằng GTK, còn compositor chỉ chịu trách nhiệm
đặt nó lên màn hình, tính vùng độc quyền (exclusive zone) và chuyển tiếp
nhập liệu theo hit-test.

## 5. Quan hệ phụ thuộc giữa các crate

```text
                crates/BabyDraWM (binary)
                ^          ^          ^
                |          |          |
          libs/ime    lib/common  libs/animation (gtk)
                |          ^          ^
                +----------+----------+
                           |
                      libs/services --- libs/common
                           |
                      libs/ui-kit ----- libs/animation, libs/services, libs/common

crates/BabyDraDE (binary) -> common, services, ui-kit, animation(gtk)
crates/BabyDraLogin (binary babydra-greeter) -> common, services, ui-kit
```

Bảng đọc theo chiều "crate nào được dùng bởi ai":

| Crate | Được dùng bởi | Không phụ thuộc vào |
|---|---|---|
| `libs/common` | Mọi crate còn lại (trực tiếp hoặc gián tiếp) | Không phụ thuộc crate nội bộ nào; chỉ `serde`/`serde_json` tùy chọn và `libc` |
| `libs/ime` | `BabyDraWM` | Không phụ thuộc GTK/Smithay; chỉ `bamboo-core`. Kiểm thử được không cần màn hình |
| `libs/animation` | `BabyDraWM`, `BabyDraDE`, `ui-kit` | Chỉ phụ thuộc `common`; phần GTK là feature tùy chọn `gtk` |
| `libs/services` | `BabyDraWM`, `BabyDraDE`, `BabyDraLogin`, `ui-kit` | Không phụ thuộc ba binary; phụ thuộc `common` |
| `libs/ui-kit` | `BabyDraDE`, `BabyDraWM` (công cụ GTK), `BabyDraLogin` | Phụ thuộc `animation`, `services`, `common` |
| `crates/BabyDraWM` | Đầu ra là file thực thi | Không được binary nào khác import làm thư viện |
| `crates/BabyDraDE` | Đầu ra là file thực thi | Không được import bởi compositor; giao tiếp qua bus |
| `crates/BabyDraLogin` | Đầu ra là file thực thi greeter | Chỉ gọi greetd; không gọi compositor |

Quy tắc ngăn phụ thuộc ngược: thư viện không bao giờ import binary, và
`domain`/`application` trong từng crate không import framework của adapter
(GTK, Smithay, socket). Ranh giới này được giữ bằng cấu trúc thư mục hơn là
bằng kiểm tra tự động toàn cục, nên khi thêm code cần giữ đúng tầng.

## 6. Hai loại vòng lặp sự kiện

| Tiến trình | Vòng lặp chính | Luồng phụ trợ điển hình |
|---|---|---|
| `BabyDraWM` | calloop (Smithay) trên luồng compositor | Reader của bus IPC, watcher file keymap, worker cảm biến xoay màn hình, kênh clipboard |
| `BabyDraDE` | GTK main loop (GLib) | Reader của bus IPC, polling dịch vụ hệ thống (media, pin, nhiệt độ), `glib::timeout` rút sự kiện bus và cập nhật giao diện |
| `babydra-greeter` | GTK main loop | Đọc/ghi socket greetd đồng bộ theo từng bước xác thực khi người dùng bấm đăng nhập |

Nguyên tắc dùng chung: thread nền chỉ chuyển dữ liệu thô về luồng giao diện
thông qua hàng đợi/channel hoặc polling có chu kỳ; việc vẽ và quyết định giao
diện luôn ở luồng giao diện. Quản lý đăng ký/dừng thread nền nằm trong
`libs/common/src/threading/` để tiến trình tắt sạch khi kết thúc.

## 7. Xử lý lỗi và ghi log

- Compositor ghi log ra stdout và file
  `~/.babydra/logs/window-manager.log`; mức độ điều khiển bằng biến môi
  trường `RUST_LOG` (mặc định `info`).
- Lỗi cấu hình (file TOML hỏng, trường sai kiểu) thường được thay bằng giá
  trị mặc định của model tương ứng và tiếp tục chạy, thay vì dừng phiên.
  Một số lỗi nghiêm trọng hơn (không lấy được thiết bị DRM, không tạo được
  Wayland socket) khiến compositor dừng ngay.
- Lỗi bus được chuẩn hóa thành `BusErrorCode` (tên đã bị chiếm, peer không
  có sẵn, quá thời gian chờ, payload không hợp lệ, đích không hợp lệ, tin
  quá lớn, mất kết nối) để client xử lý thống nhất.
- Greeter báo lỗi xác thực nguyên văn từ greetd trên màn hình đăng nhập;
  không tự suy diễn mật khẩu hay tài khoản.

## 8. Những điểm cần biết khi đọc code

1. `BabyDraWM` là crate lớn nhất và chứa gần như toàn bộ logic compositor;
   `BabyDraDE` là crate shell lớn thứ hai. Đừng tìm logic cửa sổ trong
   `BabyDraDE` — nó chỉ hiển thị trạng thái do compositor và hệ thống đưa ra.
2. Nhiều thư mục có hậu tố `models/`, `handler.rs`, `render.rs`: đó là quy
   ước tách model thuần, xử lý sự kiện và vẽ giao diện trong cùng một tính
   năng. File `mod.rs` thường chỉ khai báo module và re-export.
3. Tên riêng cần phân biệt: `BabyDraWM` là compositor, `BabyDraDE` là shell,
   `babydra-greeter` là màn hình đăng nhập, `babydra-launcher` trong cấu hình
   mẫu là tên lệnh launcher cũ/mẫu chứ không phải binary do workspace này
   xuất bản ở mặc định.
4. Animation có hai nơi quyết định: tốc độ/easing nằm trong
   `libs/animation` và `libs/common`, còn preset riêng cho từng ứng dụng nằm
   trong `domain/motion.rs` của crate đó. Xem
   [libs/animation.md](libs/animation.md).
