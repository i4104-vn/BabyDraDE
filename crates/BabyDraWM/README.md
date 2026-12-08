# BabyDraWM

`BabyDraWM` là Wayland compositor/window manager của BabyDraDE, được xây dựng
trên Smithay. Crate này nhận sự kiện từ Wayland, input device và backend hiển
thị; áp dụng quy tắc quản lý cửa sổ; render compositor surface/overlay; đồng
thời cung cấp các tool chạy cùng tiến trình như Settings, file dialog và
screenshot editor.

## Mục tiêu kiến trúc

Crate được tổ chức theo Hexagonal Architecture (Ports & Adapters), với các
ranh giới chính:

```text
                    external systems
      Wayland / libinput / DRM / udev / Winit / Unix IPC
                              │
                              ▼
                 adapters::inbound (driving side)
                              │
                              ▼
       application ports ── application services ── domain rules
                              ▲
                              │
                 adapters::outbound (driven side)
                              │
                              ▼
       config files / display services / child processes
```

`domain` và `application` không biết chi tiết của Smithay, GTK, DRM hay
process launcher. Các chi tiết framework và hệ thống nằm ở adapters; việc nối
các implementation cụ thể được thực hiện duy nhất ở `bootstrap`.

## Cây dự án

Cây dưới đây thể hiện các module kiến trúc và các file implementation quan
trọng. Những thư mục có nhiều trách nhiệm được chia tiếp thành các sub-folder
thay vì để một file lớn chứa toàn bộ logic.

```text
crates/BabyDraWM/
├── Cargo.toml
├── README.md
├── resources/
│   └── keymap.toml
└── src/
    ├── main.rs                         # Binary entrypoint
    ├── lib.rs                          # run() và shutdown lifecycle
    │
    ├── bootstrap/                      # Composition root
    │   ├── mod.rs                      # Trình tự khởi động chính
    │   ├── cli.rs                      # --settings, --filedialog-chooser, ...
    │   ├── container.rs                # Tạo dependency và runtime state
    │   ├── env.rs                      # Tracing, runtime dir, toolkit env
    │   ├── runtime.rs                  # Chọn backend và chạy calloop
    │   └── autostart.rs                # Khởi chạy ứng dụng autostart
    │
    ├── domain/                         # Quy tắc nghiệp vụ thuần
    │   ├── mod.rs
    │   ├── gesture.rs                  # GesturePolicy
    │   ├── shortcuts/
    │   │   ├── mod.rs
    │   │   ├── models.rs               # Shortcut và Mods
    │   │   ├── parser.rs               # Parse shortcut config
    │   │   └── matcher.rs              # Match phím tắt
    │   └── window/
    │       ├── mod.rs
    │       ├── geometry.rs              # Point, Size, Rectangle
    │       ├── titlebar.rs              # Layout và hit-test titlebar
    │       └── visual.rs                # Window visual/metadata state
    │
    ├── application/                    # Use case và application ports
    │   ├── mod.rs
    │   ├── ports/
    │   │   ├── mod.rs
    │   │   ├── errors.rs                # ConfigError, LaunchError
    │   │   └── usecase.rs               # Repository/launcher traits
    │   └── shortcuts/
    │       ├── mod.rs
    │       ├── registry/
    │       │   ├── mod.rs
    │       │   ├── entry.rs
    │       │   ├── error.rs
    │       │   ├── store.rs
    │       │   └── tests.rs
    │       └── service/
    │           ├── mod.rs
    │           ├── shortcut_service.rs
    │           └── tests.rs
    │
    └── adapters/
        ├── mod.rs
        │
        ├── inbound/                    # Driving adapters: nhận event bên ngoài
        │   ├── mod.rs
        │   ├── ipc/                     # Unix socket message bus
        │   │   ├── mod.rs
        │   │   ├── connection.rs
        │   │   ├── sender.rs
        │   │   ├── router/
        │   │   │   ├── mod.rs
        │   │   │   ├── delivery.rs
        │   │   │   ├── lifecycle.rs
        │   │   │   ├── routing.rs
        │   │   │   └── state.rs
        │   │   └── tests/
        │   │       ├── mod.rs
        │   │       ├── common.rs
        │   │       ├── connection.rs
        │   │       ├── delivery.rs
        │   │       ├── routing.rs
        │   │       └── sender.rs
        │   │
        │   ├── tools/                   # Các tool được gọi từ CLI/runtime
        │   │   ├── mod.rs
        │   │   ├── filedialog.rs
        │   │   ├── settings/
        │   │   │   ├── mod.rs
        │   │   │   ├── handler.rs
        │   │   │   ├── models.rs
        │   │   │   ├── chrome/
        │   │   │   └── sections/
        │   │   └── screenshot_editor/
        │   │       ├── mod.rs
        │   │       ├── launch.rs
        │   │       ├── handler.rs
        │   │       ├── models/
        │   │       ├── canvas/
        │   │       ├── handle/
        │   │       ├── popovers/
        │   │       └── render/
        │   │
        │   └── compositor/              # Runtime adapter của compositor
        │       ├── mod.rs
        │       ├── app/                 # State và bridge của compositor
        │       │   ├── mod.rs
        │       │   ├── state.rs         # Khởi tạo BabydraState
        │       │   ├── bridge/          # Chuyển event thành port operation
        │       │   ├── bus/             # Bus host/client và flush
        │       │   └── models/
        │       │       ├── bridge/       # Implementation compositor port
        │       │       └── facade/       # RuntimeResources, CalloopData, state
        │       │
        │       ├── modules/             # Năng lực cốt lõi của compositor
        │       │   ├── mod.rs
        │       │   ├── auto_rotate/     # Sensor/config output rotation
        │       │   ├── blur/            # Blur engine và render pipeline
        │       │   ├── input/           # Keyboard, pointer, touch, touchpad
        │       │   │   ├── keyboard/
        │       │   │   ├── pointer/
        │       │   │   ├── touch/
        │       │   │   ├── touchpad/
        │       │   │   ├── models/      # Keyboard/pointer/touch state
        │       │   │   ├── dispatch.rs
        │       │   │   ├── gestures.rs
        │       │   │   └── transform.rs
        │       │   ├── render/           # Frame, buffer và render elements
        │       │   ├── wayland/          # Clipboard và protocol handlers
        │       │   │   └── protocols/
        │       │   │       ├── compositor.rs
        │       │   │       ├── layer_shell.rs
        │       │   │       ├── xdg_decoration.rs
        │       │   │       ├── xdg_shell/
        │       │   │       └── delegates/
        │       │   │           ├── basic/       # Seat, selection
        │       │   │           └── text_input/  # IME/text-input lifecycle
        │       │   └── window/           # Window lifecycle và interaction
        │       │       ├── animation/
        │       │       ├── hit_test/
        │       │       ├── registry/
        │       │       ├── sizing/
        │       │       ├── titlebar/
        │       │       ├── models/
        │       │       └── windows.rs
        │       │
        │       ├── overlays/             # UI chạy trong compositor process
        │       │   ├── mod.rs
        │       │   ├── capture/          # Screenshot request/state/render
        │       │   ├── edge_gesture/    # Edge pull indicator và gesture
        │       │   ├── launcher/         # App launcher, search và drag state
        │       │   └── switcher/         # Alt-tab preview và scrub gesture
        │       │
        │       ├── platform/             # Backend event drivers
        │       │   ├── mod.rs
        │       │   ├── backend/          # Winit và frame pacing
        │       │   │   ├── mod.rs
        │       │   │   ├── winit.rs
        │       │   │   └── frame_pacing.rs
        │       │   └── udev/             # DRM/udev session
        │       │       ├── mod.rs
        │       │       ├── gpu/           # GPU init và surface
        │       │       ├── models/        # Device, GPU, render/session state
        │       │       └── runtime/       # Init, handler, context, render loop
        │       │
        │       └── ports/                # Ports đặc thù compositor runtime
        │           ├── mod.rs
        │           ├── input.rs           # InputContext và interaction traits
        │           └── system.rs          # SystemActions, OverlayBridge, rotation
        │
        └── outbound/                     # Driven adapters: gọi hệ thống bên ngoài
            ├── mod.rs
            ├── configuration/            # Đọc keymap và gesture policy
            │   ├── mod.rs
            │   ├── gesture.rs
            │   └── keymap.rs
            ├── display.rs                 # Display orientation/transform
            └── process/                   # Launch process/command
                ├── mod.rs
                └── launcher.rs
```

## Vai trò của từng layer

### `domain`

Đây là nơi đặt các quy tắc không phụ thuộc runtime cụ thể:

- `GesturePolicy` mô tả policy cho swipe, tap và touch gesture.
- `shortcuts` parse shortcut, biểu diễn modifier/key và match binding.
- `window` giữ geometry, visual metadata và quy tắc hit-test titlebar.

Domain không được gọi trực tiếp Smithay, GTK, Unix socket, DRM hoặc process
launcher. Nếu một quy tắc có thể kiểm thử bằng dữ liệu thuần, nó nên được đặt
ở đây.

### `application`

Application layer điều phối use case và định nghĩa các port mà use case cần:

- `ShortcutRegistry` quản lý binding theo owner.
- `ShortcutService` load/reload shortcut và gọi `CommandLauncher`.
- `ShortcutRepository`, `CommandLauncher`, `AutostartLauncher` là abstraction;
  implementation cụ thể nằm trong adapters.

Application chỉ phụ thuộc domain, `common` và các trait cần thiết. Không đưa
kiểu `Window`, `DisplayHandle`, `WlSurface` hoặc kiểu framework vào
application ports nếu không thật sự cần cho use case.

### `adapters::inbound`

Inbound adapters là phía điều khiển hệ thống: chúng nhận event và gọi vào
application/domain hoặc compositor state.

- `ipc` nhận message từ Unix socket, route request/response và quản lý peer.
- `tools` là các entry point cho Settings, file dialog và screenshot editor.
- `compositor::platform` nhận event từ Winit hoặc udev/DRM và khởi tạo backend.
- `compositor::modules::input` chuyển input event thành window/system intent.
- `compositor::modules::wayland` đăng ký Wayland globals và xử lý protocol.
- `compositor::modules::window` quản lý lifecycle, focus, hit-test, resize,
  maximize, fullscreen và animation.
- `compositor::overlays` quản lý UI phụ trợ nhưng vẫn chạy trong compositor
  event loop.

`compositor::ports` là các trait có tính runtime-specific, ví dụ
`InputContext`, `SystemActions` và `OverlayBridge`. Chúng giúp tách handler
input/gesture khỏi concrete `BabydraState`, trong khi application ports vẫn
giữ ở `application/ports`.

### `adapters::outbound`

Outbound adapters là phía được gọi bởi use case hoặc bootstrap:

- `configuration` đọc keymap và gesture policy từ config/service.
- `display` chuyển monitor orientation thành Smithay `Transform` và cung cấp
  fallback transform cho output.
- `process` hiện thực việc launch command/autostart process.

Các module này không được kéo ngược vào domain. Khi cần thêm một external
integration, thêm abstraction ở application trước, sau đó đặt implementation
ở outbound adapter tương ứng.

### `bootstrap`

`bootstrap` là composition root duy nhất:

1. Khởi tạo tracing và runtime environment.
2. Xử lý CLI command cho các tool chạy độc lập.
3. Tạo repository, launcher, shortcut service và `BabydraState` trong
   `container.rs`.
4. Chọn Winit hoặc udev/DRM trong `runtime.rs`.
5. Chạy calloop event loop và kết nối các event source.

Runtime state như `SettingsLauncher`, `CaptureState`, `WaylandRuntime` và các
resource của compositor được giữ trong `RuntimeResources`/`BabydraState`,
không dùng global `OnceLock` hoặc global `Atomic*` để lưu trạng thái nghiệp vụ.

## Luồng runtime

```text
main.rs
  └─ lib::run()
      └─ bootstrap::run()
          ├─ cli::dispatch()
          │   └─ settings / file dialog / screenshot editor
          └─ container::build_state()
              └─ runtime::run_loop()
                  ├─ platform::backend::winit::init()
                  └─ platform::udev::init()
                      └─ CalloopData { state, display_handle, bus }

external event
  ├─ Wayland / input / DRM event
  ├─ Unix IPC message
  └─ overlay/tool event
          │
          ▼
  inbound adapter → compositor port/application service
          │
          ▼
  domain rule → state transition
          │
          ├─ window/layout/overlay update
          ├─ Wayland response/event
          ├─ render frame
          └─ outbound process/config/display operation
```

## Quy tắc tổ chức module

- `mod.rs` chỉ khai báo module, re-export API cần thiết và giữ wiring tối
  thiểu; implementation đặt trong file con hoặc sub-folder tương ứng.
- Khi một module có nhiều trách nhiệm, tách thành các nhóm `models`,
  `handler`, `runtime`, `render`, `protocol` hoặc `tests` thay vì tiếp tục
  phình một file.
- `platform` thuộc `adapters::inbound::compositor` vì Winit/udev/DRM là event
  driver trực tiếp làm sống compositor runtime. `outbound` chỉ giữ các thao
  tác mà hệ thống gọi ra ngoài như config, display service và process launch.
- Không dùng import alias (`use ... as ...`, `pub use ... as ...`). Dùng tên
  gốc và module path rõ ràng để tránh che giấu boundary.
- Runtime state phải được inject qua state/container; tránh singleton toàn cục
  cho trạng thái có vòng đời hoặc có thể test.
- Code unsafe/FFI phải có `SAFETY` comment giải thích invariant ngay tại
  block unsafe.
- Logic nghiệp vụ mới đi vào `domain` hoặc `application`; adapter chỉ chuyển
  đổi dữ liệu/framework event và gọi port.

## Cách mở rộng

### Thêm quy tắc nghiệp vụ

1. Đặt model/policy ở `domain`.
2. Thêm use case và port ở `application` nếu cần orchestration hoặc external
   capability.
3. Viết unit test cho domain/application trước.
4. Hiện thực port trong adapter phù hợp.
5. Nối dependency tại `bootstrap/container.rs`.

### Thêm input hoặc Wayland protocol

1. Đặt event handler trong `adapters/inbound/compositor/modules`.
2. Tách state vào `models` hoặc state tương ứng; không đặt state mutable ở
   global.
3. Nếu handler cần thao tác compositor, gọi `compositor::ports` thay vì phụ
   thuộc trực tiếp vào toàn bộ `BabydraState`.
4. Thêm test gần module xử lý event.

### Thêm external integration

1. Xác định capability cần dùng và thêm trait ở `application/ports`.
2. Đặt implementation ở `adapters/outbound`.
3. Map error external sang error của application.
4. Inject implementation từ `bootstrap`.

## Kiểm tra

Chạy từ workspace root:

```sh
cargo fmt --all -- --check
cargo check -p BabyDraWM --all-targets
cargo clippy -p BabyDraWM --all-targets -- -D warnings
cargo test -p BabyDraWM
cargo build -p BabyDraWM --bin BabyDraWM
```

Các test IPC cần quyền tạo socket/IPC phù hợp với môi trường chạy test. Khi
chạy trong sandbox hạn chế, các test kết nối có thể thất bại vì permission dù
code và assertion không thay đổi.
