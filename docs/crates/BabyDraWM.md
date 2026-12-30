# crates/BabyDraWM — Compositor và window manager

`BabyDraWM` là tiến trình trung tâm của BabyDraDE: một Wayland compositor
viết trên Smithay, chạy trực tiếp trên TTY bằng backend udev/DRM qua libseat.
Nó nhận buffer của cửa sổ ứng dụng, quyết định cửa sổ nào ở đâu, nhận bàn
phím/chuột/cảm ứng từ phần cứng, chạy bộ gõ tiếng Việt trong cùng tiến
trình, vẽ toàn bộ nội dung lên màn hình, và làm máy chủ (router) của bus IPC
nội bộ. File thực thi do crate xuất bản là `BabyDraWM`; thư viện đi kèm là
`babydra_wm`.

Cùng một file thực thi còn có các chế độ công cụ chạy một lần không mở
compositor (Settings, hộp thoại chọn file, trình sửa ảnh chụp). Các công cụ
này là cửa sổ GTK trong phiên Wayland sẵn có, là lý do crate chứa cả code
Smithay lẫn code GTK.

Crate cũng theo Hexagonal Architecture: `domain/` và `application/` giữ quy
tắc thuần và use case, `adapters/inbound/` chứa runtime compositor và các
công cụ, `adapters/outbound/` là phần gọi ra cấu hình/file/tiến trình,
`bootstrap/` là composition root duy nhất.

## 1. Thông tin nhanh

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `crates/BabyDraWM/` |
| File thực thi & thư viện | Binary `BabyDraWM`, thư viện `babydra_wm` |
| Phụ thuộc nội bộ | `libs/common` (feature `serde`), `libs/services`, `libs/ime`, `libs/animation` (feature `gtk`), `libs/ui-kit` |
| Phụ thuộc ngoài chính | `smithay 0.7` (wayland_frontend, desktop, renderer_glow, backend_session_libseat, backend_udev/drm/gbm/egl/libinput), `glow`, `serde`, `toml`, `gtk4`/`gtk4-layer-shell` (công cụ), `cairo-rs` |
| Kích thước | 389 file `.rs` trong `src/`: lớn nhất workspace |
| Điểm vào | `main.rs` -> `babydra_wm::run()` trong `lib.rs` -> `bootstrap::run()` |

## 2. Vị trí trong hệ thống

```text
Ứng dụng Wayland (terminal, browser, ...)          Bàn phím/chuột/cảm ứng, GPU, màn hình
        |                                                      |
        v  Wayland                                            v libinput/udev/DRM
+---------------------------------------------------------------+
|  adapters/inbound/compositor/platform (udev)                |
|     -> modules/wayland (protocol)  <->  modules/input       |
|     -> modules/window                                     |
|     -> overlays (launcher, switcher, capture, edge gesture) |
|     -> modules/render + modules/blur                      |
|  state BabydraState giữ: windows, ime, clipboard, overlays, |
|  cấu hình đã nạp, bus sender                               |
|  router bus IPC (adapters/inbound/ipc + app/bus)            |
+---------------------------------------------------------------+
        ^  IPC có kiểu
        |
BabyDraDE (shell)  <->  services::protocol::Bus
```

## 3. Cây thư mục

Cây dưới đây liệt kê mọi thư mục xuống tận lá kèm số file `.rs` trực tiếp
trong thư mục đó. Việc liệt kê từng file của 389 file `.rs` sẽ làm tài liệu
khó đọc; tên các file chính của từng nhóm được nêu trong các bảng ở mục 4 và
5 ngay bên dưới.

```text
crates/BabyDraWM/
├── Cargo.toml
├── README.md                      # Tài liệu kiến trúc riêng của crate này
├── resources/
│   ├── default.toml               # Cấu hình mẫu cũ minh họa cho compositor
│   ├── keymap.toml                # Mẫu keymap (mục [shortcuts] trống)
│   └── settings/qr.svg            # Hình QR dùng trong trang cài đặt
└── src/
    ├── main.rs                    # Gọi babydra_wm::run()
    ├── lib.rs                     # run(): bootstrap + shutdown threading
    ├── bootstrap/                 # (7 file) composition root khởi động
    │   ├── mod.rs                     # run = runner::run
    │   ├── runner.rs                  # init tracing -> cli dispatch -> build -> run_loop
    │   ├── cli.rs                     # --settings/--filedialog-chooser/--screenshot-editor
    │   ├── container.rs               # build_state: shortcutservice, eventloop, bus, state
    │   ├── env.rs                     # tracing ra file, XDG_RUNTIME_DIR, biến môi trường toolkit
    │   ├── runtime.rs                 # udev init, autostart, thông báo ready, calloop run
    │   └── autostart.rs               # Chạy danh sách autostart, bỏ dòng trống/chú thích
    ├── domain/                    # (13 file) quy tắc thuần, không framework
    │   ├── mod.rs / gesture.rs / motion.rs (preset settings/screenshot)
    │   ├── shortcuts/             # mod.rs, models.rs, parser.rs, matcher.rs
    │   ├── window/                # mod.rs, geometry.rs, titlebar.rs, visual.rs
    │   └── screenshot/            # mod.rs, session.rs, tests.rs
    ├── application/               # use case + port (không Smithay/GTK)
    │   ├── mod.rs
    │   ├── ports/                 # mod.rs, errors.rs, usecase.rs, system.rs
    │   ├── shortcuts/
    │   │   ├── mod.rs
    │   │   ├── registry/          # mod.rs, entry.rs, error.rs, store.rs, tests.rs
    │   │   └── service/           # mod.rs, shortcut_service.rs, tests.rs
    │   └── (xem mục 4.2)
    └── adapters/
        ├── mod.rs
        ├── outbound/             # Gọi ra ngoài (file cấu hình, tiến trình, hệ thống)
        │   ├── mod.rs
        │   ├── bluetooth.rs       # Cài đặt BluetoothPort cho Settings
        │   ├── display.rs         # DisplayPort + chuyển hướng xoay thành Transform
        │   ├── monitors.rs        # Liệt kê/áp thông tin màn hình cho Settings
        │   ├── process.rs         # ProcessLauncher + ShortcutCommandLauncher
        │   ├── system.rs          # SystemAdapter + system_ports() gom 5 port cho Settings
        │   └── configuration/     # mod.rs, gesture.rs (GesturePolicy), keymap.rs (repository+watcher)
        └── inbound/
            ├── mod.rs
            ├── ipc/               # Router của bus phía compositor (14 file)
            │   ├── mod.rs / connection.rs / sender.rs
            │   ├── router/        # mod, state, lifecycle, routing, delivery
            │   └── tests/         # common, connection, delivery, routing, sender
            ├── tools/             # Công cụ GTK mở độc lập (88 file)
            │   ├── mod.rs / filedialog.rs
            │   ├── settings/      # mod, handler, models, ui
            │   │   ├── chrome/    # mod, window, sidebar, placeholder
            │   │   └── sections/  # connectivity/ (wifi, bluetooth, vpn, security),
            │   │                  #   personalization/ (appearance, display, general),
            │   │                  #   system/ (apps, power, startup, about, env, hardware)
            │   └── screenshot/    # mod, launch, handler
            │       ├── canvas/    # mod, handler/ (6), render/ (6)
            │       ├── handle/    # mod, clipboard, drawing_handler, drawing_render
            │       ├── models/    # mod, editor, toolbar
            │       ├── popovers/  # mod, color, shape
            │       └── render/    # mod, window, toolbar, buttons, color, tools
            └── compositor/        # Runtime compositor (239 file)
                ├── mod.rs
                ├── ports/         # mod.rs, input.rs, system.rs — trait nội bộ runtime
                ├── app/           # State của compositor (21 file)
                │   ├── mod.rs / state.rs (BabydraState::new, init listener)
                │   ├── bridge/    # mod, ime, router (IPC -> lệnh compositor)
                │   ├── bus/       # mod, host, clients, peer, wm, flush
                │   └── models/
                │       ├── mod.rs
                │       ├── bridge/  # mod, overlay, seat, sizing, system, window
                │       └── facade/  # mod, state (Input/Overlay/Render/Config),
                │                    #   runtime (BabydraState, RuntimeResources, CalloopData)
                ├── platform/      # Driver udev/DRM (15 file)
                │   ├── mod.rs
                │   └── udev/
                │       ├── mod.rs / frame.rs
                │       ├── gpu/       # mod, init, surfaces
                │       ├── models/    # mod, device, gpu, render
                │       └── runtime/   # mod, context, handler, init, render
                ├── modules/       # Năng lực lõi (141 file)
                │   ├── mod.rs
                │   ├── auto_rotate/   # mod, controller; models/; runtime/
                │   ├── blur/          # mod, config, element; engine/; models/;
                │   │                  #   pipeline/; shaders/
                │   ├── input/         # mod, dispatch, drag_core, gestures, keymap, transform
                │   │   ├── keyboard/  # mod, handler, focus, filters, overlay_filter, shortcuts
                │   │   ├── models/    # mod, config, keyboard, pointer, touch
                │   │   ├── pointer/   # mod, config, button/, gesture/
                │   │   ├── touch/     # mod, dispatch/, gesture/
                │   │   └── touchpad/  # mod, config, gestures, scroll, swipe
                │   ├── render/        # mod, buffer, frame; elements/, models/
                │   ├── wayland/       # mod, clipboard; models/; protocols/
                │   │   └── protocols/ # compositor, layer_shell, xdg_decoration,
                │   │                  #   xdg_shell/, delegates/{basic,text_input}
                │   └── window/        # mod, ops, windows, state_data
                │       ├── animation/ # mod, frame, implementation, lifecycle
                │       ├── hit_test/  # mod, frame/, window/
                │       ├── models/    # mod, animation, interaction, registry, titlebar
                │       ├── registry/  # mod, tests, cursor_impl/, protocol/
                │       ├── sizing/    # mod, implementation
                │       └── titlebar/  # mod, paint, renderer, theme
                └── overlays/      # UI vẽ trong compositor (58 file)
                    ├── mod.rs
                    ├── capture/       # mod, implementation, render, state, transform
                    ├── edge_gesture/  # mod, geometry, render, state
                    ├── launcher/      # mod, backdrop, render; models/; search/; state/
                    └── switcher/      # mod, app, draw, render; element/; models/; state/
```

## 4. Tầng `domain` và `application`

### 4.1 `domain/`

| Thư mục/file | Nội dung |
|---|---|
| `gesture.rs` | `GesturePolicy`: ngưỡng và quyết định cho swipe/tap từ touchpad/cảm ứng, thuần dữ liệu |
| `motion.rs` | Preset chuyển động của chính compositor (panel Settings vào/ra, toolbar screenshot) — dùng `libs/animation`, không chứa GTK |
| `shortcuts/models.rs` | `Shortcut`, `Mods` (tổ hợp phím) |
| `shortcuts/parser.rs` | Đọc chuỗi/toml cấu hình phím tắt thành binding |
| `shortcuts/matcher.rs` | Khớp phím vừa đến với binding theo modifier + keysym |
| `window/geometry.rs` | `Point`, `Size`, `Rectangle` dùng cho layout cửa sổ |
| `window/titlebar.rs` | Bố cục và kiểm tra điểm thuộc titlebar của cửa sổ |
| `window/visual.rs` | Trạng thái hình ảnh/metadata của cửa sổ (đang mở, chú ý/focus, kích thước tối thiểu suy ra...) |
| `screenshot/session.rs` | Phiên chụp màn hình ở mức domain: vùng chọn, trạng thái editor |

Domain không được import Smithay, GTK, socket hay tiến trình.

### 4.2 `application/`

- `ports/usecase.rs`: các trait use case — `ShortcutRepository` (đọc danh
  sách phím tắt), `CommandLauncher` (chạy lệnh của phím tắt),
  `AutostartLauncher` (khởi chạy autostart), kiểu hàm `LoadGesturePolicy`.
- `ports/errors.rs`: `ConfigError`, `LaunchError` chuẩn hóa từ tầng ngoài.
- `ports/system.rs`: các port cho trang Settings của công cụ: `WifiPort`,
  `BluetoothPort`, `VpnPort`, `CertificatePort`, `DisplayPort` và struct
  gom `SystemPorts`. Chỉ công cụ Settings dùng chúng; compositor chính không
  cần.
- `shortcuts/registry/store.rs`: `ShortcutRegistry` lưu binding theo owner.
  Hỗ trợ đăng ký tạm thời của shell qua bus (`sync_owner`,
  `retain_owners`: khi owner ngắt kết nối, binding của owner tự bị gỡ).
- `shortcuts/service/shortcut_service.rs`: `ShortcutService` nạp lại từ
  repository, đối chiếu thay đổi và gọi `CommandLauncher`. Đây là dịch vụ
  mà `ConfigSnapshot` của compositor ủy thác mỗi phím tắt.

## 5. Tầng `adapters/inbound`

### 5.1 `compositor/platform/` — backend udev/DRM

`udev/runtime/init.rs` mở phiên libseat, liệt kê thiết bị, chọn GPU và dựng
renderer; `handler.rs` xử lý sự kiện nóng (thêm/rút màn hình, chuyển VT,
mất/khôi phục quyền thiết bị); `context.rs` giữ ngữ cảnh backend; `render.rs`
là nhịp render của backend (đợi frame nào được cấp, scanout trực tiếp nếu
buffer phù hợp, fallback dùng buffer thông thường). `gpu/init.rs` và
`gpu/surfaces.rs` tạo bề mặt EGL/GBM; `models/` chứa trạng thái thiết bị,
GPU và render.

Nếu libseat không cấp được DRM master (thường do quyền nhóm hoặc seatd),
compositor dừng ở bước này với log rõ ràng thay vì chạy nửa chừng.

### 5.2 `compositor/modules/wayland/` — giao thức Wayland

| File/nhóm | Trách nhiệm |
|---|---|
| `protocols/compositor.rs` | Tạo global compositor/surface, commit buffer, nhận surface mới |
| `protocols/xdg_shell/` | Vòng đời cửa sổ xdg: map/unmap, yêu cầu resize/maximize/fullscreen, cấu hình kích thước (`commit.rs`, `window_ops.rs`) |
| `protocols/layer_shell.rs` | Hỗ trợ layer-shell cho shell (topbar, desktop, lock, greeter khi ở cùng compositor tạm) |
| `protocols/xdg_decoration.rs` | Trang trí phía cửa sổ (client/server decoration); không bật mặc định toàn bộ |
| `protocols/delegates/basic/seat.rs` | Bàn phím/chuột/cảm ứng của seat, con trỏ, touch slot |
| `protocols/delegates/basic/selection.rs` | Selection/clipboard giữa các client Wayland |
| `protocols/delegates/text_input/handler.rs`, `events.rs` | Vòng đời text-input v3: focus, gửi preedit/commit, xóa preedit khi đổi focus — điểm nối với `libs/ime` |
| `clipboard.rs`, `models/clipboard.rs` | ClipboardState: nhớ mime đã chọn, chụp nội dung khi cần theo cơ chế sender của calloop |
| `models/runtime.rs` | `WaylandRuntime` gom display handle, seat, popup manager |

### 5.3 `compositor/modules/input/` — nhập liệu

Đây là nhóm file lớn nhất của compositor vì mọi quyết định phím/chuột/cảm
ứng đi qua nó trước khi tới cửa sổ:

- `dispatch.rs`, `transform.rs`: định tuyến sự kiện và đổi tọa độ theo
  transform của output đang hoạt động.
- `keyboard/`: handler phím — lọc phím thuộc IME (`overlay_filter.rs`:
  khi overlay/launcher đang mở, phím đi về đó trước; `filters.rs`: phím
  hệ thống không chuyển cho ứng dụng), focus (`focus.rs`), và phím tắt
  (`shortcuts.rs`: tra `ConfigSnapshot`, gọi lệnh hoặc thao tác cửa sổ; phím
  thoát compositor nằm ở đây).
- `pointer/`: xử lý nút chuột theo luồng rõ ràng — `button/press/` phân
  biệt bấm trên cửa sổ, trên lớp layer, hay trên phần tử giao diện của
  compositor (`window.rs`, `layer.rs`, `ui.rs`); `button/flow/` xử lý nhả
  sau khi đã bấm và hủy cử chỉ khi trượt ra ngoài; `gesture/` xử lý kéo
  cửa sổ/di chuyển con trỏ theo cảm ứng; `pointer/focus.rs` quyết định
  hover/focus của con trỏ.
- `touch/`: điều phối cảm ứng — `dispatch/` nhận từng touch slot, gắn với
  overlay khi bắt đầu trên overlay, tính `gesture_state` cho điểm chạm đang
  hoạt động; `gesture/` xử lý kéo cửa sổ, kéo từ cạnh (edge pull mở
  launcher/switcher), và các handler cử chỉ còn lại.
- `touchpad/`: cuộn, vuốt nhiều ngón (3 ngón chuyển cửa sổ/workspace, 4
  ngón mở launcher/switcher theo cấu hình), tốc độ và cuộn tự nhiên đọc từ
  cấu hình input.
- `models/`: trạng thái thuần của bàn phím (modifier, phím đã nhấn), con
  trỏ, cảm ứng, và cấu hình nhập đã nạp.
- `keymap.rs`: lớp chuyển đổi khóa cứng xkb thành binding/matcher của
  domain.

### 5.4 `compositor/modules/window/` — vòng đời cửa sổ

- `windows.rs`, `ops.rs`, `state_data.rs`: danh sách cửa sổ, các thao tác
  (đóng, thu nhỏ, phóng to, toàn màn hình, khôi phục, chuyển focus, đưa lên
  trên cùng) và dữ liệu gắn với từng cửa sổ.
- `registry/`: sổ đăng ký cửa sổ đang map — protocol metadata (app id,
  tiêu đề, pid), con trỏ của cửa sổ (`cursor_impl/`: handler, model, render),
  và index để tra nhanh theo tọa độ.
- `hit_test/`: trả lời "điểm này thuộc cửa sổ nào, vào phần nào" — frame
  (viền/titlebar/nút đóng), bề mặt cửa sổ, quan hệ che khuất giữa các cửa
  sổ chồng nhau.
- `sizing/`: tính kích thước được cấp khi client xin resize hoặc compositor
  đặt cửa sổ/maximize.
- `titlebar/`: vẽ titlebar trang trí của chính compositor (nền, nút tối
  thiểu/phóng to/đóng theo theme) bằng renderer riêng, chỉ khi cửa sổ dùng
  trang trí phía server — các ứng dụng GTK/libdecor tự vẽ titlebar thì phần
  này không can thiệp.
- `animation/`: chuyển động mở/đóng/thu nhỏ cửa sổ dùng `WindowMotion` của
  `libs/animation`; frame tính tại thời điểm render rồi áp scale/alpha lên
  phần tử hiển thị.

### 5.5 `compositor/modules/render/` và `blur/`

- `render/frame.rs`, `buffer.rs`: dựng một khung hình đầy đủ theo thứ tự:
  cửa sổ theo lớp, layer-shell (desktop ở dưới, topbar/lock ở trên), overlay
  của compositor (launcher/switcher/capture) trên cùng; chọn phần tử của
  cửa sổ hoặc buffer gốc cho scanout phần cứng khi không có hiệu ứng cần
  trung gian.
- `render/elements/`: phần tử hiển thị của cửa sổ và layer, gồm transform
  và vùng bị cắt (ví dụ cửa sổ đang animation thu nhỏ).
- `blur/`: hiệu ứng làm mờ nền sau các cửa sổ thuộc danh sách ứng dụng cấu
  hình. `engine/` quyết định luật áp dụng theo app (`rules.rs`: danh sách
  ứng dụng bật/tắt, blur toàn cục), `pipeline/` chạy các lượt làm mờ
  (downsample/blur chính/upsample qua `passes.rs`, tính ma trận qua
  `projection.rs`), `shaders/` biên dịch và giữ mã GLSL, `models/` giữ
  cache ảnh đã mờ theo kích thước để tránh làm mờ lại mỗi frame tĩnh.
  `config.rs` đọc tham số từ `blur.toml`; tắt blur thì toàn bộ pipeline bỏ
  qua và cửa sổ hiển thị bình thường.

### 5.6 `compositor/modules/auto_rotate/`

Theo dõi cảm biến gia tốc/cơ chế xoay của hệ thống (qua `libs/services`
sensors):

- `controller.rs`: quyết định hướng mới khi cảm biến đổi đủ lâu, có ngưỡng
  chống rung khi máy để nghiêng ở ranh giới.
- `models/orientation.rs`, `baselines.rs`: hướng suy ra và góc tham chiếu
  từng tư thế máy.
- `runtime/service.rs`, `target.rs`: áp hướng lên output qua port display
  của outbound, và chỉ khi thay đổi thật sự mới gây reconfig — tránh việc
  màn hình nhấp nháy khi cảm biến dao động. Có thể tắt trong cấu hình hiển
  thị của người dùng.

### 5.7 `compositor/overlays/` — giao diện vẽ trong compositor

Không giống shell, các bề mặt này được compositor tự vẽ bằng phần tử hiển
thị của nó, không phải cửa sổ GTK:

| Overlay | Vai trò và file chính |
|---|---|
| `launcher/` | Trình khởi chạy ứng dụng toàn màn hình nền mờ: lập chỉ mục `.desktop` (`search/index/`), ô tìm kiếm có con trỏ và lịch sử sửa chữ (`search/text/` gồm model/edit/words/tests), sắp xếp kết quả (`search/state/`), vẽ panel/kết quả/badge (`search/draw/`), nền mờ (`backdrop.rs`), và state điều hướng bằng phím/chuột/cảm ứng (`state/`) |
| `switcher/` | Trình chuyển cửa sổ kiểu Alt-Tab: preview thu nhỏ của các cửa sổ (`element/preview.rs`), nền mờ (`element/backdrop.rs`), vùng chính (`element/foreground.rs`), hình học stage (`models/geometry.rs`), và scrub bằng cảm ứng khi vuốt qua cửa sổ (`state/scrub.rs`) |
| `capture/` | Lớp chụp ảnh chụp màn hình: chọn vùng bằng kéo chuột/chạm, biến đổi tọa độ vùng chọn sang ảnh chụp (`transform.rs`), trạng thái phiên (`state.rs`) |
| `edge_gesture/` | Chỉ báo kéo từ cạnh màn hình (ứng với cử chỉ mở launcher/switcher bằng cảm ứng): hình học cong (`geometry.rs`), trạng thái kéo (`state.rs`), vẽ đường cong (`render.rs`) dùng chung hình học với ui-kit |

### 5.8 `compositor/app/` — trạng thái và cầu nối bus

- `state.rs`: `BabydraState::new` dựng listener socket Wayland, đăng ký
  các global, khởi tạo IME bằng `ime::builtin_registry()`, và giữ lịch sử
  chọn clipboard để hoàn tất chụp nội dung bất đồng bộ. Cũng chứa các xử lý
  cấu hình nạp lại: xóa cache config trong `services`, phát `ConfigReloaded`
  lên topic của bus để shell biết.
- `models/facade/state.rs`: chia trạng thái thành các cụm có chủ sở hữu rõ:
  `InputState` (move/resize đang diễn ra, click titlebar cuối, con trỏ,
  touch slot, trạng thái chord của bộ gõ), `OverlayState` (switcher,
  launcher, edge gesture), `RenderState` (blur engine bọc `Arc<Mutex<>>`),
  `ConfigSnapshot` (cấu hình đã nạp kèm hàm nạp lại và ủy thác phím tắt).
- `models/facade/runtime.rs`: `BabydraState`, `RuntimeResources` (socket
  name, popup manager, settings launcher, capture state, thời điểm khởi
  động), `CalloopData` (triệu hồi vòng lặp: state + display handle + bus
  host).
- `models/bridge/*`: các hiện thực port nội bộ của compositor
  (`compositor/ports/`) cho từng nhóm thao tác: cửa sổ (`window.rs`), chỗ
  ngồi/nhập liệu (`seat.rs`), overlay (`overlay.rs`) , kích thước
  (`sizing.rs`), hệ thống (`system.rs`).
- `bus/`: phía máy chủ kết nối bus tới vòng lặp calloop. `host.rs` dựng
  router và nguồn sự kiện; `clients.rs`/`peer.rs` quản lý từng kết nối
  (`Connection` trong `adapters/inbound/ipc/`); `wm.rs` là đầu gửi phía
  compositor (`BusSender`); `flush.rs` xả hàng đợi gửi đi những lúc an toàn
  trong nhịp vòng lặp.
- `bridge/router.rs`, `bridge/ime.rs`: dịch gói tin bus thành hành động:
  yêu cầu cửa sổ/chạy lệnh/đăng ký phím tắt con trỏ và các yêu cầu IME —
  đổi ngôn ngữ (chấp nhận `en`/`vi`), đổi phương pháp (9 phương pháp,
  tự động chuyển engine sang tiếng Việt nếu đang ở tiếng Anh), đổi bảng mã
  (parse bằng `Charset::from_str`). Sau mỗi lần đổi thành công, compositor
  reset engine, xóa preedit treo trên client đang focus, và phát
  `ImeStateChanged` dạng retained lên topic IME. Lỗi được trả bằng
  `Response::Error` kèm mô tả, không làm gián đoạn phiên.

### 5.9 `compositor/ports/`

Trait chỉ dùng trong runtime của compositor (`InputContext`, `SystemActions`,
`OverlayBridge`): giúp handler nhập liệu/cử chỉ thao tác trạng thái mà không
phụ thuộc trực tiếp vào toàn bộ `BabydraState` cụ thể. Đây là ranh giới phụ
kèm của adapter, tách khỏi `application/ports/` vì chúng nói về bề mặt
runtime chứ không phải use case nghiệp vụ.

### 5.10 `adapters/inbound/ipc/` — router phía compositor

Phần này là hiện thực máy chủ của giao thức trong `libs/common`:

- `connection.rs`: một kết nối tới một peer — đọc frame theo dòng, hàng
  đợi gửi đi, kết quả đọc từng phần.
- `router/state.rs`: bảng peer, đăng ký theo tên, theo dõi topic đã đăng ký.
- `router/lifecycle.rs`: xử lý Hello (chiếm tên, trả Welcome kèm peer hiện
  có), PeerLeft khi mất kết nối, dọn topic retained của peer đã rời.
- `router/routing.rs`: quyết định đích cuối theo `Target`: gửi một peer,
  phát cho mọi peer đăng ký topic, broadcast, hoặc giữ lại cho router.
- `router/delivery.rs`: phát tin cho từng subscriber, giữ tin retained mới
  nhất của topic kèm thời gian sống, hết hạn yêu cầu đang chờ.
- `sender.rs`: `BusSender` — mặt gửi mà compositor dùng (`request` chờ phản
  hồi theo MessageId, `respond`, `publish`, `publish_retained`,
  `subscribe`, `shutdown`).
- `tests/`: phủ vòng đời kết nối, định tuyến, giao hàng, retained và sender
  bằng socket cặp trong tiến trình.

### 5.11 `adapters/inbound/tools/` — công cụ GTK chạy một lần

Các công cụ này chỉ mở khi được gọi riêng bằng tham số dòng lệnh (mục 7) và
tất cả đều là cửa sổ GTK thường trong phiên hiện có:

- `settings/`: ứng dụng Settings toàn phần. `chrome/` là khung cửa sổ +
  sidebar; `sections/connectivity` gồm Wifi (trang, danh sách, hàng mạng),
  Bluetooth, VPN và bảo mật (chứng chỉ CA, hosts); `sections/personalization`
  gồm appearance (theme sáng/tối, hình nền, con trỏ), display (độ phân giải,
  hướng màn hình), general (clipboard, hiệu ứng âm thanh); `sections/system`
  gồm apps (danh sách ứng dụng có cài/gỡ/console), power (tiết kiệm/pin/hiệu
  năng), startup (mục autostart), env, about, hardware. Toàn bộ điều khiển
  hệ thống đi qua các `SystemPorts` của outbound (`system.rs`, `bluetooth.rs`,
  `display.rs`, `monitors.rs`).
- `filedialog.rs`: hộp thoại chọn file dùng chung (`libs/ui-kit` +
  `libs/services::system::filedialog`), cũng được `install.sh` nối qua shim
  `xdg-open` trỏ vào binary này.
- `screenshot/`: trình chỉnh sửa ảnh chụp. `launch.rs` nhận đường dẫn ảnh
  chụp từ handler (`handler.rs`); `canvas/` là bề mặt vẽ/chọn vùng với
  handler kéo/chạm/chọn và render chú thích/preview; `handle/` vẽ nét tự do
  và thao tác sao chép ảnh đã sửa vào clipboard; `models/` giữ mô hình
  editor/toolbar; `popovers/` chọn màu và hình khối; `render/` vẽ cửa sổ và
  thanh công cụ.

## 6. Tầng `adapters/outbound`

| File/nhóm | Vai trò |
|---|---|
| `configuration/keymap.rs` | `KeymapRepository` đọc `keymap.toml` (vị trí mới trước, vị trí cũ dự phòng) và watcher file theo dõi để nạp lại phím tắt trong lúc chạy |
| `configuration/gesture.rs` | `gesture_policy()`: hàm đọc `GestureConfig` từ services và ánh xạ sang `domain::GesturePolicy` thuần |
| `process.rs` | `ProcessLauncher` cài `AutostartLauncher` (chạy lệnh kèm `WAYLAND_DISPLAY`); `ShortcutCommandLauncher` cài `CommandLauncher` cho phím tắt |
| `display.rs` | Chuyển `MonitorOrientation` cấu hình thành `Transform` của Smithay, cung cấp transform dự phòng cho output chưa cấu hình |
| `monitors.rs` | Liệt kê và áp cấu hình màn hình cho trang Settings (cài `DisplayPort`) |
| `bluetooth.rs` | Cài `BluetoothPort` cho Settings bằng `libs/services` |
| `system.rs` | `SystemAdapter` cài các port hệ thống còn lại (wifi/vpn/certificates) và hàm `system_ports()` gom thành `SystemPorts` để bootstrap/cli truyền vào công cụ |

## 7. Các chế độ chạy

`bootstrap/cli.rs::dispatch()` kiểm tra tham số trước khi dựng compositor:

| Tham số | Chế độ | Ghi chú |
|---|---|---|
| `--filedialog-chooser` | Mở hộp thoại chọn file và thoát với kết quả đã chọn | Dạng gọi của shim `xdg-open` và ứng dụng cần chọn file |
| `--settings` | Mở cửa sổ Settings và thoát | Dùng `system_ports()` đọc hệ thống |
| `--screenshot-editor <path> [x y w h]` | Mở editor ảnh chụp trên file ảnh cho sẵn, kèm vùng chọn ban đầu nếu đủ tham số hợp lệ | Được launcher/screenshot flow của compositor gọi sau khi chụp |
| (không tham số) | Chạy compositor bình thường | Luồng mục 8 |

CLI dispatch chạy trước cả `ensure_runtime_dir`, compositing state — các chế
độ công cụ không cần quyền DRM và không mở socket Wayland mới.

## 8. Cách thức hoạt động khi chạy compositor

### 8.1 Khởi động

```text
runner::run()
  -> env::init_tracing (stdout + ~/.babydra/logs/window-manager.log)
  -> cli::dispatch() — nếu khớp chế độ công cụ thì chạy rồi thoát
  -> env::ensure_runtime_dir()
  -> container::build_state()
       ShortcutService(keymap repo, command launcher) + watcher keymap
       EventLoop<CalloopData>, Display<BabydraState>
       bus::build() -> (BusHost, BusSender)
       BabydraState::new(loop, display, gesture_policy, shortcuts, bus_sender)
           đăng ký listener + global Wayland, tạo IME registry,
           nạp thư mục cấu hình, init_gtk (phục vụ công cụ/icon),
           export biến môi trường toolkit cho ứng dụng con
       bus::init(loop, data)
  -> runtime::run_loop(wiring)
       đăng ký kênh hoàn tất chụp clipboard vào calloop
       udev::init(loop, data) — backend DRM/libseat
       publish retained "bus/ready" = CompositorReady
       auto_rotate::spawn(loop)
       export_wayland_display(socket) vào môi trường
       autostart::start(commands trong cấu hình, ProcessLauncher, socket)
       event_loop.run(...)
  -> khi vòng lặp dừng: giết các tiến trình autostart còn sống,
     publish Shutdown, shutdown bus, đóng threading
```

### 8.2 Một khung hình

```text
sự kiện (client commit / input / output đổi / overlay đổi)
  -> state cập nhật (window registry, input state, overlay state)
  -> render frame theo thứ tự: cửa sổ -> layer-shell -> blur (nếu áp) -> overlay
  -> nếu buffer của cửa sổ đủ điều kiện và không có hiệu ứng trung gian: scanout trực tiếp
     ngược lại: vẽ qua Glow rồi xuất buffer tổng hợp
```

### 8.3 Một phím đến

```text
thiết bị -> platform udev -> seat
  -> overlay đang mở? --có--> phím về overlay (launcher nhận chữ tìm kiếm,
  |                           switcher nhận điều hướng)
  | không
  -> phím tắt hệ thống khớp? --có--> ShortcutService/command, dừng ở đây
  | không
  -> client focus có text-input v3 và phím thuộc vùng soạn?
       --có--> ime.process(KeyEvent)
                preedit/commit áp lên client; phím không soạn được: chốt
                preedit rồi chuyển tiếp phím gốc xuống client
       --không--> gửi phím thẳng cho client đang focus
```

### 8.4 Yêu cầu qua bus

Yêu cầu từ shell đi vào router (`ipc/`), được `bridge/router` dịch thành
thao tác trên `BabydraState`, trả `Response` đúng `MessageId`. Các sự kiện
hệ thống (ready, shutdown, config reloaded, IME state, active window,
shortcuts changed) được phát lên topic và retained khi cần để shell kết nối
muộn vẫn đồng bộ.

### 8.5 Tự động xoay màn hình

Worker cảm biến trong `libs/services` đọc trọng lực ở nhịp polling; module
này xác nhận hướng đã ổn định rồi mới cấu hình lại output. Ngưỡng chống rung
và việc chỉ reconfig khi hướng thật sự thay đổi giúp màn hình không chớp khi
máy đặt nghiêng ở vùng ranh giới.

## 9. Phụ thuộc và liên hệ

- Nội bộ: `common` (bus/enum/hằng số), `ime` (bộ gõ trong tiến trình),
  `services` (cấu hình, cảm biến, bluetooth, hệ thống cho Settings),
  `animation` (motion cửa sổ và các bề mặt GTK của công cụ), `ui-kit`
  (công cụ GTK).
- Ngoài: Smithay cho toàn bộ giao thức/backend, calloop là vòng lặp sự kiện,
  GTK chỉ phục vụ công cụ và icon/tên ứng dụng.
- Được liên hệ bởi: `BabyDraDE` qua bus, `greetd` qua tiến trình phiên
  (lệnh mặc định `BabyDraWM`), ứng dụng người dùng qua giao thức Wayland
  thuần.

## 10. Kiểm thử

Test có sẵn phủ registry phím tắt và dịch vụ phím tắt (domain/application
thuần), router IPC, bộ máy phím/chạm cơ bản, engine blur (luật áp dụng), xử
lý text trong launcher, và ít nhất một số helper hình học/chụp. Phần backend
DRM cần thiết bị thật và không chạy trong CI thông thường. Chạy
`cargo test -p BabyDraWM`; lưu ý test IPC có thể cần quyền tạo socket trong
sandbox.

Tài liệu kiến trúc gốc của riêng crate này còn nằm ở
`crates/BabyDraWM/README.md`, tập trung vào quy tắc phân lớp chi tiết.
