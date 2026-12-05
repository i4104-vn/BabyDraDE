# Native Topbar Refactor Plan

## 1. Mục tiêu

Chuyển toàn bộ topbar từ mô hình GTK/bridge sang renderer native chạy trực tiếp
trong window manager:

- Topbar là một phần của compositor, được render thành `CustomRenderElements`.
- Không spawn process UI riêng.
- Không dùng GTK widget, GTK event loop hoặc `gtk4-layer-shell` cho topbar.
- Không dùng `modules/shell/topbar/bridge.rs` hoặc protocol bridge để điều khiển
  input, popup, IME và feature state của topbar.
- Giữ nguyên hành vi của các feature hiện có trước khi xóa implementation GTK.
- Dùng animation primitives chung của workspace (`Spring`, `Tween`, `Easing`)
  và frame loop của WM.
- Pointer, keyboard, touch, cursor, hit-test và focus phải đi qua input/render
  pipeline native của WM.

## 2. Trạng thái hiện tại

### Đã có

- `TopbarOverlay` đã được render trực tiếp bởi cả Winit và Udev.
- Topbar native đang dùng Cairo để rasterize vào `MemoryRenderBuffer`, sau đó
  upload thành Smithay render element.
- Đã có hit-test pointer native cho bar và các popover.
- Đã có các native panel cơ bản: quick settings, settings, tray, island,
  clipboard, calendar và power.
- Đã thêm animation native cho popover:
  - fade in/out;
  - slide theo trục Y;
  - scale từ anchor;
  - spring bounce cho island;
  - fade cho IME notice.
- IME native được đồng bộ trực tiếp từ `ime::EngineRegistry` trong
  `BabydraState`.
- Clipboard native gọi trực tiếp `services::system::clipboard`.
- `topbar/bridge.rs` đã được loại khỏi module graph và xóa.
- `native.rs` đã chuyển thành `native/mod.rs`, tránh cấu trúc file/module trùng
  tên.

### Còn tồn tại

- Source GTK cũ vẫn còn trong các thư mục `control`, `island`, `system` để làm
  reference khi port feature; các module này hiện không còn được compile từ
  `topbar/mod.rs`.
- Native feature registry chưa được tách riêng khỏi `TopbarOverlay`.
- Recording, app menu/DBus menu, đầy đủ media metadata/artwork, tray menu và
  các control-center module chưa có native implementation tương đương.
- Một số action native vẫn gọi shell command trực tiếp; cần gom vào action
  service có typed result và logging thống nhất.
- Workspace hiện chưa build được do Cargo thiếu `bamboo-core` trong registry
  cache offline. Formatter và metadata vẫn phải chạy ở mọi phase.

## 3. Kiến trúc đích

```text
crates/window-manager/src/modules/shell/topbar/
├── mod.rs                    # public entry point, constants, dismiss API
└── native/
    ├── mod.rs                # native topbar facade
    ├── state/                # state model, derived state, dirty tracking
    ├── input/                # pointer/key/touch events + hit testing
    ├── render/               # Cairo/CPU drawing -> MemoryRenderBuffer
    ├── layout/               # geometry, anchors, responsive layout
    ├── animation/            # Spring/Tween state and frame sampling
    ├── features/             # feature state, action, render and input
    │   ├── system.rs         # wifi, bluetooth, volume, brightness, vpn
    │   ├── media.rs
    │   ├── recording.rs
    │   ├── clipboard.rs
    │   ├── ime.rs
    │   ├── tray.rs
    │   ├── calendar.rs
    │   ├── power.rs
    │   └── app_menu.rs
    └── services/             # WM-safe adapters over existing services APIs
```

Mỗi feature native nên có ba phần rõ ràng:

```text
FeatureState  ->  FeatureAction  ->  FeatureRenderer
      │                │                 │
      └──── dirty/animation/frame ───────┘
```

Feature không được tự tạo GTK widget, timer GTK, `glib::timeout_add`,
`Rc<RefCell<gtk4::Widget>>` hoặc popup layer riêng. Timer/polling phải đi qua
refresh tick của `TopbarOverlay`; action phải trả về state change/dirty flag để
frame kế tiếp render lại.

## 4. Quy tắc migration

- Không xóa code feature cũ trước khi có native parity và test tương ứng.
- Mỗi feature phải có mapping rõ ràng từ GTK implementation sang native:
  state, action, render, input, animation và external service.
- Không để native renderer gọi ngược vào `control`, `island` hoặc `system`.
- Không đưa protocol bus vào native topbar chỉ để thay thế bridge cũ.
- WM state phải truyền vào native overlay qua API nội bộ typed.
- Dữ liệu external chỉ được đọc qua `services` hoặc API runtime hiện có.
- Các thao tác có side effect phải log lỗi, không panic trong frame loop.
- Render path không được spawn process đồng bộ trên mỗi frame.
- Polling có cache/TTL; render chỉ đọc snapshot đã refresh.
- Geometry và hit-test dùng cùng một layout model, không duplicate magic numbers.
- Animation phải được sample theo `Instant` và đưa vào cache/dirty key để không
  bị kẹt ở frame đầu.
- Xóa GTK dependency của topbar sau cùng; không xóa GTK dependency toàn WM nếu
  desktop/lock/settings vẫn còn dùng.

## 5. Lộ trình thực hiện

### Phase 0 — Baseline và khóa hành vi

- [x] Xác nhận topbar native đã nằm trong foreground overlay của Winit/Udev.
- [x] Xác nhận cursor và pointer button đi qua WM input pipeline.
- [x] Ghi lại danh sách feature GTK và native tương ứng.
- [ ] Chụp baseline screenshot cho bar ở các độ phân giải chính.
- [ ] Ghi lại tất cả shortcut, pointer action, keyboard action và dismiss rule.
- [ ] Ghi lại service dependency của từng feature.
- [ ] Tạo test matrix cho scale 1x, 1.25x, 1.5x, 2x.
- [ ] Tạo một smoke test launch/render/close cho native topbar.

**Điều kiện hoàn thành:** có baseline hình ảnh, danh sách hành vi và không còn
feature nào chỉ tồn tại trong trí nhớ hoặc trong callback GTK không được ghi lại.

### Phase 1 — Native core, state và frame lifecycle

- [x] Chuyển `native.rs` thành `native/mod.rs`.
- [x] Tách clipboard adapter native.
- [x] Tách IME snapshot khỏi GTK feature service.
- [x] Đồng bộ IME trực tiếp từ `BabydraState.ime`.
- [x] Xóa `topbar/bridge.rs` khỏi module graph.
- [ ] Tạo `TopbarRuntimeState` riêng, không để `TopbarOverlay` chứa toàn bộ
  feature-specific state.
- [ ] Tạo `DirtyFlags`/revision cho data, layout, visual và input.
- [ ] Tạo `FrameContext` riêng cho topbar: size, scale, pointer, time, theme.
- [ ] Chuẩn hóa refresh tick: một nơi refresh service snapshot, không refresh
  trong từng renderer.
- [ ] Chuẩn hóa error boundary để lỗi service không làm hỏng render frame.

**Điều kiện hoàn thành:** overlay native có lifecycle rõ ràng:
`sync_input -> refresh_state -> update_animation -> layout -> render`.

### Phase 2 — Layout và hit-test native

- [ ] Tạo `TopbarLayout` với các vùng: left pill, island pill, right pill.
- [ ] Tạo `PopoverLayout` cho từng panel, có anchor, bounds và z-order.
- [ ] Tạo typed `HitTarget` thay cho các so sánh tọa độ rời rạc.
- [ ] Dùng cùng layout cho draw và pointer hit-test.
- [ ] Hỗ trợ logical/physical scale chính xác.
- [ ] Xử lý cạnh màn hình, màn hình hẹp và nhiều output.
- [ ] Thêm hover target và pressed target vào input state.
- [ ] Thêm keyboard focus target cho popover rows.
- [ ] Thêm touch hit-test và dismiss gesture.
- [ ] Viết unit test cho layout bounds và hit-test boundaries.

**Điều kiện hoàn thành:** không còn magic coordinate trùng lặp giữa
`actions.rs`, `drawing/bar.rs`, `drawing/panels.rs` và calendar renderer.

### Phase 3 — Animation system native

- [x] Fade/slide/scale cho popover.
- [x] Spring pulse cho island.
- [x] Fade cho IME notice.
- [ ] Tách animation state khỏi `TopbarOverlay` thành module riêng hoàn chỉnh.
- [ ] Thêm hover animation cho từng `HitTarget`.
- [ ] Thêm pressed/release animation.
- [ ] Thêm stagger animation cho rows trong popover.
- [ ] Thêm animated value cho volume, brightness, battery và network changes.
- [ ] Thêm media progress animation theo timestamp.
- [ ] Thêm recording timer animation và recording state transition.
- [ ] Thêm calendar month transition trái/phải.
- [ ] Thêm tray item insertion/removal animation.
- [ ] Thêm reduced-motion policy lấy từ config/runtime.
- [ ] Đảm bảo frame loop tiếp tục request frame khi animation còn chạy.
- [ ] Viết test endpoint, retarget và interrupted animation.

**Điều kiện hoàn thành:** mọi visual state change có transition native hoặc có
lý do rõ ràng vì sao không animate; không còn GTK transition/timeout trong
topbar runtime.

### Phase 4 — System status features

#### Volume / mute

- [ ] Port state snapshot volume/mute.
- [ ] Port decrease/increase/mute action.
- [ ] Vẽ icon/label native.
- [ ] Vẽ slider hoặc row interaction native.
- [ ] Animate numeric value và mute state.
- [ ] Test service unavailable và volume boundary 0/100.

#### Brightness

- [ ] Port brightness reader/action.
- [ ] Port unavailable state.
- [ ] Port +/- controls.
- [ ] Animate brightness level.
- [ ] Test hardware không có backlight.

#### Wi-Fi / network

- [ ] Port active network snapshot.
- [ ] Port Wi-Fi toggle.
- [ ] Port connected/offline/error states.
- [ ] Port network list nếu feature cũ có hiển thị list.
- [ ] Animate connect/disconnect state.
- [ ] Test NetworkManager unavailable.

#### Bluetooth

- [ ] Port powered state.
- [ ] Port device list/action nếu feature cũ có dùng.
- [ ] Port unavailable state.
- [ ] Animate power/device state.
- [ ] Không gọi `bluetoothctl` lặp lại trên render frame.

#### VPN

- [ ] Port connection list.
- [ ] Port connect/disconnect action.
- [ ] Port active/error state.
- [ ] Animate connection state.

#### Battery / power

- [ ] Port capacity/charging snapshot.
- [ ] Port low battery visual state.
- [ ] Port shutdown/reboot/suspend/logout actions.
- [ ] Port confirmation state nếu cần.
- [ ] Animate battery transitions và power menu appearance.

**Điều kiện hoàn thành:** system features không còn phụ thuộc vào
`topbar/control` hoặc `topbar/island`.

### Phase 5 — Dynamic Island features

#### Welcome

- [ ] Port initial welcome state.
- [ ] Port auto-dismiss timer bằng WM monotonic time.
- [ ] Port reveal/close animation.

#### Media

- [ ] Port player metadata snapshot: status, title, artist, player name.
- [ ] Port artwork loading ngoài frame loop.
- [ ] Port play/pause/previous/next actions.
- [ ] Port progress and duration.
- [ ] Port media popover.
- [ ] Port visualizer nếu vẫn cần.
- [ ] Animate player changes, progress, artwork và capsule resize.

#### Clipboard

- [x] Port clipboard history read/copy cơ bản.
- [ ] Port revision/cache invalidation.
- [ ] Port image/text preview.
- [ ] Port row selection và keyboard navigation.
- [ ] Port clipboard popover animation và row stagger.

#### IME

- [x] Port snapshot trực tiếp từ `EngineRegistry`.
- [x] Port IME change notice.
- [ ] Port language/method/charset selection native.
- [ ] Port keyboard navigation.
- [ ] Port IME label và method metadata.
- [ ] Bảo đảm đổi IME không qua protocol bridge.

#### Recording

- [ ] Port recording state snapshot.
- [ ] Port start/stop/pause.
- [ ] Port audio/mic mute.
- [ ] Port elapsed timer.
- [ ] Port output/area selection.
- [ ] Port settings/live cards.
- [ ] Port recording shortcut native.
- [ ] Animate recording start, pause, stop, timer và alert state.

**Điều kiện hoàn thành:** dynamic island được điều khiển bằng native feature
registry, không còn `IslandEngine`, `IslandFeature`, GTK widget hoặc GTK popover.

### Phase 6 — Tray, calendar và app menu

#### Status tray

- [ ] Port tray item snapshot.
- [ ] Port icon/title/tooltip normalization.
- [ ] Port item activation/context menu.
- [ ] Port status notifier menu nếu cần.
- [ ] Port tray insertion/removal/reorder.
- [ ] Animate item changes và tray popover.

#### Calendar / clock

- [x] Calendar native renderer và month hit-test đã tồn tại.
- [ ] Tách clock/calendar state khỏi overlay tổng.
- [ ] Port locale/date formatting.
- [ ] Port keyboard navigation.
- [ ] Port month transition animation.
- [ ] Port timezone/locale refresh policy.

#### Active app / app menu

- [ ] Port active window title/app identity từ WM state.
- [ ] Port minimize/maximize/fullscreen bằng native WM action API.
- [ ] Port close window bằng window registry/action API.
- [ ] Port DBus menu model nếu cần giữ tương thích app.
- [ ] Vẽ menu native và xử lý submenu/focus.
- [ ] Animate menu open/close và submenu transition.

**Điều kiện hoàn thành:** không còn `gtk4::Button`, `gtk4::Popover`,
`ContextMenu` hoặc DBus bridge UI trong topbar.

### Phase 7 — Input, keyboard, shortcut và accessibility

- [ ] Chuẩn hóa pointer motion/button/axis cho topbar.
- [ ] Thêm hover state và cursor icon native.
- [ ] Thêm keyboard focus ring.
- [ ] Thêm Escape/back/outside-click dismiss.
- [ ] Thêm arrow/tab/enter activation cho popover.
- [ ] Port shortcut registration từ old island shortcut service sang WM shortcut
  registry nội bộ.
- [ ] Port touch/gesture interaction.
- [ ] Hỗ trợ text direction/locale nếu cần.
- [ ] Đảm bảo cursor không bị mất khi topbar active.
- [ ] Test click-through: vùng ngoài topbar phải đi tới window bên dưới.

### Phase 8 — Xóa GTK implementation và cleanup

- [ ] Xác nhận native parity cho từng feature bằng checklist Phase 4–6.
- [ ] Xóa `control` khỏi `topbar/mod.rs` và xác nhận không còn reference.
- [ ] Xóa `island` khỏi `topbar/mod.rs` sau khi recording/media/clipboard/IME
  native đã hoàn tất.
- [ ] Xóa `system` khỏi `topbar/mod.rs` sau khi app menu native hoàn tất.
- [ ] Xóa các GTK-only source không còn được dùng.
- [ ] Xóa `gtk4`/`gtk4-layer-shell` feature dependency khỏi topbar-specific
  code; chỉ giữ dependency nếu module khác còn cần.
- [ ] Xóa các `glib` timer/poller thuộc topbar.
- [ ] Xóa dead code, compatibility shims và old bridge references.
- [ ] Chạy `rg` để xác nhận không còn:
  - `topbar::bridge`;
  - `gtk4::` trong native topbar;
  - `gtk4-layer-shell` trong topbar;
  - `IslandEngine`/`IslandFeature` trong active graph;
  - `glib::timeout_add` trong native topbar.

### Phase 9 — Verification và release gate

- [ ] `cargo fmt --all -- --check`.
- [ ] `cargo metadata --no-deps --format-version 1`.
- [ ] `cargo check -p window-manager`.
- [ ] `cargo test -p window-manager`.
- [ ] Chạy unit tests cho layout, hit-test và animation.
- [ ] Chạy smoke test trên Winit backend.
- [ ] Chạy smoke test trên Udev/DRM backend.
- [ ] Test một output và nhiều output.
- [ ] Test scale và transform orientation.
- [ ] Test suspend/resume hoặc renderer reinitialization.
- [ ] Test service unavailable.
- [ ] Test no media, no tray, no battery, no Bluetooth, no Wi-Fi.
- [ ] Test clipboard text/image.
- [ ] Test IME language/method/charset.
- [ ] Test recording lifecycle.
- [ ] Test keyboard-only navigation.
- [ ] Test reduced motion.
- [ ] So sánh screenshot trước/sau migration.
- [ ] Profiling: không spawn process hoặc allocate full buffer ngoài dirty frame
  cần thiết.
- [ ] Profiling: animation giữ target FPS và không block input loop.

## 6. Feature migration matrix

| Feature | GTK source | Native target | State | Action | Render | Animation | Status |
|---|---|---|---|---|---|---|---|
| Topbar shell | `system/buttons`, `control/status` | `native/render/bar` | partial | partial | yes | partial | In progress |
| Quick settings | `control/control_center` | `native/features/system` | yes | yes | yes | partial | In progress |
| Settings | `control/control_center` | `native/features/system` | partial | partial | yes | partial | In progress |
| Volume/mute | `control/status`, island system volume | `native/features/system` | yes | yes | yes | partial | In progress |
| Brightness | control + island brightness | `native/features/system` | yes | yes | yes | partial | In progress |
| Wi-Fi/network | control + island network | `native/features/system` | yes | yes | yes | partial | In progress |
| Bluetooth | control + island Bluetooth | `native/features/system` | yes | yes | partial | no | Planned |
| VPN | control VPN | `native/features/system` | yes | yes | yes | no | In progress |
| Battery | control + island battery | `native/features/system` | yes | partial | yes | no | In progress |
| Media | `island/features/media` | `native/features/media` | partial | partial | partial | no | Planned |
| Clipboard | `island/features/clipboard` | `native/features/clipboard` | yes | yes | yes | partial | In progress |
| IME | old GTK IME feature | `native/features/ime` | yes | partial | yes | yes | In progress |
| Recording | `island/features/recording` | `native/features/recording` | no | no | no | no | Planned |
| Power | `island/features/power` | `native/features/power` | partial | yes | yes | partial | In progress |
| Tray | `control/tray` | `native/features/tray` | partial | partial | yes | no | In progress |
| Calendar | `control/clock` | `native/features/calendar` | yes | yes | yes | no | In progress |
| App menu | `system/app_menu` | `native/features/app_menu` | no | no | no | no | Planned |
| Welcome | `island/features/welcome` | `native/features/welcome` | no | no | partial | no | Planned |

## 7. Definition of Done cho từng feature

Một feature chỉ được đánh dấu hoàn thành khi tất cả điều kiện sau đạt:

- [ ] Có native state model không phụ thuộc GTK.
- [ ] Có refresh/update path không block render frame.
- [ ] Có action API typed và error handling.
- [ ] Có renderer native dùng `Context`/render primitives chung.
- [ ] Có hit-test và input behavior tương đương.
- [ ] Có animation enter/update/exit phù hợp.
- [ ] Có empty/loading/error/unavailable state.
- [ ] Có keyboard/touch behavior nếu feature cũ hỗ trợ.
- [ ] Có unit test cho state transition hoặc geometry.
- [ ] Có smoke test thao tác thật trên WM.
- [ ] Không còn import từ `topbar::control`, `topbar::island` hoặc `topbar::system`.
- [ ] Không còn callback GTK/glib timer.

## 8. Rủi ro và cách xử lý

| Rủi ro | Ảnh hưởng | Cách xử lý |
|---|---|---|
| Feature GTK có side effect ẩn trong callback | Mất hành vi khi port | Lập action/state mapping trước khi xóa source |
| DBus menu/tray có protocol đặc thù | Menu không tương thích app | Tách protocol model khỏi renderer, test với app thật |
| Polling service chạy trong render | Giật UI/block input | Snapshot + TTL + background/update hook |
| Animation làm cache không invalidate | UI đứng hoặc stale | Đưa animation frame/revision vào dirty key |
| Multi-output/scale khác nhau | Sai vị trí/hit-test | Layout theo output size/scale, test matrix bắt buộc |
| Cargo registry thiếu dependency | Không verify build | Ghi blocker, chạy fmt/metadata/static checks, bổ sung cache trước release |
| Xóa GTK quá sớm | Mất feature | Chỉ xóa sau native parity và release gate |
| Renderer mất context/reinit | Buffer stale/crash | Recreate buffer khi size/renderer generation đổi |

## 9. Checklist hiện tại

- [x] Native topbar nằm trong WM render loop.
- [x] Native pointer button path tồn tại.
- [x] Native popover animation cơ bản.
- [x] Native IME sync không qua topbar bridge.
- [x] Native clipboard adapter.
- [x] Bridge file đã xóa khỏi active graph.
- [ ] Native feature registry.
- [ ] Native recording.
- [ ] Native media đầy đủ.
- [ ] Native app menu/DBus menu.
- [ ] Native keyboard/touch/accessibility.
- [ ] Xóa hoàn toàn GTK source sau parity.
- [ ] Build/test release gate.

## 10. Cách cập nhật file này

Sau mỗi phase:

1. Đánh dấu các checklist đã hoàn thành.
2. Cập nhật `Feature migration matrix`.
3. Ghi các file/module đã thay đổi.
4. Ghi test đã chạy và blocker còn lại.
5. Không đánh dấu phase hoàn thành nếu chưa đạt điều kiện hoàn thành của phase.

### Work log

#### 2026-12-05 — Native foundation

- Gỡ topbar bridge khỏi active module graph.
- Chuyển `native.rs` thành `native/mod.rs`.
- Thêm animation native cho popover, island và IME notice.
- Đưa IME sync vào Winit/Udev render path.
- Giữ source GTK cũ để port feature có kiểm soát.
- `cargo fmt` và `cargo metadata` đạt.
- `cargo check` đang bị chặn bởi thiếu `bamboo-core` trong Cargo registry cache.
