# Kế hoạch Tái cấu trúc & Tối ưu Crate `BabyDraWM`

> **Phạm vi đánh giá**: `crates/BabyDraWM/` (~30,031 dòng mã nguồn, 145/300+ file tập trung ở `modules/shell/`).  
> **Trạng thái kiểm tra hiện tại**: `cargo check`, `cargo clippy -p BabyDraWM --all-targets -- -D warnings` sạch; `cargo test -p BabyDraWM` pass `134/134` unit tests.

---

## 1. Đánh giá Hiện trạng & Vấn đề Phát hiện

### 1.1. Mất cân đối kiến trúc & phân rã thư mục (`rust-hexagonal`)
1. **Nhồi ứng dụng GTK4 độc lập vào trong `compositor/modules/shell/`**:
   - `adapters/inbound/compositor/modules/shell/` chiếm **145 file `.rs` / 12,808 dòng (~42.6% toàn crate)**, trộn lẫn hai nhóm bản chất hoàn toàn khác nhau:
     - **Compositor In-Process Overlays**: `launcher` (33 file, 2,381 dòng), `switcher` (17 file, 1,218 dòng), `edge_gesture.rs` (438 dòng).
     - **Standalone GTK4 Sub-processes** (chạy qua CLI flags trong `app/bootstrap/commands.rs`): `settings` (52 file, 6,172 dòng + `qr.svg` 846 dòng), `screenshot` (40 file, 2,426 dòng), `filedialog.rs` (165 dòng).
   - Hệ quả: `BabyDraWM` phình to gấp đôi `BabyDraDE` (~15,734 dòng) và buộc compositor crate gánh toàn bộ logic UI/hệ thống (`bluetoothctl`, `pacman`, `sudo`, `pkexec`, `wlr-randr`).
2. **Composition Root bị đảo ngược / chôn sâu**:
   - `src/bootstrap.rs` (12 dòng) chỉ chuyển tiếp vào `adapters/inbound/compositor/app/{bootstrap, wiring, runtime}`, khiến tầng `adapters` tự làm Composition Root thay vì nằm ở `src/bootstrap/`.
3. **Tầng `application/` quá mỏng, `adapters/inbound/compositor/ports/` làm thay vai trò Application Ports**:
   - `src/application/` hiện chỉ quản lý `shortcuts/` (628 dòng) + `ports/` (54 dòng).
   - Các hợp đồng điều phối compositor (`InputContext`, `WindowControl`, `OverlayBridge`, `SystemActions`, `SeatSink`, `RotationTarget`) lại đặt trong `adapters/inbound/compositor/ports/`.
4. **Trạng thái toàn cục (`OnceLock` / `AtomicBool`) phá vỡ Dependency Injection**:
   - `application/shortcuts/api.rs` (`static REGISTRY: OnceLock<Arc<ShortcutRegistry>>`).
   - `adapters/outbound/configuration/keymap.rs` (`static WATCHER_STARTED: OnceLock<()>`).
   - `adapters/inbound/compositor/modules/window/registry/protocol/metadata.rs` (`static CACHE: OnceLock<RwLock<MetadataCache>>`).
   - `adapters/inbound/compositor/modules/shell/settings/handler.rs` (`static SETTINGS_RUNNING: AtomicBool`).
   - `adapters/inbound/compositor/modules/shell/launcher/search/state/handler.rs` (`static EPOCH: OnceLock<Instant>`).
5. **Vi phạm quy tắc tập trung hóa của `rust-hexagonal`**:
   - Còn **17 `enum`** và **104 `const`** khai báo nội bộ trong `BabyDraWM/src` thay vì đưa vào `libs/common/src/enums/` và `libs/common/src/constants/` (trừ GLSL shader strings/test fixtures nội bộ adapter).
   - Còn **44 dòng** chứa `//` hoặc `/*` (cần rà soát loại bỏ comment giải thích).
   - Asset `qr.svg` (846 dòng) đặt trực tiếp trong `src/adapters/inbound/compositor/modules/shell/settings/sections/system/qr.svg` thay vì `resources/`.

### 1.2. Chia file chưa hợp lý (Vừa quá dài vừa quá vụn)
- **Các file quá dài (>250 dòng) cần tách theo trách nhiệm**:
  - `modules/shell/edge_gesture.rs` (438 dòng)
  - `modules/input/touch/gesture/gestures.rs` (348 dòng)
  - `modules/input/keyboard/filters.rs` (340 dòng)
  - `modules/shell/settings/chrome/window.rs` (331 dòng)
  - `modules/shell/settings/sections/system/apps/handler.rs` (319 dòng)
  - `app/bridge.rs` (308 dòng)
  - `modules/wayland/protocols/delegates/text_input.rs` (298 dòng)
  - `outbound/platform/udev/gpu.rs` (285 dòng)
  - `modules/shell/settings/sections/connectivity/bluetooth/page.rs` (278 dòng)
  - `modules/input/models/state.rs` (275 dòng)
  - `modules/shell/settings/sections/connectivity/vpn.rs` (266 dòng)
  - `modules/shell/settings/sections/personalization/display/service.rs` (251 dòng)
- **Các file bị chia quá vụn (<15 dòng) cần gộp vào module cha/nhóm liên quan**:
  - `render/elements/blur.rs` (9 dòng), `ipc/socket.rs` (9 dòng), `launcher/models/app.rs` (11 dòng), `screenshot/models/canvas.rs` (11 dòng), `window/models/state.rs` (11 dòng), `input/models/gesture.rs` (13 dòng), `compositor/ports/rotation.rs` (13 dòng), `switcher/models/overlay.rs` (14 dòng), `window/registry/cursor_impl/data.rs` (14 dòng).

### 1.3. Lỗi (Bugs) & Điểm nghẽn Hiệu năng đã phát hiện
1. **[P0 - Bug rò rỉ bộ nhớ GPU]** `modules/blur/engine/render.rs:78-94` (`BlurEngine::prune_caches`):
   - `self.backdrops.retain(...)` thu thập `expired.push(id.clone())` và trả `false` để **xóa luôn** khỏi `HashMap` trước khi vòng `for id in expired { self.backdrops.remove(&id) }` chạy.
   - Kết quả: `self.backdrops.remove(&id)` luôn trả `None`, `BlurCache::release(gl)` **không bao giờ được gọi** cho cache hết hạn (`BLUR_CACHE_LIFETIME`) -> rò rỉ OpenGL texture & framebuffer trên GPU theo thời gian.
2. **[P1 - Perf render loop]** `modules/blur/engine/render.rs` & `render/elements/{layer, window}.rs`:
   - `prune_caches` cấp phát `Vec` (`expired`, `entries`) trên đường render mỗi frame.
   - `Arc<Mutex<BlurEngine>>` bị lock nhiều lần trong cùng một frame (ở `layer.rs`, `window.rs`, `animation/implementation.rs`, rồi lock lại trong `BlurRenderElement`) kết hợp mẫu `self.pipeline.take()` / `Some(pipeline)`.
   - `BlurCache` khi tạo lỗi sẽ chèn `None` vào `backdrops` với `last_used = 0` và chỉ bị dọn theo ngưỡng `BLUR_CACHE_LIFETIME`.
3. **[P1 - Safety / Potential Panic]** `render/elements/layer.rs:59`, `render/elements/window.rs:158`, `window/animation/implementation.rs:107`:
   - Gọi `.user_data().get::<LayerBlurId/WindowBlurId>().unwrap()` ngay sau `insert_if_missing*` trên hot path render thay vì helper trả về giá trị trực tiếp hoặc pattern matching an toàn.
4. **[P1 - Perf Launcher Search]** `modules/shell/launcher/search/index/handler.rs`:
   - `subsequence_score` quét lại `haystack.chars().enumerate().find(...)` từ đầu cho từng ký tự `needle` (độ phức tạp $O(|H| \cdot |N|)$ thay vì một lượt duyệt tuyến tính $O(|H|)$).
   - `build_results` gọi `app.name.to_lowercase()` cho mọi ứng dụng ở mỗi lần gõ phím và `sort_by_key` toàn bộ kết quả trước khi `.take(SEARCH_ROWS_PER_CATEGORY)`.
5. **[P2 - Blocking UI / Subprocess]** `modules/shell/settings/sections/`:
   - Các thao tác `Command::new("bluetoothctl" | "wlr-randr" | "pacman" | "sudo" | "pkexec").output()/.status()` chạy đồng bộ; cần tách sang `common::threading` / async worker port và cập nhật UI qua channel.

---

## 2. Phương án Tái cấu trúc & Regroup Folder/File

### 2.1. Tách ranh giới Standalone Tools khỏi Compositor Core
- **Phương án ưu tiên (Option C / Workspace-aligned)**:
  - Chuyển `settings/` (52 file) và `screenshot/editor/` (29 file) + `filedialog.rs` sang crate riêng trong workspace (ví dụ `crates/BabyDraSettings` hoặc `crates/BabyDraTools`, hoặc tách tối thiểu dưới `src/adapters/inbound/tools/` nếu tạm giữ 1 crate trước khi tách Cargo crate).
  - Trong `crates/BabyDraWM`, chỉ giữ lại phần **gắn trực tiếp vào vòng đời Wayland/Smithay**: `launcher`, `switcher`, `edge_gesture`, và `screenshot/capture` (chụp buffer từ renderer/output).
  - Sau khi tách, quy mô `BabyDraWM` giảm từ ~30,000 dòng xuống còn **~21,000 dòng** (hoặc ~19,000 dòng nếu tách nốt `screenshot/editor`).

### 2.2. Chuẩn hóa Cấu trúc Thư mục `crates/BabyDraWM/src`
Áp dụng Option A/B của `rust-hexagonal` (≤ 6 file `.rs` mỗi thư mục, không có thư mục 1 file, không có thư mục con đơn lẻ, `mod.rs` thuần khai báo + re-export):

```text
crates/BabyDraWM/
├── resources/
│   ├── keymap.toml
│   └── settings/qr.svg                      # Chuyển asset SVG ra khỏi src/
└── src/
    ├── main.rs                              # Chỉ gọi babydra_wm::run()
    ├── lib.rs                               # Khai báo 4 tầng + run()
    ├── bootstrap/                           # Composition Root chuẩn (nâng từ app/bootstrap + wiring + runtime)
    │   ├── mod.rs
    │   ├── cli.rs                           # Dispatch sub-modes (--settings, --screenshot-editor, --filedialog)
    │   ├── env.rs                           # Tracing, XDG runtime dir, toolkit/wayland env
    │   ├── container.rs                     # Wiring ports -> services -> BabydraState & BusHost
    │   ├── runtime.rs                       # EventLoop lifecycle, autostart, graceful shutdown
    │   └── autostart.rs                     # Quản lý tiến trình autostart
    │
    ├── domain/                              # Thuần nghiệp vụ (0 external framework/I/O)
    │   ├── mod.rs
    │   ├── gesture.rs                       # GesturePolicy + ngưỡng thuần túy
    │   ├── shortcuts/                       # mod.rs, models.rs, parser.rs, matcher.rs
    │   └── window/                          # mod.rs, geometry.rs, keysyms.rs, titlebar.rs, visual.rs
    │
    ├── application/                         # Use cases & Ports (chỉ phụ thuộc domain, common, tracing)
    │   ├── mod.rs
    │   ├── ports/
    │   │   ├── mod.rs
    │   │   ├── errors.rs
    │   │   ├── shortcuts.rs                 # ShortcutRepository, CommandLauncher, AutostartLauncher
    │   │   └── policy.rs                    # LoadGesturePolicy
    │   └── shortcuts/
    │       ├── mod.rs
    │       ├── registry/                    # entry.rs, error.rs, store.rs, tests.rs (bỏ static REGISTRY OnceLock)
    │       └── service/                     # shortcut_service.rs, tests.rs
    │
    └── adapters/
        ├── mod.rs
        ├── inbound/
        │   ├── mod.rs
        │   ├── ipc/                         # Gộp socket.rs (9d) vào connection.rs; giữ router/{mod,state,routing,delivery,lifecycle}.rs + tests/
        │   ├── tools/                       # (Bước đệm nếu chưa tách crate) filedialog.rs, screenshot_editor/, settings/
        │   └── compositor/                  # Đổi tên/gom gọn từ app/ + modules/ + ports/
        │       ├── mod.rs
        │       ├── ports/                   # Gộp rotation.rs (13d) vào system/window port hoặc input.rs; tách input.rs (226d) thành <=150d/file
        │       ├── state/                   # Thay app/: state.rs, calloop.rs, bus/, bridge/{mod,window,pointer,ime,shortcuts}.rs, facade/
        │       ├── wayland/                 # protocols/ (tách text_input.rs 298d thành state.rs + handler.rs), clipboard.rs
        │       ├── window/                  # Gộp models/state.rs (11d) vào state_data.rs; gộp cursor_impl/data.rs (14d) vào models.rs
        │       ├── input/                   # Tách filters.rs (340d), gestures.rs (348d), models/state.rs (275d); gộp models/gesture.rs (13d)
        │       ├── render/                  # Gộp elements/blur.rs (9d) vào frame.rs hoặc elements/mod helper
        │       ├── blur/                    # config.rs, element.rs, engine/, models/, pipeline/, shaders/
        │       ├── auto_rotate/             # controller.rs, models/, runtime/
        │       └── overlays/                # Thay cho modules/shell/{launcher, switcher, edge_gesture, capture}
        │           ├── mod.rs
        │           ├── edge_gesture/        # Tách edge_gesture.rs (438d) -> model.rs, geometry.rs, render.rs
        │           ├── launcher/            # Gộp models/app.rs (11d) vào models/state.rs
        │           ├── switcher/            # Gộp models/overlay.rs (14d) vào models/switcher.rs
        │           └── capture/             # Di chuyển từ shell/screenshot/capture
        └── outbound/
            ├── mod.rs
            ├── display.rs
            ├── configuration/               # gesture.rs, keymap.rs (bỏ static WATCHER_STARTED)
            └── platform/                    # init.rs, winit.rs, frame_pacing.rs, orientation.rs, process.rs, models/, udev/ (tách gpu.rs 285d -> device.rs + surfaces.rs)
```

### 2.3. Quy hoạch Chi tiết Việc Chia/Gộp File
1. **Tách các file >250 dòng** (mục tiêu mỗi file ≤ 180 dòng, một trách nhiệm rõ ràng):
   - `edge_gesture.rs` (438d) → `overlays/edge_gesture/{mod.rs, state.rs, geometry.rs, render.rs}`.
   - `input/touch/gesture/gestures.rs` (348d) → tách `edge_pull.rs` (tính toán mép/pull/intent) và `handlers.rs` (`on_touch_down/motion/up`).
   - `input/keyboard/filters.rs` (340d) → tách `overlay_filter.rs` (`handle_launcher`, `handle_switcher`) và `ime_shortcut_filter.rs` (`handle_ime`, `handle_ime_chord`, `handle_shortcuts`).
   - `input/models/state.rs` (275d) → tách theo thiết bị (`keyboard_state.rs`, `pointer_state.rs`, `touch_state.rs`).
   - `app/bridge.rs` (308d) → tách thành `bridge/{mod.rs, pointer.rs, window.rs, shortcuts.rs, ime.rs}`.
   - `wayland/protocols/delegates/text_input.rs` (298d) → tách `text_input/{mod.rs, handler.rs, events.rs}`.
   - `outbound/platform/udev/gpu.rs` (285d) → tách `gpu_init.rs` (`open_gpu`, `try_init_gpu`, `scan_and_init_gpu`) và `surfaces.rs` (`build_surfaces`).
   - Nếu `settings` tạm nằm lại trước khi tách crate: tách `chrome/window.rs` (331d), `apps/handler.rs` (319d), `bluetooth/page.rs` (278d), `vpn.rs` (266d), `display/service.rs` (251d).
2. **Gộp các file <15 dòng**:
   - `ipc/socket.rs` (9d) → gộp vào `ipc/connection.rs` hoặc `ipc/mod.rs` (nếu chỉ là bind helper).
   - `render/elements/blur.rs` (9d) → gộp vào `render/elements/mod.rs` hoặc `blur/element.rs`.
   - `compositor/ports/rotation.rs` (13d) → gộp vào `compositor/ports/system.rs` hoặc `auto_rotate/port.rs`.
   - `window/models/state.rs` (11d) → gộp vào `window/state_data.rs`.
   - `window/registry/cursor_impl/data.rs` (14d) → gộp vào `cursor_impl/models.rs`.
   - `input/models/gesture.rs` (13d) → chuyển enum `WindowIntent` sang `libs/common/src/enums/`.
   - `launcher/models/app.rs` (11d) → gộp vào `launcher/models/state.rs`.
   - `switcher/models/overlay.rs` (14d) → gộp vào `switcher/models/switcher.rs`.
   - `screenshot/models/canvas.rs` (11d) → gộp vào `screenshot/models/editor.rs`.
3. **Chuẩn hóa `libs/common` & Quy tắc `rust-hexagonal`**:
   - Di chuyển các `enum` domain/state dùng chung và `const` cấu hình/hằng số hình học/ngưỡng (`SCRUB_START_DISTANCE`, `EDGE_CANCEL_ZONE`, `OVERLAY_*`, `PREVIEW_*`, `STROKE_WIDTHS`, v.v.) sang `libs/common/src/enums/` và `libs/common/src/constants/`.
   - Loại bỏ `OnceLock` singleton ở `application/shortcuts/api.rs` bằng cách truyền `Arc<ShortcutRegistry>` trực tiếp vào `bridge`/IPC handler qua `bootstrap/container.rs`.
   - Rà soát và xóa toàn bộ inline/block comments (`//`, `/* */`) không cần thiết theo chuẩn `rust-hexagonal`.

---

## 3. Phương án Sửa lỗi & Tối ưu Hiệu năng

1. **Sửa triệt để GPU Texture/FBO Leak trong `BlurEngine::prune_caches` (`blur/engine/render.rs`)**:
   - Không dùng `retain` + `remove` tách rời; dùng vòng duyệt hoặc `extract_if` / thu thập key cần xóa rồi mới `self.backdrops.remove(&id)` và gọi `unsafe { cache.release(gl) }`.
   - Tái sử dụng buffer tạm `expired_ids: Vec<Id>` (hoặc `evict_candidates: Vec<(u64, Id)>`) lưu trong `BlurEngine` thay vì cấp phát `Vec` mỗi frame.
2. **Giảm lock contention & loại bỏ `.unwrap()` trên render hot path**:
   - Đọc cấu hình blur / render blur theo batch trong một lần lock `BlurEngine` mỗi frame (hoặc tách `BlurParams` immutable snapshot ra ngoài `Mutex<BlurEngine>` để `layer.rs`/`window.rs` không phải lock chỉ để đọc `corner_radius`).
   - Thay `insert_if_missing(...); user_data.get::<...>().unwrap()` bằng helper `ensure_blur_id(user_data) -> Id` trả trực tiếp `Id` không panic.
3. **Tối ưu Launcher Search (`shell/launcher/search/`)**:
   - Lưu sẵn `name_lower: String` trong `LauncherApp` khi load `.desktop` thay vì gọi `.to_lowercase()` mỗi lần gõ phím.
   - Viết lại `subsequence_score` thành 1 lượt duyệt tuyến tính `O(|haystack|)` dùng iterator `chars()`.
   - Dùng `select_nth_unstable_by_key` (hoặc min-heap kích thước `SEARCH_ROWS_PER_CATEGORY`) thay vì sort toàn bộ `apps_out`.
4. **Không block GTK UI thread / Main loop trong `settings/`**:
   - Đẩy các lời gọi `Command::new(...)` (`bluetoothctl`, `wlr-randr`, `pacman`, `sudo`, `pkexec`) sang `common::threading::spawn_named` và trả kết quả về GTK main context qua `glib::MainContext::channel` / `async_channel`.

---

## 4. Lộ trình Thực hiện theo Phase

- **Phase 1 — Sửa lỗi & Tối ưu Hot Path (An toàn, ít đổi cấu trúc)**: Fix GPU leak `BlurCache`, bỏ `.unwrap()` ở `render/elements`, giảm lock `BlurEngine`, tối ưu `launcher/search`.
- **Phase 2 — Tách Standalone GTK4 Tools & Assets**: Chuyển `qr.svg` ra `resources/`; tách `settings`, `screenshot/editor`, `filedialog` sang crate riêng (hoặc `adapters/inbound/tools/` làm bước đệm).
- **Phase 3 — Chuẩn hóa Composition Root & DI**: Gom `app/bootstrap + wiring + runtime` lên `src/bootstrap/`; loại bỏ `OnceLock` ở `application/shortcuts/api.rs` và `keymap.rs`.
- **Phase 4 — Regroup Modules, Chia File Dài & Gộp File Vụn**: Tái cấu trúc `compositor/` (`state/`, `overlays/`, `input/`, `wayland/`, `window/`, `udev/`), giữ mọi thư mục ≤ 6 file và file ≤ 180–200 dòng.
- **Phase 5 — Đồng bộ `libs/common` & Rà soát `rust-hexagonal`**: Đẩy `enum` & `const` ra `libs/common`, xóa comments thừa, cập nhật `crates/BabyDraWM/README.md`, chạy full `fmt`, `clippy`, `test`, `build`.

---

## Checklist Thực hiện Từng Phần

### Phase 1: Sửa lỗi & Tối ưu Hiệu năng Hot Path
- [x] Sửa lỗi `BlurEngine::prune_caches` (`blur/engine/render.rs`): gọi `cache.release(gl)` khi xóa cache hết hạn thay vì `retain` làm rơi mất `BlurCache` trước khi `remove`.
- [x] Tái sử dụng `Vec` buffer trong `BlurEngine` để tránh cấp phát `expired`/`entries` mỗi frame.
- [x] Lock `BlurEngine` một lần mỗi frame trong `compose_frame`, truyền `&BlurEngine` xuống `render/elements/{layer,window}.rs`; `matches_window`/`matches_layer` chuyển sang `&self` để chỉ đọc params, bỏ lock lặp lại khi lấy `corner_radius`.
- [x] Thay thế `.user_data().get::<LayerBlurId/WindowBlurId>().unwrap()` bằng `UserData::get_or_insert`/`get_or_insert_threadsafe` của Smithay (không còn `.unwrap()` trên hot path).
- [x] Tối ưu `launcher/search/index/handler.rs`: lưu sẵn `name_lower` trong `LauncherApp`, viết lại `subsequence_score` thành $O(|haystack|)$, và dùng `select_nth_unstable_by_key` cho top-K (áp dụng cả `FileIndex::matches`).
- [ ] Chạy `cargo test -p BabyDraWM` & `cargo clippy -p BabyDraWM --all-targets -- -D warnings`.

### Phase 2: Tách Standalone GTK4 Tools & Assets khỏi Compositor
- [ ] Di chuyển `modules/shell/settings/sections/system/qr.svg` (846 dòng) sang `resources/` (hoặc crate settings mới).
- [ ] Tách `settings/` (52 file), `screenshot/editor/` (29 file) và `filedialog.rs` khỏi `compositor/modules/shell/` sang crate riêng trong workspace (hoặc `adapters/inbound/tools/` ở bước trung gian).
- [ ] Đưa `settings`, `bluetoothctl`, `wlr-randr`, `pacman`, `pkexec` sang chạy nền qua `common::threading` để không block UI thread.
- [ ] Đổi tên `compositor/modules/shell/` còn lại (`launcher`, `switcher`, `edge_gesture`, `screenshot/capture`) thành `compositor/overlays/` cho đúng bản chất.
- [ ] Kiểm tra compile và các nhánh CLI (`--settings`, `--screenshot-editor`, `--filedialog`).

### Phase 3: Chuẩn hóa Composition Root & Dependency Injection
- [ ] Hợp nhất `src/bootstrap.rs`, `app/bootstrap/`, `app/wiring.rs`, `app/runtime.rs` thành `src/bootstrap/{mod, cli, env, container, runtime, autostart}.rs`.
- [ ] Loại bỏ `static REGISTRY: OnceLock` trong `application/shortcuts/api.rs`; truyền `Arc<ShortcutRegistry>` trực tiếp qua `container.rs` vào `bridge` và `ShortcutService`.
- [ ] Loại bỏ các `OnceLock`/`AtomicBool` toàn cục không cần thiết ở `configuration/keymap.rs`, `settings/handler.rs`, `window/registry/protocol/metadata.rs`.
- [ ] Rà soát ranh giới Dependency Rule (`domain` -> `std` + `common`; `application` -> `domain` + `common` + `tracing`).

### Phase 4: Regroup Module, Chia File Dài & Gộp File Vụn
- [ ] Tách `edge_gesture.rs` (438d) thành `overlays/edge_gesture/{mod, state, geometry, render}.rs`.
- [ ] Tách `input/touch/gesture/gestures.rs` (348d) thành `edge_pull.rs` và `handlers.rs`.
- [ ] Tách `input/keyboard/filters.rs` (340d) thành `overlay_filter.rs` và `ime_shortcut_filter.rs`.
- [ ] Tách `input/models/state.rs` (275d) theo từng loại thiết bị (`keyboard`, `pointer`, `touch`).
- [ ] Tách `app/bridge.rs` (308d) thành `bridge/{mod, pointer, window, shortcuts, ime}.rs`.
- [ ] Tách `wayland/protocols/delegates/text_input.rs` (298d) thành `text_input/{mod, handler, events}.rs`.
- [ ] Tách `outbound/platform/udev/gpu.rs` (285d) thành `gpu_init.rs` và `surfaces.rs`.
- [ ] Gộp 9 file quá vụn (<15 dòng): `ipc/socket.rs`, `render/elements/blur.rs`, `ports/rotation.rs`, `window/models/state.rs`, `cursor_impl/data.rs`, `input/models/gesture.rs`, `launcher/models/app.rs`, `switcher/models/overlay.rs`, `screenshot/models/canvas.rs`.
- [ ] Kiểm tra quy tắc folder cap trên toàn crate (≤ 6 file `.rs` / folder, không có lone subfolder, không có single-file folder, `mod.rs` thuần khai báo).

### Phase 5: Chuẩn hóa `libs/common`, Tài liệu & Nghiệm thu
- [x] Dùng `use` thay cho các lời gọi inline `crate::...`/`super::...` trên toàn crate (đã rà soát: 0 chỗ còn lại).
- [ ] Di chuyển các `enum` và `const` dùng chung/cấu hình từ `BabyDraWM/src` vào `libs/common/src/enums/` và `libs/common/src/constants/`.
- [ ] Rà soát và xóa các comment `//` / `/* */` còn sót trong code Rust theo chuẩn `rust-hexagonal`.
- [ ] Cập nhật lại sơ đồ cấu trúc trong [crates/BabyDraWM/README.md](file:///home/i4104/repos/BabyDraDE/crates/BabyDraWM/README.md) khớp với cấu trúc mới.
- [ ] Chạy kiểm tra cuối cùng: `cargo fmt --all -- --check`, `cargo clippy -p BabyDraWM --all-targets -- -D warnings`, `cargo test -p BabyDraWM`, `cargo build -p BabyDraWM --bin BabyDraWM`.
