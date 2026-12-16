# libs/common — Hằng số, kiểu dùng chung và giao thức bus

`common` là crate nền của workspace. Nó không vẽ giao diện, không đọc phần
cứng và không quản lý cửa sổ; nó chỉ giữ những định nghĩa phải giống nhau ở
mọi tiến trình: hằng số hình ảnh/nhập liệu, enum nghiệp vụ dùng chung, định
nghĩa gói tin của bus IPC và nguyên tắc quản lý thread nền.

Crate này gần như không có trạng thái. Hầu hết module là tập hằng số `const`
hoặc kiểu dữ liệu thuần có thể kiểm thử mà không cần môi trường đồ họa.

## 1. Thông tin nhanh

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `libs/common/` |
| Phụ thuộc nội bộ | Không có crate nội bộ nào |
| Phụ thuộc ngoài | `libc`; `serde`/`serde_json` chỉ khi bật feature `serde` |
| Feature | `serde`: bật thêm module `protocol` và `shortcuts` (định nghĩa gói tin serialize được) |
| Nơi tiêu thụ chính | Mọi binary và các thư viện còn lại |

Ứng dụng thông thường không cần bật `serde`; khi cần giao tiếp qua bus hoặc
định nghĩa phím tắt dạng dữ liệu, bật feature (như `BabyDraWM` và `services`
đang làm).

## 2. Cây thư mục

```text
libs/common/
├── Cargo.toml
└── src/
    ├── lib.rs                 # Re-export constants/enums/filedialog;
    │                          #   protocol/shortcuts chỉ khi có feature serde
    ├── filedialog.rs          # Kiểu dữ liệu hộp thoại chọn file (dùng chung)
    ├── shortcuts.rs           # [serde] ShortcutTarget/Binding/Manifest
    ├── constants/             # Mọi hằng số dùng chung, gom theo chủ đề
    │   ├── mod.rs
    │   ├── greeter.rs         # Giới hạn và kích thước màn hình đăng nhập
    │   ├── input/
    │   │   ├── mod.rs
    │   │   ├── clipboard.rs   # MIME text, danh sách mime ưu tiên
    │   │   ├── input.rs       # Nút chuột, double-click, drag, swipe, vùng cạnh
    │   │   ├── keyboard.rs    # Mã phím cứng dùng trong bộ gõ/shortcut
    │   │   ├── launcher.rs    # Hình học panel launcher
    │   │   └── switcher.rs    # Hình học dock/switcher/stage preview
    │   ├── runtime/
    │   │   ├── mod.rs
    │   │   ├── application.rs # Application id, tên hiển thị, nhịp theo dõi keymap
    │   │   └── protocol.rs    # Phiên bản giao thức, timeout, topic, giới hạn tin
    │   ├── shell/
    │   │   ├── mod.rs
    │   │   ├── cava.rs        # Mặc định raw ASCII của visualizer CAVA (`CAVA_*`)
    │   │   ├── island.rs      # Kích thước capsule và độ ưu tiên Dynamic Island
    │   │   └── topbar.rs      # Namespace layer, chiều cao topbar, icon tray
    │   └── visual/
    │       ├── mod.rs
    │       ├── desktop.rs     # Lưới biểu tượng desktop, thời gian hiện hình nền
    │       ├── lock.rs        # Màn hình khóa: nhịp đồng hồ, blur, chuyển cảnh
    │       ├── rendering.rs   # Giới hạn blur passes/cache, kích thước con trỏ
    │       ├── screenshot.rs  # Toolbar chụp màn hình, nét vẽ, vùng bắt điểm
    │       ├── window.rs      # Bo góc, titlebar, viền, kích thước tối thiểu cửa sổ
    │       └── animation/
    │           ├── mod.rs
    │           ├── curves.rs      # Hằng số đường cong easing (back/bounce)
    │           ├── durations.rs   # Thời lượng chuẩn: fade, hover, cửa sổ, ...
    │           ├── effects/motion.rs
    │           ├── gpu.rs         # Ngưỡng epsilon, visualizer âm thanh, tick settled
    │           ├── lock_screen.rs # Tỉ lệ zoom/thang màn hình khóa
    │           ├── spring.rs      # SpringConfig và các preset lò xo dùng sẵn
    │           └── window/scale.rs
    ├── enums/                 # Enum nghiệp vụ dùng chung giữa các tiến trình
    │   ├── mod.rs
    │   ├── greeter.rs         # GreeterAuthStep: bước xác thực của greeter
    │   ├── animation/
    │   │   ├── mod.rs
    │   │   ├── easing.rs      # Easing (đường cong nội suy thời gian)
    │   │   ├── gpu_property.rs# GpuProperty: opacity/transform... để animation ghi
    │   │   └── transition.rs  # SlideDirection, VisibilityAfter
    │   ├── interaction/
    │   │   ├── mod.rs
    │   │   ├── action.rs      # Action điều khiển cửa sổ/hệ thống
    │   │   ├── dock.rs        # DockSide
    │   │   ├── gesture.rs     # SwipeDirection, WindowIntent
    │   │   ├── input.rs       # CaretUnit/Selection, TouchEdge cho vùng nhập
    │   │   └── keyboard.rs    # KeyboardAction
    │   └── system/
    │       ├── mod.rs
    │       ├── cava.rs        # CavaInputMethod: phương thức lấy âm thanh của CAVA
    │       ├── error.rs       # ApplicationError dùng bởi shell
    │       ├── island.rs      # Loại thông báo island, lệnh IPC riêng của island
    │       ├── lock.rs        # LockState, kết quả xác thực, lỗi khóa màn hình
    │       └── power.rs       # PowerAction và ánh xạ sang systemctl
    ├── protocol/              # [feature serde] Giao thức bus IPC
    │   ├── mod.rs             # Gom và re-export toàn bộ protocol
    │   ├── codec.rs           # Mã hoá/giải mã JSON theo dòng + bộ đệm dòng
    │   ├── envelope.rs        # Envelope, Message, Target, Kind, Control, lỗi bus
    │   ├── models.rs          # Request/Response/Event nghiệp vụ của phiên
    │   ├── socket.rs          # Địa chỉ abstract socket, kết nối, kiểm tra peer
    │   └── writer.rs          # Ghi frame có khóa, cấp MessageId tăng dần
    └── threading/             # Quản lý thread nền có đặt tên và dừng được
        ├── mod.rs
        ├── registry.rs        # WorkerRegistry: đăng ký, spawn, shutdown_all
        ├── stop.rs            # Kênh dừng (stop channel) cho worker hợp tác dừng
        ├── worker.rs          # spawn_named, WorkerHandle
        └── tests.rs
```

## 3. Mô tả từng phần

### 3.1 `constants/`

Tập trung mọi con số dùng lặp lại (kích thước, thời lượng, ngưỡng, giới hạn)
để các crate không định nghĩa trùng nhau. Việc thay một hằng số ở đây đổi
hành vi của mọi nơi dùng nó, nên hằng số mới nên đặt đúng nhóm chủ đề và có
tên mô tả đơn vị ở hậu tố khi cần (`_MS`, `_PX` ngầm hiểu theo ngữ cảnh
tên file).

Nhóm đáng chú ý:

- `constants/runtime/protocol.rs`: `PROTOCOL_VERSION`, `MAX_MESSAGE_BYTES`,
  `REQUEST_TIMEOUT`, `WRITE_TIMEOUT` và tên các topic retained
  (`bus/ready`/`bus/shutdown` qua `PEERS_TOPIC`, `CONFIG_RELOAD_TOPIC`,
  `IME_TOPIC`, `LOCK_TOPIC`). Đây là hợp đồng của bus IPC.
- `constants/visual/animation/spring.rs`: `SpringConfig` dùng chung cho
  motion lò xo kèm các preset `SMOOTH`, `BOUNCY`, `SNAPPY`, `GENTLE`,
  `WOBBLY`.
- `constants/visual/animation/durations.rs`: thời lượng chuẩn cho mở/đóng
  cửa sổ, fade, hover, điều hướng... `libs/animation` và cả hai binary đều
  đọc số từ đây thay vì viết số lẻ ở call site.
- `constants/input/clipboard.rs`: hàm `is_text_mime` và danh sách mime được
  ưu tiên khi đọc clipboard.

### 3.2 `enums/`

Enum ở đây là từ vựng chung để các tiến trình hiểu cùng một khái niệm mà
không cần truyền chuỗi tự do. Ví dụ `PowerAction::from_index` và
`systemctl_arg` nối thứ tự hiển thị trên giao diện với tên hành động của hệ
thống; `LockState`, `LockAuthenticationOutcome`, `LockError` dùng cho màn
hình khóa; `IslandIpcCommand` và các loại thông báo island
(`BatteryNotice`, `NetworkKind`, `WifiSignalLevel`, `RecordingMode`, ...)
dùng cho Dynamic Island trong shell; `WifiSignalLevel::from_percent`
chia phần trăm tín hiệu wifi thành ba tầng Low/Normal/High.

`GpuProperty` liệt kê các thuộc tính hình ảnh mà hệ thống animation ghi
(opacity, các thành phần transform, ...). Thêm thuộc tính mới ở đây, đồng bộ
với phía áp dụng trong `libs/animation` (adapter GTK) và compositor.

### 3.3 `protocol/`

Module này định nghĩa khuôn truyền dẫn của bus IPC (chi tiết luồng xem
[../architecture.md](../architecture.md#3-bus-ipc-giữa-compositor-và-shell)):

- `envelope.rs`: `Envelope` (version, id, source, target, kind, retained,
  ttl, payload), `Message` dạng đã giải mã một phần, `Target`
  (`Peer`/`Topic`/`Broadcast`/`Router`), `Kind`
  (Request/Response/Event/Error), `Control` (Hello/Welcome/Subscribe/
  Unsubscribe/PeerJoined/PeerLeft), `BusError`/`BusErrorCode`,
  các alias `MessageId`, `PeerId`, `PeerName`, `Topic` (đều là số/chuỗi nền).
- `models.rs`: payload nghiệp vụ `Request`, `Response`, `Event`,
  `ActiveWindowInfo`, `WindowAction`, `WindowTarget`, `PointerState`,
  `ProtocolError`. Đây là nơi phải sửa khi thêm một loại yêu cầu mới giữa
  shell và compositor.
- `socket.rs`: tạo địa chỉ abstract Unix socket, kết nối tới router và
  kiểm tra peer đúng quyền với cùng một binary (qua thông tin tiến trình).
- `codec.rs`: mỗi frame là một dòng JSON; `LineBuffer` gom dữ liệu đọc
  từng phần thành từng dòng hoàn chỉnh.
- `writer.rs`: `Writer` khóa ghi theo từng frame và cấp `MessageId` tăng
  dần, tránh xen kẽ nửa frame khi nhiều luồng cùng gửi.

### 3.4 `threading/`

Quy ước của dự án là không dùng `std::thread::spawn` trực tiếp ở code
nghiệp vụ. Thay vào đó, dùng module này để mọi thread nền đều có tên, được
đăng ký vào một registry chung và dừng được khi tiến trình kết thúc:

- `spawn_named` tạo thread có tên rõ để log/backtrace dễ truy vết.
- `stop_channel`/`StopSender`/`StopReceiver` cho worker tự kiểm tra tín hiệu
  dừng trong vòng lặp (`is_stopped`, `sleep_or_stop`) thay vì bị hủy đột ngột.
- `shutdown_all` được gọi ở điểm thoát của cả ba binary
  (`main.rs`/`lib.rs` của từng crate) để đóng mọi worker đã đăng ký.

### 3.5 `filedialog.rs` và `shortcuts.rs`

- `filedialog.rs`: kiểu dùng chung cho hộp thoại chọn file (`FileDialogMode`,
  `FileDialogOptions`, `FileDialogResult`, `FileFilter`,
  `QuickAccessPlace`) để cả shell, compositor (chế độ công cụ) và dịch vụ
  duyệt file trong `libs/services` dùng cùng một mô hình dữ liệu.
- `shortcuts.rs` (chỉ khi có `serde`): `ShortcutTarget`,
  `ShortcutBinding`, `ShortcutManifest` — mô hình phím tắt truyền qua bus
  và lưu trong `keymap.toml`.

## 4. Cách thức hoạt động

Crate này không có vòng lặp riêng. Nó là tập định nghĩa được các crate khác
tham chiếu lúc biên dịch. Hai ngoại lệ có hành vi:

1. Thread bị đăng ký qua `threading` sẽ sống tới khi được báo dừng hoặc tiến
   trình gọi `shutdown_all` lúc thoát.
2. Gói tin bus chạy qua codec/writer/reader của `libs/services`, nhưng khuôn
   dữ liệu và các hằng số giới hạn đều do crate này quyết định. Đổi
   `PROTOCOL_VERSION` hoặc cấu trúc `Envelope` là đổi hợp đồng giữa
   compositor và shell; hai phía phải cập nhật cùng lúc.

## 5. Phụ thuộc

- Nội bộ: không có.
- Ngoài: `libc` (hằng số/tiện ích hệ thống mức thấp), tùy chọn
  `serde`/`serde_json` cho module `protocol` và `shortcuts`.
- Được dùng bởi: mọi crate khác. Khi một hằng số/enum cần dùng ở hơn một
  tiến trình, đặt tại đây thay vì sao chép định nghĩa.

## 6. Điểm vào chính

Không có hàm khởi động. Người dùng crate này thực hiện
`use common::...` (ví dụ `common::constants::...`, `common::enums::...`,
khi bật feature `serde` thì `common::protocol::...`). Một hàm tiện ích nhỏ
là `default_true` dùng cho serde default ở một số model.
