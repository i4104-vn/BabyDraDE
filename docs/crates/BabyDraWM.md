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
| Kích thước | 410 file `.rs` trong `src/`: lớn nhất workspace |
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

Cây dưới đây liệt kê từng file `.rs` của crate, kèm chú thích ngắn về vai
trò của từng thư mục và từng file. Các bảng ở mục 4 và 5 ngay bên dưới mô tả
chi tiết hơn cho từng nhóm chính.

```text
crates/BabyDraWM/
├── resources/                                         Tài nguyên mẫu đi kèm crate
│   ├── settings/                                      Tài nguyên cho trang cài đặt
│   │   └── qr.svg                                     Hình QR dùng trong trang cài đặt
│   ├── default.toml                                   Cấu hình mẫu cũ minh họa cho compositor
│   └── keymap.toml                                    Mẫu keymap, mục `[shortcuts]` trống
├── Cargo.toml                                         Định nghĩa crate compositor và các phụ thuộc
├── README.md                                          Tài liệu kiến trúc riêng của crate này
└── src/
    ├── adapters/                                      Adapter nối compositor với hệ thống thật
    │   ├── inbound/                                   Phía nhận sự kiện từ bên ngoài: Wayland, thiết bị nhập liệu, IPC, công cụ và backend udev/DRM
    │   │   ├── compositor/                            Runtime của compositor: trạng thái, module lõi, overlay tự vẽ, platform udev/DRM và port nội bộ
    │   │   │   ├── app/                               Trạng thái của compositor và cầu nối bus IPC
    │   │   │   │   ├── bridge/                        Dịch gói tin bus thành hành động trên compositor
    │   │   │   │   │   ├── ime.rs                     Xử lý các yêu cầu IME từ bus: đổi ngôn ngữ, phương pháp và bảng mã, rồi phát `ImeStateChanged`
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: ime, router, window
    │   │   │   │   │   ├── router.rs                  `dispatch`: dịch gói tin bus thành hành động trên compositor, gồm yêu cầu cửa sổ, chạy lệnh và đăng ký phím tắt
    │   │   │   │   │   └── window.rs                  Xử lý yêu cầu cửa sổ từ bus: kích hoạt và đóng cửa sổ đích, đóng mọi cửa sổ của một ứng dụng
    │   │   │   │   ├── bus/                           Phía máy chủ của bus nối với vòng lặp calloop
    │   │   │   │   │   ├── clients.rs                 Nhận kết nối client mới vào bus và gỡ client khi mất kết nối
    │   │   │   │   │   ├── flush.rs                   Xả hàng đợi gửi đi của từng peer vào những lúc an toàn trong nhịp vòng lặp
    │   │   │   │   │   ├── host.rs                    `BusHost`: dựng router bus và nguồn sự kiện của bus cho vòng lặp calloop
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: clients, flush, host, peer, wm
    │   │   │   │   │   ├── peer.rs                    `drain_peer`: rút và xử lý các frame nhận từ một peer của bus
    │   │   │   │   │   └── wm.rs                      Callback phía compositor nhận frame từ bus và xử lý khi mặt gửi của compositor bị hủy
    │   │   │   │   ├── models/                        Mô hình trạng thái và các bridge cài port nội bộ của compositor
    │   │   │   │   │   ├── bridge/                    Cài các port nội bộ của compositor cho từng nhóm thao tác
    │   │   │   │   │   │   ├── seat/                  Bridge cho seat và cho bộ gõ
    │   │   │   │   │   │   │   ├── ime_bridge.rs      Cầu nối IME với seat: quyết định chặn phím thuộc IME và đồng bộ trạng thái bỏ qua IME
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: ime_bridge, sink
    │   │   │   │   │   │   │   └── sink.rs            Cài `SeatSink`: đọc và đặt trạng thái bàn phím, con trỏ và focus của seat
    │   │   │   │   │   │   ├── sizing/                Bridge đổi kích thước cửa sổ: thu nhỏ, phóng to và toàn màn hình
    │   │   │   │   │   │   │   ├── fullscreen.rs      Thao tác toàn màn hình cho cửa sổ: vào, ra khỏi và chuyển đổi toàn màn hình
    │   │   │   │   │   │   │   ├── maximize.rs        Thao tác phóng to cho cửa sổ: phóng to, khôi phục và chuyển đổi giữa hai trạng thái
    │   │   │   │   │   │   │   ├── minimize.rs        Thao tác thu nhỏ cho cửa sổ và thao tác hiện desktop
    │   │   │   │   │   │   │   └── mod.rs             Khai báo các module con: fullscreen, maximize, minimize
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: overlay, seat, sizing, system, window
    │   │   │   │   │   │   ├── overlay.rs             Cài `OverlayBridge` cho launcher: trạng thái hiển thị, điều hướng bằng phím và kích hoạt ứng dụng đã chọn
    │   │   │   │   │   │   ├── system.rs              Cài các thao tác hệ thống của `SystemActions` cho bridge, gồm sửa chữ trong ô tìm kiếm của launcher
    │   │   │   │   │   │   └── window.rs              Cài các thao tác cửa sổ cho bridge: danh sách cửa sổ, cửa sổ đang hoạt động và cập nhật focus
    │   │   │   │   │   ├── facade/                    `facade`: chia trạng thái runtime thành các cụm có chủ sở hữu rõ
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: runtime, state
    │   │   │   │   │   │   ├── runtime.rs             `BabydraState`, `RuntimeResources` và `CalloopData`: trạng thái và tài nguyên runtime của compositor cho vòng lặp
    │   │   │   │   │   │   └── state.rs               Chia trạng thái thành `InputState`, `OverlayState`, `RenderState` và `ConfigSnapshot`, kèm hàm nạp lại cấu hình
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: bridge, facade
    │   │   │   │   ├── mod.rs                         Khai báo các module con: bridge, bus, models, state
    │   │   │   │   └── state.rs                       `BabydraState::new` và xử lý đầu vào: dựng listener Wayland, đăng ký global, khởi tạo IME và nạp lại cấu hình nhập
    │   │   │   ├── modules/                           Các năng lực lõi của compositor
    │   │   │   │   ├── auto_rotate/                   Tự động xoay màn hình theo cảm biến
    │   │   │   │   │   ├── models/                    Hướng suy ra và góc tham chiếu của từng tư thế máy
    │   │   │   │   │   │   ├── baselines.rs           `Baselines`: góc tham chiếu của từng tư thế máy và transform đã cấu hình cho từng output
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: baselines, orientation
    │   │   │   │   │   │   └── orientation.rs         `rotate`: đổi hướng theo chu trình qua tám transform của output
    │   │   │   │   │   ├── runtime/                   Chạy worker xoay màn hình và áp hướng lên output
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: service, target
    │   │   │   │   │   │   ├── service.rs             `spawn`: chạy worker tự động xoay màn hình trên vòng lặp calloop
    │   │   │   │   │   │   └── target.rs              Áp hướng đã suy ra lên từng output qua port display, chỉ khi hướng thật sự thay đổi
    │   │   │   │   │   ├── controller.rs              `AutoRotate`: quyết định hướng màn hình mới khi cảm biến đổi đủ lâu, có ngưỡng chống rung ở ranh giới hai tư thế
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: controller, models, runtime
    │   │   │   │   ├── blur/                          Hiệu ứng làm mờ nền sau cửa sổ thuộc danh sách ứng dụng đã cấu hình
    │   │   │   │   │   ├── engine/                    Quyết định khi nào áp blur và chạy quá trình làm mờ
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: render, rules, tests
    │   │   │   │   │   │   ├── render.rs              `init_pipeline` và `render_blur`: khởi tạo pipeline blur và chạy làm mờ cho một khung hình
    │   │   │   │   │   │   ├── rules.rs               Luật áp blur theo ứng dụng và tiêu đề: danh sách ứng dụng bật/tắt, blur toàn cục và tải lại cấu hình
    │   │   │   │   │   │   └── tests.rs               Kiểm thử luật áp blur theo ứng dụng và tiêu đề của blur engine
    │   │   │   │   │   ├── models/                    Mô hình dữ liệu của blur
    │   │   │   │   │   │   ├── cache.rs               `BlurCache`: bộ đệm ảnh đã mờ theo kích thước để tránh làm mờ lại mỗi frame tĩnh
    │   │   │   │   │   │   ├── element.rs             `BlurRenderElement`: phần tử hiển thị của ảnh đã mờ của một cửa sổ hoặc lớp
    │   │   │   │   │   │   ├── engine.rs              `BlurEngine`: trạng thái của blur engine gồm pipeline và bộ đệm
    │   │   │   │   │   │   ├── gl_state.rs            `GlStateSnapshot`: chụp và khôi phục trạng thái GL quanh các lượt blur
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: cache, element, engine, gl_state, shaders
    │   │   │   │   │   │   └── shaders.rs             Các chương trình shader của blur: thu nhỏ, phóng to và ghép ảnh
    │   │   │   │   │   ├── pipeline/                  Các lượt làm mờ: thu nhỏ, làm mờ chính và phóng to
    │   │   │   │   │   │   ├── composite.rs           `run_blur` và `run_composite`: chạy lượt làm mờ chính và ghép ảnh đã mờ vào khung hình
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: composite, passes, projection, state
    │   │   │   │   │   │   ├── passes.rs              `BlurPassTarget` và `GlRect`: các lượt thu nhỏ và phóng to của pipeline blur
    │   │   │   │   │   │   ├── projection.rs          `project_rect_to_gl`: chiếu hình chữ nhật cần blur sang tọa độ GL, kể cả khi output đã xoay
    │   │   │   │   │   │   └── state.rs               `BlurPipeline`: chạy các lượt blur và bảo đảm kích thước texture giữa các lượt
    │   │   │   │   │   ├── shaders/                   Biên dịch mã GLSL cho các lượt blur
    │   │   │   │   │   │   ├── compile.rs             Biên dịch và liên kết các shader của blur, đặt tham số texture cho từng lượt
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: compile
    │   │   │   │   │   ├── config.rs                  `BlurParams`: tham số blur đọc và ghi từ `blur.toml`
    │   │   │   │   │   ├── element.rs                 Hiện thực phần tử hiển thị `BlurRenderElement` cho Smithay
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: config, element, engine, models, pipeline, shaders
    │   │   │   │   ├── input/                         Nhập liệu: bàn phím, chuột, cảm ứng và touchpad
    │   │   │   │   │   ├── keyboard/                  Xử lý phím từ thiết bị
    │   │   │   │   │   │   ├── filters.rs             Lọc phím theo thứ tự: chord của IME, phím thuộc IME rồi phím tắt hệ thống
    │   │   │   │   │   │   ├── focus.rs               `cycle_window_focus` và `focus_window`: chuyển focus giữa các cửa sổ bằng bàn phím
    │   │   │   │   │   │   ├── handler.rs             `handle_keyboard`: điểm vào xử lý một sự kiện phím từ thiết bị
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: filters, focus, handler, overlay_filter, shortcuts
    │   │   │   │   │   │   ├── overlay_filter.rs      Khi launcher hoặc switcher đang mở, phím đi về overlay tương ứng trước các handler khác
    │   │   │   │   │   │   └── shortcuts.rs           `check_key_shortcut`: tra phím tắt trong cấu hình đã nạp và thực thi lệnh hoặc thao tác cửa sổ tương ứng
    │   │   │   │   │   ├── models/                    Trạng thái thuần của bàn phím, con trỏ và cảm ứng
    │   │   │   │   │   │   ├── config.rs              `MouseConfig` và `TouchpadConfig`: cấu hình chuột và touchpad đã nạp từ cấu hình nhập
    │   │   │   │   │   │   ├── keyboard.rs            `KeyContext` và `ImeChordState`: phím đã nhấn, modifier đang giữ và trạng thái chord của bộ gõ
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: config, keyboard, pointer, touch
    │   │   │   │   │   │   ├── pointer.rs             `ButtonContext` và `ButtonForwarding`: trạng thái nút chuột và quyết định có chuyển nút bấm xuống client hay không
    │   │   │   │   │   │   └── touch.rs               `TouchSlotData`, `TouchGestureBuffer` và `OverlayTouchState`: dữ liệu của từng touch slot và bộ đệm cử chỉ cảm ứng
    │   │   │   │   │   ├── pointer/                   Xử lý chuột
    │   │   │   │   │   │   ├── button/                Xử lý nút chuột theo luồng bấm và nhả
    │   │   │   │   │   │   │   ├── flow/              Nhánh xử lý sau khi đã bấm chuột
    │   │   │   │   │   │   │   │   ├── handler.rs     `handle_pointer_button`: xử lý nút chuột theo luồng bấm rồi nhả
    │   │   │   │   │   │   │   │   ├── mod.rs         Khai báo các module con: handler, release
    │   │   │   │   │   │   │   │   └── release.rs     `release`: xử lý nhả nút sau khi đã bấm và hủy cử chỉ khi con trỏ trượt ra ngoài
    │   │   │   │   │   │   │   ├── press/             Nhánh xử lý lúc bấm chuột
    │   │   │   │   │   │   │   │   ├── handler.rs     `press`: điểm vào của nhánh xử lý lúc bấm chuột
    │   │   │   │   │   │   │   │   ├── layer.rs       Xử lý bấm chuột trên bề mặt layer-shell
    │   │   │   │   │   │   │   │   ├── mod.rs         Khai báo các module con: handler, layer, ui, window
    │   │   │   │   │   │   │   │   ├── ui.rs          Xử lý bấm chuột trên phần tử giao diện của chính compositor: launcher và switcher
    │   │   │   │   │   │   │   │   └── window.rs      Xử lý bấm chuột trên cửa sổ: bắt đầu kéo, bắt đầu đổi kích thước và nút trên titlebar
    │   │   │   │   │   │   │   ├── focus.rs           Cập nhật hover và focus của con trỏ theo cửa sổ hoặc lớp nằm dưới con trỏ
    │   │   │   │   │   │   │   └── mod.rs             Khai báo các module con: flow, focus, press
    │   │   │   │   │   │   ├── gesture/               Kéo cửa sổ và di chuyển con trỏ bằng chuột
    │   │   │   │   │   │   │   ├── drag.rs            Kéo cửa sổ và đổi kích thước cửa sổ bằng cách kéo chuột
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: drag, motion
    │   │   │   │   │   │   │   └── motion.rs          Di chuyển con trỏ tương đối và tuyệt đối, cập nhật hover trên overlay
    │   │   │   │   │   │   ├── config.rs              `configure_mouse`: áp cấu hình chuột lên thiết bị, gồm tốc độ và cuộn tự nhiên
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: button, config, gesture
    │   │   │   │   │   ├── touch/                     Điều phối cảm ứng
    │   │   │   │   │   │   ├── dispatch/              Nhận sự kiện cảm ứng và định tuyến theo từng điểm chạm
    │   │   │   │   │   │   │   ├── gesture_state.rs   Trạng thái cử chỉ của các điểm chạm đang hoạt động: bắt đầu, kết thúc và dọn dẹp khi hết điểm chạm
    │   │   │   │   │   │   │   ├── handlers.rs        Nhận từng sự kiện cảm ứng: chạm xuống, di chuyển, nhả, hủy và khung cảm ứng
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: gesture_state, handlers, overlay, window_touch, tests
    │   │   │   │   │   │   │   ├── overlay.rs         Xử lý cảm ứng khi lần chạm bắt đầu trên overlay của compositor
    │   │   │   │   │   │   │   ├── tests.rs           Kiểm thử xoay tọa độ cảm ứng ở hướng 90 độ của output
    │   │   │   │   │   │   │   └── window_touch.rs    Xử lý cảm ứng chạm xuống trên cửa sổ và hành động trên titlebar bằng cảm ứng
    │   │   │   │   │   │   ├── gesture/               Cử chỉ cảm ứng: kéo cửa sổ và kéo từ cạnh màn hình
    │   │   │   │   │   │   │   ├── drag.rs            Kéo cửa sổ và đổi kích thước cửa sổ bằng cảm ứng
    │   │   │   │   │   │   │   ├── edge_pull.rs       Nhận diện kéo từ cạnh màn hình để mở launcher hoặc switcher bằng cảm ứng
    │   │   │   │   │   │   │   ├── handlers.rs        Xử lý cử chỉ cảm ứng sau khi định tuyến: kéo cửa sổ, kéo từ cạnh và tổng hợp bấm giữa
    │   │   │   │   │   │   │   └── mod.rs             Khai báo các module con: drag, edge_pull, handlers
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: dispatch, gesture
    │   │   │   │   │   ├── touchpad/                  Xử lý touchpad: cuộn và cử chỉ nhiều ngón
    │   │   │   │   │   │   ├── config.rs              `configure_touchpad`: thêm, gỡ thiết bị touchpad và áp cấu hình lên thiết bị
    │   │   │   │   │   │   ├── gestures.rs            Cử chỉ pinch và giữ nguyên ngón trên touchpad
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: config, gestures, scroll, swipe
    │   │   │   │   │   │   ├── scroll.rs              Cuộn bằng touchpad, gồm áp dụng cuộn tự nhiên và kiểm thử đảo chiều cuộn
    │   │   │   │   │   │   └── swipe.rs               Vuốt touchpad: bắt đầu, cập nhật, kết thúc và phát lại cử chỉ đã vuốt
    │   │   │   │   │   ├── dispatch.rs                Định tuyến sự kiện đầu vào tới đúng handler và thực thi ý định cửa sổ suy ra từ phím, chuột và cảm ứng
    │   │   │   │   │   ├── drag_core.rs               `advance_window_drag` và `apply_window_resize`: lõi kéo di chuyển và đổi kích thước cửa sổ dùng chung cho chuột và cảm ứng
    │   │   │   │   │   ├── gestures.rs                Nhận diện quyết định cử chỉ từ dữ liệu đầu vào, gồm swipe của compositor và vuốt/chạm nhiều ngón của touchpad
    │   │   │   │   │   ├── keymap.rs                  Chuyển đổi khóa cứng xkb thành binding của domain để khớp phím, và chạy lệnh của phím tắt đã khớp
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: dispatch, drag_core, gestures, keyboard, keymap, models, pointer, touch, touchpad, transform
    │   │   │   │   │   └── transform.rs               `transform_absolute_position`: đổi tọa độ tuyệt đối của thiết bị nhập theo transform của output đang hoạt động
    │   │   │   │   ├── render/                        Dựng khung hình và các phần tử hiển thị
    │   │   │   │   │   ├── elements/                  Phần tử hiển thị của cửa sổ và của bề mặt layer-shell
    │   │   │   │   │   │   ├── layer.rs               `render_layer_surfaces`: tạo phần tử hiển thị cho các bề mặt layer-shell
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: layer, window, window_blur
    │   │   │   │   │   │   ├── window.rs              `render_window`: tạo phần tử hiển thị của một cửa sổ, gồm bo góc theo bán kính đã cấu hình
    │   │   │   │   │   │   └── window_blur.rs         `build_window_blur_element`: dựng phần tử blur phía sau một cửa sổ
    │   │   │   │   │   ├── models/                    Mô hình dữ liệu của render
    │   │   │   │   │   │   ├── elements.rs            Các kiểu phần tử hiển thị dùng sẵn: bề mặt bị giới hạn, lớp đã co theo tỉ lệ và vùng bị dock cắt
    │   │   │   │   │   │   ├── frame.rs               `FrameContext`: ngữ cảnh của một khung hình đang được dựng trong compositor
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: elements, frame
    │   │   │   │   │   ├── buffer.rs                  `render_pixels`: vẽ trực tiếp các pixel của buffer vào khung hình tổng hợp
    │   │   │   │   │   ├── frame.rs                   `compose_frame`: dựng một khung hình đầy đủ theo thứ tự cửa sổ, layer-shell, blur rồi overlay
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: buffer, elements, frame, models
    │   │   │   │   ├── wayland/                       Giao thức Wayland và clipboard của compositor
    │   │   │   │   │   ├── models/                    Mô hình clipboard và runtime Wayland
    │   │   │   │   │   │   ├── clipboard.rs           `ClipboardState`: nhớ mục clipboard đã chọn và chụp nội dung clipboard bất đồng bộ khi cần
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: clipboard, runtime
    │   │   │   │   │   │   └── runtime.rs             `WaylandRuntime` và `SeatRuntime`: gom display handle, seat, popup manager và trạng thái giao thức
    │   │   │   │   │   ├── protocols/                 Các giao thức Wayland do compositor cung cấp
    │   │   │   │   │   │   ├── delegates/             Các delegate giao thức dùng chung của compositor
    │   │   │   │   │   │   │   ├── basic/             Seat và selection cơ bản của giao thức
    │   │   │   │   │   │   │   │   ├── mod.rs         Khai báo các module con: seat, selection
    │   │   │   │   │   │   │   │   ├── seat.rs        `seat_state`: trạng thái seat gồm bàn phím, chuột, cảm ứng, con trỏ và touch slot
    │   │   │   │   │   │   │   │   └── selection.rs   Selection và clipboard giữa các client Wayland của seat
    │   │   │   │   │   │   │   ├── text_input/        Text-input v3 nối với bộ gõ trong `libs/ime`
    │   │   │   │   │   │   │   │   ├── dispatch.rs    Dispatch giao thức text-input v3: xử lý bind và các yêu cầu của đối tượng text input
    │   │   │   │   │   │   │   │   ├── events.rs      Tạo sự kiện preedit/commit cho text-input, gồm vị trí con trỏ preedit và đánh dấu nội dung nhạy cảm như mật khẩu
    │   │   │   │   │   │   │   │   ├── handler.rs     `CompositorTextInputState`: vòng đời text-input v3 theo focus, áp preedit/commit lên client đang focus
    │   │   │   │   │   │   │   │   └── mod.rs         Khai báo các module con: dispatch, events, handler
    │   │   │   │   │   │   │   └── mod.rs             Khai báo các module con: basic, text_input
    │   │   │   │   │   │   ├── xdg_shell/             Cửa sổ xdg-shell: vòng đời và yêu cầu kích thước của cửa sổ
    │   │   │   │   │   │   │   ├── commit.rs          `handle_commit`: xử lý commit của một cửa sổ xdg-shell
    │   │   │   │   │   │   │   ├── handler.rs         Vòng đời cửa sổ xdg-shell: toplevel mới, metadata của cửa sổ và quan hệ cửa sổ cha
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: commit, handler, window_ops
    │   │   │   │   │   │   │   └── window_ops.rs      Yêu cầu cửa sổ của xdg-shell: di chuyển, đổi kích thước, phóng to, thu nhỏ và toàn màn hình
    │   │   │   │   │   │   ├── compositor.rs          Tạo global compositor/surface, xử lý commit buffer và nhận surface mới từ client Wayland
    │   │   │   │   │   │   ├── layer_shell.rs         Hỗ trợ layer-shell cho shell: bề mặt các lớp, màn hình khóa và hiệu ứng vào của màn hình khóa
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: compositor, delegates, layer_shell, xdg_decoration, xdg_shell
    │   │   │   │   │   │   └── xdg_decoration.rs      Trang trí cửa sổ phía client/server theo giao thức xdg-decoration
    │   │   │   │   │   ├── clipboard.rs               `preferred_mime`: chọn định dạng clipboard ưu tiên, ưu tiên các loại text đã biết
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: clipboard, models, protocols
    │   │   │   │   ├── window/                        Vòng đời cửa sổ và tương tác với cửa sổ
    │   │   │   │   │   ├── animation/                 Hoạt ảnh mở, đóng, thu nhỏ và khôi phục của cửa sổ
    │   │   │   │   │   │   ├── frame.rs               `window_animation_frame`: tính hình chữ nhật của cửa sổ tại một thời điểm của hoạt ảnh bằng nội suy giữa hai đầu
    │   │   │   │   │   │   ├── implementation.rs      `render_animated_window`: vẽ cửa sổ đang trong hoạt ảnh, áp scale và alpha lên phần tử hiển thị
    │   │   │   │   │   │   ├── lifecycle.rs           Bắt đầu và hủy các hoạt ảnh mở, đóng, thu nhỏ và khôi phục của cửa sổ
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: frame, implementation, lifecycle
    │   │   │   │   │   ├── hit_test/                  Kiểm tra một điểm thuộc cửa sổ, frame hay bề mặt lớp nào
    │   │   │   │   │   │   ├── frame/                 Kiểm tra điểm trên frame của cửa sổ và trên bề mặt lớp
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: surface, titlebar
    │   │   │   │   │   │   │   ├── surface.rs         `surface_under` và `layer_under`: tìm bề mặt cửa sổ hoặc bề mặt lớp nằm dưới một điểm
    │   │   │   │   │   │   │   └── titlebar.rs        `frame_input` và `hit_test`: kiểm tra một điểm thuộc frame, titlebar hay nút nào của cửa sổ
    │   │   │   │   │   │   ├── window/                Kiểm tra điểm trên cửa sổ, viền cửa sổ và vùng bị cửa sổ khác che
    │   │   │   │   │   │   │   ├── border.rs          `window_border_under`: kiểm tra điểm thuộc viền cửa sổ để đổi kích thước, vùng titlebar và quan hệ che khuất của frame
    │   │   │   │   │   │   │   ├── border_tests.rs    Kiểm thử nhận diện dải viền đổi kích thước ở trong và ngoài frame của cửa sổ
    │   │   │   │   │   │   │   ├── lookup.rs          `window_under`: tìm cửa sổ nằm trên cùng tại một điểm cho trước
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: border, lookup, occlusion
    │   │   │   │   │   │   │   └── occlusion.rs       `is_occluded`: kiểm tra một điểm của cửa sổ có bị cửa sổ phía trên che khuất hay không
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: frame, window
    │   │   │   │   │   ├── models/                    Mô hình dữ liệu của cửa sổ
    │   │   │   │   │   │   ├── animation.rs           `WindowAnimation` và `GeometryTransition`: mô hình hoạt ảnh hình học của cửa sổ
    │   │   │   │   │   │   ├── interaction.rs         `MoveState` và `ResizeState`: trạng thái kéo di chuyển và đổi kích thước cửa sổ đang diễn ra
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: animation, interaction, registry, titlebar
    │   │   │   │   │   │   ├── registry.rs            `WindowRegistry`: danh sách cửa sổ đang map, cửa sổ đang hoạt động và thao tác đưa cửa sổ lên trên cùng
    │   │   │   │   │   │   └── titlebar.rs            `PaintStyle` và `Controls`: kiểu vẽ và tập nút của titlebar phía server
    │   │   │   │   │   ├── registry/                  Sổ đăng ký cửa sổ đang mở và con trỏ của cửa sổ
    │   │   │   │   │   │   ├── cursor_impl/           Con trỏ của cửa sổ: nạp icon và vẽ con trỏ
    │   │   │   │   │   │   │   ├── handler.rs         Nạp và đăng ký icon con trỏ của cửa sổ theo theme, gồm các frame con trỏ tải sẵn
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: handler, models, render
    │   │   │   │   │   │   │   ├── models.rs          `Cursor`: mô hình con trỏ của cửa sổ gồm icon hiện tại và kích thước
    │   │   │   │   │   │   │   └── render.rs          `element`: tạo phần tử hiển thị con trỏ của cửa sổ tại một thời điểm
    │   │   │   │   │   │   ├── protocol/              Metadata và icon con trỏ theo giao thức của cửa sổ
    │   │   │   │   │   │   │   ├── cursor.rs          `resize_cursor_icon`: đổi kích thước icon con trỏ theo hướng của cạnh cửa sổ, kèm kiểm thử
    │   │   │   │   │   │   │   ├── metadata.rs        Sổ metadata giao thức của cửa sổ theo app id, tiêu đề và tiến trình
    │   │   │   │   │   │   │   └── mod.rs             Khai báo các module con: cursor, metadata
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: cursor_impl, protocol, tests
    │   │   │   │   │   │   └── tests.rs               Kiểm thử của `registry`
    │   │   │   │   │   ├── sizing/                    Tính kích thước được cấp cho cửa sổ khi đổi kích thước hoặc phóng to
    │   │   │   │   │   │   ├── implementation.rs      Chuyển đổi điểm, kích thước và hình chữ nhật giữa kiểu thuần của domain và kiểu của Smithay
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: implementation
    │   │   │   │   │   ├── titlebar/                  Titlebar phía server do chính compositor vẽ
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: paint, renderer, theme
    │   │   │   │   │   │   ├── paint.rs               Vẽ nền và các nút của titlebar phía server bằng các lệnh vẽ của renderer
    │   │   │   │   │   │   ├── renderer.rs            `render`: vẽ titlebar phía server thành buffer và tải buffer lên phần tử hiển thị
    │   │   │   │   │   │   └── theme.rs               `current_color`: lấy màu đại diện của cửa sổ từ buffer dmabuf hoặc shm để tô titlebar theo màu đó
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: animation, hit_test, models, ops, registry, sizing, state_data, titlebar, windows
    │   │   │   │   │   ├── ops.rs                     Các thao tác cửa sổ: dọn dẹp cửa sổ đã đóng, đưa lên trên cùng, tìm cửa sổ và lấy thông tin cửa sổ đang hoạt động
    │   │   │   │   │   ├── state_data.rs              `WindowStateData`: dữ liệu gắn với từng cửa sổ và cách lấy hoặc khóa dữ liệu đó
    │   │   │   │   │   └── windows.rs                 `default_position`, `maximize_target` và `restore_target`: vị trí mặc định, hình học khi phóng to và hình học khi khôi phục của cửa sổ
    │   │   │   │   └── mod.rs                         Khai báo các module con: auto_rotate, blur, input, render, wayland, window
    │   │   │   ├── overlays/                          Các bề mặt giao diện do compositor tự vẽ trong cùng tiến trình, không phải cửa sổ GTK
    │   │   │   │   ├── capture/                       Lớp chụp ảnh toàn màn hình để chọn vùng chụp
    │   │   │   │   │   ├── implementation.rs          Chuyển đổi dữ liệu ảnh chụp RGBA và ma trận biến đổi tọa độ vùng chọn, kèm kiểm thử chuyển đổi
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: implementation, render, save, state, transform
    │   │   │   │   │   ├── render.rs                  `capture_screen`: đọc framebuffer và chụp ảnh toàn màn hình hiện tại
    │   │   │   │   │   ├── save.rs                    Lưu bản xem trước của ảnh chụp ra file và mở trình sửa ảnh chụp trên ảnh vừa chụp
    │   │   │   │   │   ├── state.rs                   `CaptureState`: yêu cầu chụp đang chờ và phiên chụp hiện tại của lớp capture
    │   │   │   │   │   └── transform.rs               `transform_matrix`: biến đổi tọa độ vùng chọn sang tọa độ trong ảnh chụp
    │   │   │   │   ├── edge_gesture/                  Chỉ báo kéo từ cạnh màn hình bằng cảm ứng
    │   │   │   │   │   ├── geometry.rs                Hình học của đường cong kéo từ cạnh màn hình và vùng overlay tương ứng
    │   │   │   │   │   ├── geometry_tests.rs          Kiểm thử trích xuất hình dạng kéo từ cạnh trái và cạnh phải của màn hình
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: geometry, render, state
    │   │   │   │   │   ├── render.rs                  `render`: vẽ chỉ báo kéo từ cạnh màn hình theo hình học đã tính
    │   │   │   │   │   └── state.rs                   `EdgeGestureOverlay`: trạng thái của lần kéo từ cạnh màn hình đang diễn ra
    │   │   │   │   ├── launcher/                      Trình khởi chạy ứng dụng toàn màn hình của compositor
    │   │   │   │   │   ├── models/                    Mô hình trạng thái của launcher
    │   │   │   │   │   │   ├── input.rs               Trạng thái đóng/mở và điều hướng bằng phím của launcher
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: input, search, state
    │   │   │   │   │   │   ├── search.rs              Các thao tác tìm kiếm trên mô hình launcher: nhập chữ, di chuyển lựa chọn, thoát tìm kiếm và kích hoạt kết quả
    │   │   │   │   │   │   └── state.rs               `LauncherState`: trạng thái launcher gồm panel, độ trượt khi mở/đóng và khóa đệm của nền mờ
    │   │   │   │   │   ├── search/                    Tìm kiếm ứng dụng trong launcher
    │   │   │   │   │   │   ├── draw/                  Vẽ panel và kết quả tìm kiếm bằng Cairo
    │   │   │   │   │   │   │   ├── badge.rs           `draw_badge`: vẽ huy hiệu trên một kết quả tìm kiếm của launcher
    │   │   │   │   │   │   │   ├── implementation.rs  Vẽ panel của launcher bằng Cairo, gồm đặt font, căn đường cơ chữ và kiểm thử vẽ panel phẳng
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: badge, implementation, panel, results
    │   │   │   │   │   │   │   ├── panel.rs           `draw_panel` và `draw_input`: vẽ panel tìm kiếm và ô nhập chữ của launcher
    │   │   │   │   │   │   │   └── results.rs         `draw_results`: vẽ các hàng kết quả tìm kiếm của launcher
    │   │   │   │   │   │   ├── index/                 Lập chỉ mục ứng dụng và file để tìm kiếm
    │   │   │   │   │   │   │   ├── handler.rs         `build_results`: lập chỉ mục `.desktop` và xếp hạng kết quả theo độ khớp của từ khóa tìm kiếm
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: handler, models
    │   │   │   │   │   │   │   └── models.rs          `FileIndex`: lập chỉ mục file và ứng dụng để tìm kiếm trong launcher
    │   │   │   │   │   │   ├── state/                 Trạng thái lựa chọn của tìm kiếm trong launcher
    │   │   │   │   │   │   │   ├── handler.rs         `sync`: đồng bộ lựa chọn của tìm kiếm với danh sách kết quả, di chuyển lựa chọn và kích hoạt kết quả đã chọn
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: handler, models
    │   │   │   │   │   │   │   └── models.rs          `SearchState`: trạng thái tìm kiếm gồm chữ đã gõ, con trỏ và vùng chọn chữ
    │   │   │   │   │   │   ├── text/                  Mô hình và sửa chữ trong ô tìm kiếm của launcher
    │   │   │   │   │   │   │   ├── edit.rs            Sửa chữ trong ô tìm kiếm: chèn, xóa lùi, xóa tại con trỏ, xóa theo từ và di chuyển con trỏ
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: edit, model, words, tests
    │   │   │   │   │   │   │   ├── model.rs           `SearchText`: mô hình chữ trong ô tìm kiếm của launcher gồm con trỏ và vùng chọn
    │   │   │   │   │   │   │   ├── tests.rs           Kiểm thử sửa chữ UTF-8, thay vùng chọn khi chèn và di chuyển con trỏ theo từ
    │   │   │   │   │   │   │   └── words.rs           Tìm ranh giới từ trong chữ của ô tìm kiếm để xóa và di chuyển con trỏ theo từ
    │   │   │   │   │   │   ├── buffer.rs              Vùng đệm của panel tìm kiếm và vẽ pixel cho nền mờ của launcher
    │   │   │   │   │   │   ├── layout.rs              `SearchLayout`: tính hình học của các hàng kết quả và xác định hàng tại một điểm
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: buffer, draw, index, layout, models, state, text
    │   │   │   │   │   │   └── models.rs              `SearchItem` và `SearchRegion`: một kết quả tìm kiếm và vùng panel của launcher
    │   │   │   │   │   ├── state/                     Trạng thái hiển thị và bề mặt của launcher
    │   │   │   │   │   │   ├── context.rs             `SurfaceContext`: ngữ cảnh bề mặt dùng khi vẽ launcher, gồm renderer, tỉ lệ, kích thước màn hình và vùng tìm kiếm
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: context, render, surface
    │   │   │   │   │   │   ├── render.rs              `render`: vẽ launcher theo trạng thái và ngữ cảnh bề mặt hiện tại
    │   │   │   │   │   │   └── surface.rs             `render_search` và `collect_elements`: thu thập các phần tử hiển thị của launcher và của tìm kiếm
    │   │   │   │   │   ├── backdrop.rs                Nền mờ phía sau launcher, gồm vùng đệm, vùng vật lý và mức tối dần về phía mép
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: backdrop, models, render, render_tests, search, state
    │   │   │   │   │   ├── render.rs                  `draw_scene`: vẽ cảnh launcher gồm icon và nhãn của ứng dụng
    │   │   │   │   │   └── render_tests.rs            Kiểm thử vẽ launcher: rút gọn chữ quá dài thành dấu ba chấm và vẽ nền mờ gradient
    │   │   │   │   ├── switcher/                      Trình chuyển cửa sổ kiểu Alt-Tab của compositor
    │   │   │   │   │   ├── element/                   Các phần tử hiển thị của switcher: nền mờ, vùng chính và preview
    │   │   │   │   │   │   ├── backdrop.rs            Phần tử nền mờ phía sau switcher
    │   │   │   │   │   │   ├── foreground.rs          Phần tử vùng chính của switcher chứa capsule và các preview cửa sổ
    │   │   │   │   │   │   ├── implementation.rs      `render`: dựng các phần tử của switcher, kèm kiểm thử bố cục gồm capsule, preview và vùng kẹp trong màn hình
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: backdrop, foreground, implementation, preview
    │   │   │   │   │   │   └── preview.rs             `elements` và `render_window_preview`: phần tử xem trước thu nhỏ của từng cửa sổ trong switcher
    │   │   │   │   │   ├── models/                    Mô hình và hình học của switcher
    │   │   │   │   │   │   ├── geometry.rs            `Rect` và `SwitcherLayout`: hình học của stage switcher gồm capsule và preview
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: geometry, switcher, switcher_tests
    │   │   │   │   │   │   ├── switcher.rs            `AltTabSwitcher` và `SwitcherOverlay`: trạng thái switcher gồm danh sách cửa sổ, lựa chọn trực quan và tiến trình stage
    │   │   │   │   │   │   └── switcher_tests.rs      Kiểm thử chuyển vòng trực tiếp tới icon đầu hoặc cuối trong switcher khi cuộn quá cuối danh sách
    │   │   │   │   │   ├── state/                     Trạng thái lựa chọn và vuốt chuyển trong switcher
    │   │   │   │   │   │   ├── handler.rs             `cycle_alt_tab`: chuyển lựa chọn cửa sổ kiểu Alt-Tab sang cửa sổ kế tiếp hoặc trước đó
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: handler, scrub
    │   │   │   │   │   │   └── scrub.rs               Vuốt để chuyển lựa chọn trong switcher: bắt đầu vuốt, vuốt qua danh sách và xác nhận lựa chọn
    │   │   │   │   │   ├── app.rs                     `scrub_index`: tính chỉ số cửa sổ khi vuốt ngang qua danh sách trong switcher, có chuyển vòng cuối đầu
    │   │   │   │   │   ├── draw.rs                    `draw_app_badge`: vẽ huy hiệu ứng dụng trên switcher, kèm kiểm thử vẽ pixbuf icon bằng Cairo
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: app, draw, element, models, render, state
    │   │   │   │   │   └── render.rs                  `compute_layout` và `draw_switcher_foreground`: tính bố cục và vẽ vùng chính của switcher
    │   │   │   │   └── mod.rs                         Khai báo các module con: capture, edge_gesture, launcher, switcher
    │   │   │   ├── platform/                          Backend udev/DRM chạy trực tiếp trên phần cứng qua libseat
    │   │   │   │   ├── gpu/                           Khởi tạo GPU và tạo bề mặt EGL/GBM
    │   │   │   │   │   ├── init.rs                    `open_gpu` và `scan_and_init_gpu`: mở GPU khả dụng và khởi tạo renderer trên GPU đó
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: init, surfaces
    │   │   │   │   │   └── surfaces.rs                `build_surfaces`: tạo các bề mặt EGL/GBM cho GPU đã chọn
    │   │   │   │   ├── models/                        Trạng thái thiết bị, GPU và render của backend
    │   │   │   │   │   ├── device.rs                  `UdevSession`, `UdevDrmCompositor` và `SurfaceData`: trạng thái phiên udev, compositor DRM và bề mặt render
    │   │   │   │   │   ├── gpu.rs                     `GpuInitResult` và `GpuActivation`: kết quả khởi tạo GPU và lần kích hoạt GPU của backend
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: device, gpu, render
    │   │   │   │   │   └── render.rs                  `FrameRenderContext`: ngữ cảnh render của một frame ở backend udev/DRM
    │   │   │   │   ├── runtime/                       Vận hành backend: ngữ cảnh, nguồn sự kiện, khởi tạo và vòng render
    │   │   │   │   │   ├── context.rs                 `claim_seat`: chiếm seat từ libseat để lấy quyền điều khiển thiết bị và màn hình
    │   │   │   │   │   ├── handler.rs                 Đăng ký các nguồn thông báo của phiên libseat, của DRM và của monitor udev
    │   │   │   │   │   ├── init.rs                    `init`: mở phiên libseat, liệt kê thiết bị, chọn GPU và khởi tạo backend udev
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: context, handler, init, render
    │   │   │   │   │   └── render.rs                  `render_frame` và `setup_render_loop`: vòng render của backend gồm hẹn giờ frame và scanout trực tiếp khi buffer phù hợp
    │   │   │   │   ├── frame.rs                       `begin_frame`, `send_frames` và `end_frame`: nhịp frame của backend, chờ frame được cấp và gửi frame đã vẽ
    │   │   │   │   └── mod.rs                         Khai báo các module con: frame, gpu, models, runtime
    │   │   │   ├── ports/                             Các trait nội bộ của runtime compositor, tách khỏi port của application
    │   │   │   │   ├── input.rs                       `InputContext`, `SeatSink`, `HitTestQuery` và `WindowControl`: các trait nội bộ để handler nhập liệu thao tác trạng thái mà không phụ thuộc trực tiếp toàn bộ `BabydraState`
    │   │   │   │   ├── mod.rs                         Khai báo các module con: input, system
    │   │   │   │   └── system.rs                      `SystemActions`, `OverlayBridge` và `RotationTarget`: các trait hệ thống nội bộ của runtime compositor
    │   │   │   └── mod.rs                             Khai báo các module con: app, modules, overlays, platform, ports
    │   │   ├── ipc/                                   Router của bus IPC phía compositor trên Unix socket
    │   │   │   ├── router/                            Định tuyến, phát tin và vòng đời peer của bus
    │   │   │   │   ├── delivery.rs                    Phát tin cho từng subscriber, giữ tin retained mới nhất theo topic cùng thời gian sống và hết hạn yêu cầu đang chờ
    │   │   │   │   ├── forwarding.rs                  Định tuyến request, response và event tới đúng peer đích theo `Target`
    │   │   │   │   ├── lifecycle.rs                   Vòng đời peer: xử lý Hello, chiếm tên, trả Welcome kèm peer hiện có và dọn topic retained của peer đã rời
    │   │   │   │   ├── mod.rs                         Khai báo các module con: delivery, forwarding, lifecycle, routing, state
    │   │   │   │   ├── routing.rs                     `route`: quyết định đích cuối của một frame và kiểm tra frame trước khi định tuyến
    │   │   │   │   └── state.rs                       `Router` và `Pending`: bảng peer, đăng ký theo tên, topic đã đăng ký và yêu cầu đang chờ phản hồi
    │   │   │   ├── tests/                             Kiểm thử của router IPC
    │   │   │   │   ├── common.rs                      Helper chung cho kiểm thử IPC: tạo kết nối và frame mẫu
    │   │   │   │   ├── connection.rs                  Kiểm thử đọc frame, hàng đợi gửi và peer đóng kết nối của IPC
    │   │   │   │   ├── delivery.rs                    Kiểm thử phát tin theo topic, retained, hết hạn của yêu cầu đang chờ và xả tin ngoại tuyến khi Hello
    │   │   │   │   ├── mod.rs                         Khai báo các module con: common, connection, delivery, routing, sender
    │   │   │   │   ├── routing.rs                     Kiểm thử định tuyến request/response, tên peer trùng, phiên bản frame và frame đầu tiên không phải Hello
    │   │   │   │   └── sender.rs                      Kiểm thử `BusSender` gửi retained kèm thời hạn sống và các frame điều khiển
    │   │   │   ├── connection.rs                      `Connection`: một kết nối tới một peer, đọc frame theo dòng và giữ hàng đợi gửi đi
    │   │   │   ├── mod.rs                             Khai báo các module con: connection, router, sender, tests
    │   │   │   └── sender.rs                          `BusSender`: mặt gửi mà compositor dùng (`request`, `respond`, `publish`, `publish_retained`, `subscribe`, `shutdown`)
    │   │   ├── tools/                                 Các công cụ GTK chạy độc lập theo tham số dòng lệnh, không mở compositor
    │   │   │   ├── screenshot/                        Trình sửa ảnh chụp, mở bằng `--screenshot-editor`
    │   │   │   │   ├── canvas/                        Bề mặt vẽ và chọn vùng của trình sửa ảnh chụp
    │   │   │   │   │   ├── handler/                   Xử lý kéo, bấm và hoàn tất chọn vùng trên canvas
    │   │   │   │   │   │   ├── click.rs               `setup_click`: xử lý bấm chuột trên canvas của trình sửa ảnh chụp
    │   │   │   │   │   │   ├── commit.rs              `finish_drag`: hoàn tất thao tác kéo trên canvas của trình sửa ảnh chụp
    │   │   │   │   │   │   ├── drag.rs                `setup_drag`: bắt đầu và cập nhật thao tác kéo chọn vùng trên canvas
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: click, commit, drag, setup
    │   │   │   │   │   │   └── setup.rs               Lắp các cử chỉ kéo và bấm cho canvas của trình sửa ảnh chụp
    │   │   │   │   │   ├── render/                    Vẽ canvas, chú thích, lớp phủ và bản xem trước của vùng đã chọn
    │   │   │   │   │   │   ├── annotations.rs         Vẽ chú thích và vùng làm mờ trên canvas của trình sửa ảnh chụp
    │   │   │   │   │   │   ├── cache.rs               Bề mặt đệm của canvas: vẽ lại đệm, làm mới đệm và sao chép đệm lên canvas
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: annotations, cache, overlays, preview, renderer
    │   │   │   │   │   │   ├── overlays.rs            Vẽ lớp phủ tối và viền vùng chọn trên canvas của trình sửa ảnh chụp
    │   │   │   │   │   │   ├── preview.rs             `render_preview`: vẽ bản xem trước của vùng ảnh chụp đang sửa
    │   │   │   │   │   │   └── renderer.rs            `draw_editor_canvas`: vẽ toàn bộ canvas của trình sửa ảnh chụp
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: handler, render
    │   │   │   │   ├── handle/                        Lưu ảnh đã sửa và sao chép ảnh vào clipboard
    │   │   │   │   │   ├── clipboard.rs               `copy_to_clipboard`: sao chép ảnh đã sửa vào clipboard và thông báo đã sao chép
    │   │   │   │   │   ├── drawing_handler.rs         Xử lý lưu ảnh đã sửa: cắt vùng đã chọn, co theo kích thước vẽ và kích hoạt lưu
    │   │   │   │   │   ├── drawing_render.rs          Vẽ nét tự do và hình khối lên ảnh chụp theo kiểu nét đã chọn
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: clipboard, drawing_handler, drawing_render
    │   │   │   │   ├── models/                        Mô hình của trình sửa ảnh chụp và thanh công cụ của nó
    │   │   │   │   │   ├── editor.rs                  `EditorState` và bộ đệm lớp của trình sửa ảnh chụp
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: editor, toolbar
    │   │   │   │   │   └── toolbar.rs                 `ToolbarContext` và `ToolbarParts`: ngữ cảnh và các phần của thanh công cụ sửa ảnh chụp
    │   │   │   │   ├── popovers/                      Popover chọn màu, độ rộng nét và hình khối cho công cụ vẽ
    │   │   │   │   │   ├── color.rs                   `create_color_popover`: popover chọn màu và độ rộng nét cho công cụ vẽ
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: color, shape
    │   │   │   │   │   └── shape.rs                   `create_shape_popover`: popover chọn hình khối cho công cụ vẽ
    │   │   │   │   ├── render/                        Vẽ cửa sổ và thanh công cụ của trình sửa ảnh chụp
    │   │   │   │   │   ├── buttons.rs                 Các nút thanh công cụ và dấu phân cách trong trình sửa ảnh chụp
    │   │   │   │   │   ├── color.rs                   `build`: dựng phần chọn màu của thanh công cụ sửa ảnh chụp
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: buttons, color, toolbar, tools, window
    │   │   │   │   │   ├── toolbar.rs                 Dựng thanh công cụ và nối các nút hành động của trình sửa ảnh chụp
    │   │   │   │   │   ├── tools.rs                   `wire`: nối các công cụ vẽ của thanh công cụ với canvas
    │   │   │   │   │   └── window.rs                  `build_editor_ui`: cửa sổ trình sửa ảnh chụp và canvas của nó
    │   │   │   │   ├── handler.rs                     `setup_editor_keys`: nối phím tắt cho trình sửa ảnh chụp
    │   │   │   │   ├── launch.rs                      `open_editor`: mở trình sửa ảnh chụp trên một file ảnh cho trước
    │   │   │   │   └── mod.rs                         Khai báo các module con: canvas, handle, handler, launch, models, popovers, render
    │   │   │   ├── settings/                          Ứng dụng Settings, mở bằng `--settings`
    │   │   │   │   ├── chrome/                        Khung cửa sổ, sidebar và ngăn xếp trang của Settings
    │   │   │   │   │   ├── icons.rs                   `build_nav_icon`: dựng icon điều hướng cho sidebar của Settings
    │   │   │   │   │   ├── mod.rs                     Khai báo các module con: icons, pages, placeholder, sidebar, window
    │   │   │   │   │   ├── pages.rs                   `build_stack`: chồng các trang Settings và bọc từng trang trong vùng cuộn
    │   │   │   │   │   ├── placeholder.rs             `build_placeholder_page`: trang dự phòng cho mục Settings chưa có nội dung thật
    │   │   │   │   │   ├── sidebar.rs                 `build_sidebar`: sidebar điều hướng của Settings với các nút chọn trang
    │   │   │   │   │   └── window.rs                  `open` và `build_window`: cửa sổ chính của Settings
    │   │   │   │   ├── sections/                      Các mục cài đặt của Settings
    │   │   │   │   │   ├── connectivity/              Mục kết nối của Settings: Wi-Fi, Bluetooth, VPN và bảo mật
    │   │   │   │   │   │   ├── bluetooth/             Trang Bluetooth của Settings
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: page, polling, rows
    │   │   │   │   │   │   │   ├── page.rs            `build_bluetooth`: trang Bluetooth của Settings
    │   │   │   │   │   │   │   ├── polling.rs         Đọc trạng thái Bluetooth định kỳ và làm mới trang Bluetooth theo nhịp đọc
    │   │   │   │   │   │   │   └── rows.rs            Danh sách thiết bị Bluetooth và hàng dự phòng khi chưa có thiết bị nào được tìm thấy
    │   │   │   │   │   │   ├── security/              Trang bảo mật của Settings: chứng chỉ CA và hosts
    │   │   │   │   │   │   │   ├── certificates.rs    Trang chứng chỉ CA của Settings: thẻ chứng chỉ và tải lại danh sách chứng chỉ
    │   │   │   │   │   │   │   ├── hosts.rs           Trang hosts của Settings: đọc file hosts của hệ thống
    │   │   │   │   │   │   │   └── mod.rs             Khai báo các module con: certificates, hosts
    │   │   │   │   │   │   ├── wifi/                  Trang Wi-Fi của Settings
    │   │   │   │   │   │   │   ├── actions.rs         Phần đầu trang Wi-Fi, thanh nhập mật khẩu và widget hành động cho một mạng Wi-Fi
    │   │   │   │   │   │   │   ├── list.rs            `populate_wifi_list`: đổ danh sách mạng Wi-Fi quét được vào trang Wi-Fi
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: actions, list, page, rows
    │   │   │   │   │   │   │   ├── page.rs            `build_wifi`: trang Wi-Fi của Settings
    │   │   │   │   │   │   │   └── rows.rs            Hàng mạng Wi-Fi và tiêu đề nhóm theo loại mạng trong trang Wi-Fi
    │   │   │   │   │   │   ├── mod.rs                 Khai báo các module con: bluetooth, security, vpn, vpn_card, wifi
    │   │   │   │   │   │   ├── vpn.rs                 `build_vpn`: trang VPN của Settings kèm tải lại danh sách kết nối VPN
    │   │   │   │   │   │   └── vpn_card.rs            `build_vpn_card`: thẻ của một kết nối VPN trong trang VPN
    │   │   │   │   │   ├── personalization/           Mục cá nhân hóa của Settings
    │   │   │   │   │   │   ├── appearance/            Trang appearance của Settings
    │   │   │   │   │   │   │   ├── grid.rs            Trường dropdown và lưới tĩnh dùng trong trang appearance của Settings
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: grid, page, pickers, pictures, theme_grid
    │   │   │   │   │   │   │   ├── page.rs            `build_appearance`: trang appearance của Settings
    │   │   │   │   │   │   │   ├── pickers.rs         Nối nút chọn hình nền và nút chọn avatar trong trang appearance
    │   │   │   │   │   │   │   ├── pictures.rs        Liệt kê ảnh tĩnh làm hình nền, đặt hình nền hoặc avatar từ đường dẫn và dựng ảnh thu nhỏ bìa
    │   │   │   │   │   │   │   └── theme_grid.rs      `build_theme_grid`: lưới chọn theme sáng/tối trong trang appearance
    │   │   │   │   │   │   ├── display/               Trang display của Settings
    │   │   │   │   │   │   │   ├── card.rs            `build_monitor_card`: thẻ thông tin của một màn hình trong trang display
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: card, page
    │   │   │   │   │   │   │   └── page.rs            `build_display`: trang display của Settings
    │   │   │   │   │   │   ├── general/               Mục general của Settings: clipboard và hiệu ứng âm thanh
    │   │   │   │   │   │   │   ├── clipboard.rs       `build_clipboard`: mục clipboard trong trang general của Settings
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: clipboard, sound_effects
    │   │   │   │   │   │   │   └── sound_effects.rs   Mục hiệu ứng âm thanh của Settings, kèm huy hiệu thông báo trên hàng cài đặt
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: appearance, display, general
    │   │   │   │   │   ├── system/                    Mục hệ thống của Settings
    │   │   │   │   │   │   ├── apps/                  Trang apps của Settings: cài và gỡ ứng dụng/gói
    │   │   │   │   │   │   │   ├── handler/           Xử lý hành động và tải dữ liệu cho trang apps
    │   │   │   │   │   │   │   │   ├── actions.rs     `wire_actions`: nối các nút hành động trên danh sách ứng dụng và gói phần mềm
    │   │   │   │   │   │   │   │   ├── console.rs     Nối ô nhập console của trang apps và cập nhật tiến độ tác vụ cài/gỡ chạy trên luồng nền
    │   │   │   │   │   │   │   │   ├── mod.rs         Khai báo các module con: actions, console, widgets
    │   │   │   │   │   │   │   │   └── widgets.rs     `AppsWidgets`: các widget của trang apps và tải danh sách ứng dụng/gói bất đồng bộ
    │   │   │   │   │   │   │   ├── view/              Giao diện của trang apps
    │   │   │   │   │   │   │   │   ├── console.rs     Lớp phủ console của trang apps: dựng vùng console, nút hành động và hàng dự phòng khi danh sách trống
    │   │   │   │   │   │   │   │   ├── dialog.rs      `PasswordDialog`: hộp thoại nhập mật khẩu xác thực cho tác vụ cài/gỡ ứng dụng
    │   │   │   │   │   │   │   │   ├── mod.rs         Khai báo các module con: console, dialog, page, rows
    │   │   │   │   │   │   │   │   ├── page.rs        `build_apps`: trang apps của Settings
    │   │   │   │   │   │   │   │   └── rows.rs        Các hàng ứng dụng và gói phần mềm trong trang apps, kèm nút của hành động đang chờ xử lý
    │   │   │   │   │   │   │   └── mod.rs             Khai báo các module con: handler, view
    │   │   │   │   │   │   ├── power/                 Trang power của Settings
    │   │   │   │   │   │   │   ├── battery.rs         Thẻ pin trong trang power: đồ họa pin và các thông số pin
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: battery, page, performance, saver
    │   │   │   │   │   │   │   ├── page.rs            `build_power`: trang power của Settings
    │   │   │   │   │   │   │   ├── performance.rs     Mục hiệu năng trong trang power: nút chọn cấu hình hiệu năng và huy hiệu CPU
    │   │   │   │   │   │   │   └── saver.rs           Mục tiết kiệm pin trong trang power của Settings
    │   │   │   │   │   │   ├── startup/               Trang startup của Settings: các mục khởi động cùng phiên
    │   │   │   │   │   │   │   ├── card.rs            Thẻ của một mục autostart trong trang startup, kèm kiểm thử suy tiêu đề từ lệnh chạy
    │   │   │   │   │   │   │   ├── editor.rs          `reload_startup`: tải lại danh sách autostart vào trang startup
    │   │   │   │   │   │   │   ├── mod.rs             Khai báo các module con: card, editor, page
    │   │   │   │   │   │   │   └── page.rs            `build_startup`: trang startup của Settings
    │   │   │   │   │   │   ├── about.rs               `build_about`: trang about của Settings gồm thẻ giới thiệu và thẻ donate
    │   │   │   │   │   │   ├── env.rs                 `build_env`: trang biến môi trường của Settings
    │   │   │   │   │   │   ├── hardware.rs            `build_hardware`: trang hardware của Settings
    │   │   │   │   │   │   └── mod.rs                 Khai báo các module con: about, apps, env, hardware, power, startup
    │   │   │   │   │   └── mod.rs                     Khai báo các module con: connectivity, personalization, system
    │   │   │   │   ├── handler.rs                     `SettingsLauncher`: chạy Settings như một tiến trình con và thu hồi các tiến trình con đã kết thúc
    │   │   │   │   ├── mod.rs                         Khai báo các module con: chrome, handler, models, sections, ui
    │   │   │   │   ├── models.rs                      `SystemInfo`: thông tin hệ thống đọc cho trang Settings, gồm hàm định dạng bộ nhớ
    │   │   │   │   └── ui.rs                          Các hàm dựng widget dùng chung cho Settings: tiêu đề trang, thẻ, lưới thẻ và vùng cuộn
    │   │   │   ├── filedialog.rs                      `dispatch` của hộp thoại chọn file: phân tích tham số dòng lệnh và chạy trình chọn file
    │   │   │   └── mod.rs                             Khai báo các module con: filedialog, screenshot, settings
    │   │   └── mod.rs                                 Khai báo các module con: compositor, ipc, tools
    │   ├── outbound/                                  Phần gọi ra ngoài: cấu hình, tiến trình và hệ thống cho Settings
    │   │   ├── configuration/                         Đọc keymap và gesture policy từ cấu hình
    │   │   │   ├── gesture.rs                         `gesture_policy`: đọc `GestureConfig` từ services và ánh xạ sang `domain::GesturePolicy` thuần dữ liệu
    │   │   │   ├── keymap.rs                          `KeymapRepository`: đọc `keymap.toml` ở vị trí mới trước và vị trí cũ dự phòng; `spawn_watcher` theo dõi file để nạp lại phím tắt
    │   │   │   └── mod.rs                             Khai báo các module con: gesture, keymap
    │   │   ├── host/                                  Cài các port gọi ra hệ thống cho Settings và cho tiến trình
    │   │   │   ├── bluetooth.rs                       `BluetoothAdapter`: cài port Bluetooth cho Settings bằng `libs/services`
    │   │   │   ├── display.rs                         `configured_transform` và `to_transform`: đổi hướng màn hình đã cấu hình thành `Transform` của Smithay, kèm transform dự phòng ngang
    │   │   │   ├── mod.rs                             Khai báo các module con: bluetooth, display, monitors, process, system
    │   │   │   ├── monitors.rs                        `DisplayAdapter`: liệt kê màn hình và áp cấu hình màn hình cho trang Settings
    │   │   │   ├── process.rs                         `ProcessLauncher` cài `AutostartLauncher`; `ShortcutCommandLauncher` cài `CommandLauncher` cho phím tắt
    │   │   │   └── system.rs                          `SystemAdapter` và `system_ports()`: cài và gom các port hệ thống của Settings thành `SystemPorts`
    │   │   └── mod.rs                                 Khai báo các module con: configuration, host
    │   └── mod.rs                                     Khai báo các module con: inbound, outbound
    ├── application/                                   Use case và port của compositor; không tham chiếu Smithay hay GTK
    │   ├── ports/                                     Các port mà use case cần từ bên ngoài
    │   │   ├── errors.rs                              `ConfigError` và `LaunchError`: lỗi chuẩn hóa từ tầng ngoài về cho application
    │   │   ├── mod.rs                                 Khai báo các module con: errors, system, usecase
    │   │   ├── system.rs                              Các port cho trang Settings: `WifiPort`, Bluetooth, VPN, chứng chỉ và `DisplayPort`, gom trong `SystemPorts`
    │   │   └── usecase.rs                             `ShortcutRepository`, `CommandLauncher`, `AutostartLauncher` và kiểu hàm `LoadGesturePolicy`
    │   ├── shortcuts/                                 Registry và service phím tắt
    │   │   ├── registry/                              Lưu binding phím tắt theo owner
    │   │   │   ├── entry.rs                           `Entry` và `resolve`: phân giải một binding đã đăng ký thành modifier và keysym để khớp với phím vừa đến
    │   │   │   ├── mod.rs                             Khai báo các module con: entry, store, tests
    │   │   │   ├── store.rs                           `ShortcutRegistry`: lưu binding theo owner; binding của owner tự bị gỡ khi owner ngắt kết nối
    │   │   │   └── tests.rs                           Kiểm thử của `registry`
    │   │   ├── service/                               Nạp lại danh sách phím tắt và thực thi lệnh của phím tắt
    │   │   │   ├── mod.rs                             Khai báo các module con: shortcut_service, tests
    │   │   │   ├── shortcut_service.rs                `ShortcutService`: nạp lại danh sách phím tắt từ repository, đối chiếu thay đổi và gọi `CommandLauncher`
    │   │   │   └── tests.rs                           Kiểm thử của `service`
    │   │   └── mod.rs                                 Khai báo các module con: registry, service
    │   └── mod.rs                                     Khai báo các module con: ports, shortcuts
    ├── bootstrap/                                     Composition root duy nhất: nối các implementation cụ thể và khởi động compositor
    │   ├── autostart.rs                               Đọc danh sách autostart trong cấu hình và chạy các lệnh đã bật bằng `ProcessLauncher`
    │   ├── cli.rs                                     `dispatch`: kiểm tra tham số dòng lệnh cho Settings, hộp thoại chọn file và trình sửa ảnh chụp trước khi dựng compositor
    │   ├── container.rs                               `build_state` và `Wiring`: tạo shortcut service, event loop, bus và `BabydraState`, rồi nối các dependency
    │   ├── env.rs                                     Khởi tạo tracing ra file, bảo đảm `XDG_RUNTIME_DIR`, xuất biến môi trường toolkit và `WAYLAND_DISPLAY` cho ứng dụng con
    │   ├── mod.rs                                     Khai báo các module của bootstrap và xuất điểm vào `run`
    │   └── runtime.rs                                 `run_loop`: khởi tạo backend udev/DRM, phát thông báo ready, chạy autostart và vòng lặp calloop
    ├── domain/                                        Quy tắc nghiệp vụ thuần, không phụ thuộc Smithay, GTK hay tiến trình ngoài
    │   ├── screenshot/                                Quy tắc thuần cho phiên sửa ảnh chụp
    │   │   ├── drawing.rs                             `DrawingExt`: các nét vẽ hình học cho chú thích ảnh chụp gồm nét tự do, đường thẳng, hình chữ nhật, ellipse và mũi tên
    │   │   ├── hit_test.rs                            `drawing_hit_test`: kiểm tra một điểm có thuộc nét chú thích đã chọn hay không, gồm cả vùng làm mờ
    │   │   ├── interaction.rs                         Tương tác chọn vùng và chú thích trên ảnh chụp: bắt đầu, cập nhật, hoàn tất và xóa vùng chọn
    │   │   ├── mod.rs                                 Khai báo các module con: drawing, hit_test, interaction, session, tests
    │   │   ├── session.rs                             `EditorSession`: phiên sửa ảnh chụp gồm vùng chọn, chú thích, phần tử đang chọn và xóa chú thích
    │   │   └── tests.rs                               Kiểm thử của `screenshot`
    │   ├── shortcuts/                                 Mô hình, đọc cấu hình và khớp phím tắt ở dạng thuần dữ liệu
    │   │   ├── matcher.rs                             `command_for`: khớp phím vừa đến với binding theo modifier và keysym chính xác
    │   │   ├── mod.rs                                 Khai báo các module con: matcher, models, parser
    │   │   ├── models.rs                              `Shortcut`, `Mods` và `ResolvedShortcut`: biểu diễn phím tắt và phân giải tổ hợp phím thành phím tắt đã phân giải
    │   │   └── parser.rs                              `parse_modifiers`, `parse_combo` và `to_keysym`: đọc chuỗi cấu hình phím tắt thành binding
    │   ├── window/                                    Hình học, titlebar và trạng thái hình ảnh của cửa sổ ở dạng thuần
    │   │   ├── geometry.rs                            `Point`, `Size` và `Rectangle`: hình học thuần dùng cho bố cục cửa sổ
    │   │   ├── mod.rs                                 Khai báo các module con: geometry, titlebar, visual
    │   │   ├── titlebar.rs                            `TitlebarLayout` và `TitlebarButton`: bố cục titlebar và kiểm tra điểm bấm thuộc vùng nào của titlebar
    │   │   └── visual.rs                              `WindowVisualState` và `WindowMetadata`: trạng thái hình ảnh và metadata của cửa sổ, gồm cửa sổ picture-in-picture
    │   ├── gesture.rs                                 `GesturePolicy`: ngưỡng và quyết định cho swipe, tap và cử chỉ cảm ứng ở dạng dữ liệu thuần
    │   ├── mod.rs                                     Khai báo các module con: gesture, motion, screenshot, shortcuts, window
    │   └── motion.rs                                  Các preset chuyển động cho panel Settings và toolbar của trình sửa ảnh chụp của chính compositor
    ├── lib.rs                                         `run()`: chạy bootstrap, rồi tắt các worker đã đăng ký khi vòng lặp dừng
    └── main.rs                                        Điểm vào: gọi `babydra_wm::run()`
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
