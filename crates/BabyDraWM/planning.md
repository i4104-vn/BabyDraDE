# `crates/BabyDraWM` — Planning kiểm toán Hexagonal / DDD

> Kết quả rà soát **toàn bộ 383 file `.rs` / 111 thư mục** trong `src/`, đối chiếu **trực tiếp từng mục** của rule set `rust-hexagonal` (§1 Layout, §2 Conventions, §3 DDD, §4 Ports & Adapters, §5 Application, §6 Testing, §7 Checklist/Anti-patterns, §8 Commit). Mọi điểm đều có bằng chứng `file:line`.
>
> Khác với `libs/animation` (đã khá sạch), **vấn đề lớn nhất của BabyDraWM là trọng tâm kiến trúc bị lệch về adapters**: README mô tả Hexagonal, nhưng phần lớn "use case" và policy thực tế nằm trong `adapters/inbound/compositor/`, trong khi `application/` chỉ có 2 use case về shortcut.

---

## 0. Kết luận ngắn gọn

| Mức | Số nhóm | Nội dung chính |
|---|---|---|
| 🔴 Vi phạm rõ ràng | 6 | Port nằm trong adapter + chứa type Smithay; port application lộ `OsStr`; domain kéo feature `gtk`/`serde` qua dependency; adapter ghi thẳng vào state application; `mod.rs` có logic; 3 worker dùng sai helper threading |
| 🟠 Cần cải thiện | 9 | Anemic domain, 14 enum + 44 const rời rạc, bool-flag policy, wrapper pass-through, thiếu `dto.rs`/`error_mapper.rs`, cross-adapter coupling, error mapping giả, unsafe thiếu `SAFETY`, phân bổ test lệch |
| 🔵 Tối ưu | 5 | Giữ `Arc<dyn port>`, xử lý poisoning, import `common::threading`, enum `pub` quá rộng, `fn()` port |

**Không nên** "đảo lại toàn bộ compositor". Smithay/udev/Wayland là I/O thật, adapter là nơi ở đúng của chúng. Việc cần làm là **kéo các quy tắc thuần (policy/state machine) từ adapter về domain/application, và dời các port giả từ adapter về application hoặc tách thành internal trait có tên rõ ràng** — từng bước, mỗi commit xanh.

---

## 1. §1 Project Layout — cấu trúc thư mục

### 1.1 Đạt ✅

| Rule | Kết quả kiểm tra thực tế |
|---|---|
| ≤6 `.rs`/thư mục | **0 vi phạm**; max = 6 (8 thư mục ở ngưỡng: `bootstrap`, `ipc/tests`, `screenshot_editor/render`, `canvas/render`, `canvas/handler`, `settings/system/apps`, `input/keyboard`, `blur/models`) |
| Không folder 1 file | **0 vi phạm** (15 folder chỉ có `mod.rs` nhưng đều có ≥2 subfolder) |
| `mod.rs` index thuần | 109/111 sạch; `compositor/mod.rs`, `compositor/app/mod.rs` chỉ `mod` |
| Không glob re-export | **0** `pub use ...::*`; **0** alias `use/pub use ... as ...` (đúng README:325) |
| Composition root | `bootstrap/container.rs:20-55` là nơi duy nhất nối concrete adapter + application service; **0** `crate::bootstrap` trong adapters |
| Không singleton nghiệp vụ trong crate | **0** `OnceLock`/`thread_local!`/global `Atomic` trong BabyDraWM; state nằm ở `BabydraState`/`RuntimeResources` |

### 1.2 Vi phạm 🔴

**V1. `mod.rs` chứa logic và import không đúng chỗ**

- `src/bootstrap/mod.rs:7` — `use std::error::Error;` đặt **sau** 5 dòng `mod`.
- `src/bootstrap/mod.rs:9-17` — `pub(crate) fn run()` với 6 dòng orchestration thật (`init_tracing → cli::dispatch → build_state → run_loop`) ngay trong `mod.rs`. Rule §1: *"Non-leaf mod.rs is a pure index"*. `lib.rs:6` cũng có `use` sau 4 dòng `mod`.
- **Sửa:** dời `run()` vào `bootstrap/runtime.rs` (hoặc file `bootstrap/orchestrator.rs`); `mod.rs` chỉ giữ `mod` + `pub use`. Đồng thời đưa `use` lên đầu `lib.rs`.

**V2. Folder có đúng 1 subfolder**

- `src/adapters/inbound/compositor/platform/` chứa `mod.rs`, `render.rs` và **duy nhất** subfolder `udev` → vi phạm *"Subfolders ≥2 if any exist"*.
- **Sửa:** gộp `render.rs` vào `udev/` thành `udev/frame.rs`, rồi flatten `platform/`; hoặc tách thêm topic folder thứ 2 nếu thực sự có trách nhiệm độc lập.

**V3. `mod.rs` có item không phải index**

- `src/adapters/inbound/compositor/modules/blur/models/mod.rs:7` — `pub(crate) type BlurParams = services::models::BlurConfig;` (type alias, không phải `pub use`). **Sửa:** đặt alias trong `models/params.rs` rồi `pub use params::BlurParams`.

### 1.3 Cần cải thiện 🟠

- `src/bootstrap/autostart.rs:5-10` — `enabled_commands()` parse/comment-trim là **quy tắc nghiệp vụ** nằm trong composition root (có test ở `:66-100`). Nên chuyển vào `domain` hoặc `application`.
- `src/bootstrap/cli.rs:10-27` — parse CLI + validate geometry (`width > 0 && height > 0`) là việc của inbound adapter, không phải bootstrap.
- `src/adapters/inbound/ipc/mod.rs:1-3` dùng `pub mod` trong khi mọi sibling inbound dùng `pub(crate) mod` → không đồng nhất cấu trúc cùng layer (rule §2 "Every folder in the same layer must share the exact same structure").
- `src/adapters/inbound/ipc/mod.rs:8-12` re-export 14 item từ `common::protocol` qua adapter → một item có 2 path (`common::protocol::Event` và `ipc::Event`).

---

## 2. §2 Uniform conventions — enum/const, import, comment, wrapper, threading, error

### 2.1 Enum & const chưa tập trung về `libs/common` 🔴

Kiểm toán thực tế: **14 enum + 44 const** được định nghĩa ngay trong feature crate (grep ban đầu chỉ thấy 5/26 do bị attribute che).

| Nhóm | Ví dụ `file:line` | Đề xuất xử lý |
|---|---|---|
| Enum `pub`/crate-boundary | `application/shortcuts/registry/error.rs:4` `RegistrationError`; `adapters/inbound/ipc/connection.rs:12` `ReadResult`; `adapters/inbound/compositor/modules/window/models/animation.rs:12` `WindowAnimation`; `overlays/launcher/search/models.rs:17,34` `SearchCategory/SearchAction`; `screenshot_editor/models/drawing.rs:2,172` `Drawing/Tool` | Chuyển vào `libs/common/src/enums/` — đây là ontology, dù `lib.rs:1-4` giấu module nên hiện chỉ là "pub quá rộng" chứ chưa phải API ngoài |
| Enum private nội bộ | `layer_shell.rs:18` `LayerLockPhase`, `keyboard.rs:22` `ChordKey`, `filedialog.rs:62` `ChooserAction`, `apps/service.rs:25` `AppAction`, `power/battery.rs:6` `Profile`, `ipc/router/state.rs:13` `State`, `sidebar.rs:13` `IconKind` | Giữ tại chỗ theo rule "private by default"; ghi rõ ngoại lệ trong doc này để reviewer không tưởng sót |
| Const domain | `domain/motion.rs:5-7` `TOOLBAR_SLIDE_DISTANCE/ENTER/EXIT` | **Bắt buộc chuyển** vào `common::constants::visual::animation` — đang là magic number trong domain |
| Const cụm adapter | `blur/shaders/sources.rs:1,3,22,50,83` (5 shader); `sidebar.rs:26,28,61,82,109` (5 nav); `clipboard.rs:9-16` (8 layout); `sound_effects.rs:5-8`; `keymap.rs:10-11`; `settings/models.rs:5-7`; `ipc/router/state.rs:5-8`; `drawing_render.rs:58,133`; `drawing.rs:50,183`; `shape.rs:6`; `pictures.rs:5` | Chuyển các hằng visual/keyboard/layout dùng chung; giữ shader source & path riêng của adapter |

> **Phân xử xung đột rule:** §2 bắt "mọi enum/const về common", nhưng §2 cũng bắt "private by default". Với enum/const chỉ dùng nội bộ một module, chọn **private tại chỗ**; chỉ dọn về `common` khi item là ontology dùng ở ≥2 module/crate. Cách này tránh tạo public API rác.

### 2.2 Import không ở đầu file 🟠

- `src/lib.rs:6`, `src/bootstrap/mod.rs:7` — đã nêu ở V1.
- ~28 call-site dùng đường dẫn đầy đủ `common::threading::spawn_named(...)` thay vì import ở đầu: `wifi/page.rs:97,158,210`, `vpn.rs:80,101,120,241`, `bluetooth/page.rs:126,198,231,258`, … Chỉ `apps/service.rs:1` làm đúng. **Sửa:** `use common::threading::spawn_named;` ở đầu mỗi file.

### 2.3 Comment & unsafe 🟠

- **0** comment inline `//` / block `/* */` thật (đúng rule hexagonal); **15** dòng rustdoc trong 383 file — quá ít cho crate có public API (`lib.rs:8` `run`).
- **53** vị trí `unsafe`, nhưng chỉ **2** dòng `// SAFETY:` (`gpu/init.rs:58,77`). README:329-330 tự yêu cầu SAFETY comment; nhiều `pub(crate) unsafe fn` không có `# Safety` docs: `blur/shaders/compile.rs:7,32,50,77,107,111,115`, `blur/pipeline/state.rs:14,49,125`, `blur/pipeline/passes.rs:13,93,161,174`, `blur/models/cache.rs:17,53,64`, `blur/models/gl_state.rs:32`, `app/state.rs:119`, `titlebar/theme.rs:39,55`, `capture/render.rs:117,121,125`.
- **Cách hiểu:** rule "0 comment" của hexagonal nhắm vào comment giải thích code; `// SAFETY:`/`# Safety` là **tài liệu an toàn bắt buộc**, không vi phạm tinh thần. Cần bổ sung SAFETY cho mọi unsafe block/unsafe fn, ưu tiên nhóm `blur/`.

### 2.4 Pass-through wrapper 🔴/🟠

Rule: *"Không giữ hàm chỉ forward args rồi trả kết quả"*. Mẫu điển hình:

| File | Hàm |
|---|---|
| `overlays/capture/implementation.rs:9-15` | `trigger(state) → state.request()`, `take_requested(state) → state.take()` |
| `overlays/launcher/search/state/models.rs:56,60,64,72,76,84,104` | `text/caret/selection/presence/input_frame/animation_tick/clear` → `self.text.*` |
| `overlays/switcher/models/switcher.rs:38,42,46,50,64` | → `self.animation.*` |
| `modules/input/models/pointer.rs:49,53` | `consume/should_forward` → `self.forwarding.*` |
| `ipc/sender.rs:132-134` | `shutdown()` → `self.writer.shutdown()` |
| `app/state.rs:132`, `app/models/facade/state.rs:166` | `reload_input_config()` → `self.config.reload()`, `reload_shortcuts()` → `self.shortcuts.reload()` |
| `ipc/router/lifecycle.rs:26` | `add_connection()` → `self.insert_peer(None)` |

**Sửa:** gọi thẳng đích ở call-site. Giữ wrapper chỉ khi có validation/mapping/orchestration (các impl trait như `keymap.rs:69`, `apps/service.rs:1` forwarding là hợp lệ — rule cho phép trait impl).

### 2.5 Threading 🔴

Rule: *"long-running worker dùng `spawn_registered`/`spawn_worker` (respecting StopReceiver), shutdown_all lúc tắt"*.

- ✅ 0 raw `std::thread::spawn`; 28 `spawn_named`; 1 `spawn_registered` (`keymap.rs:75` với `stop.sleep_or_stop` ở `:79`); `shutdown_all()` ở `lib.rs:10`.
- ❌ 3 chỗ dùng `spawn_named` cho worker chạy dài, không có stop handle → không bị `shutdown_all` dừng:
  - `wayland/models/clipboard.rs:63` + vòng `loop` ở `:67-79`.
  - `tools/settings/sections/system/apps/service.rs:148-152` + `for line in BufReader::new(pipe).lines()`.
  - `tools/settings/handler.rs:31-34` + blocking `child.wait()`.
- **Sửa:** đổi sang `spawn_registered`/`spawn_worker` và dùng `stop` để thoát vòng lặp.

### 2.6 Error flow 🟠

- ✅ Không có `serde_json::Error`/`smithay` error/`glib::Error` lọt vào `domain`/`application`.
- ❌ `adapters/outbound/configuration/keymap.rs:26-40` nuốt `io::Error`/`toml::Error` bằng `tracing::warn!` rồi `return Vec::new()`; `:68-71` `impl ShortcutRepository::load` luôn `Ok(load())` → nhánh `ConfigError` trong application là **dead code**. README:359 yêu cầu "map error external sang error application" — ở đây không map mà bỏ qua.
- **Sửa:** `load() -> Result<Vec<Shortcut>, ConfigError>` với `From<io::Error>`/`From<toml::de::Error>`; watcher (`keymap.rs:74-90`) log lỗi thay vì âm thầm thay state.
- `application/ports/usecase.rs:20` `LoadGesturePolicy = fn() -> GesturePolicy` — port dạng function pointer, **không có error channel**; đổi thành trait `LoadGesturePolicy { fn load(&self) -> Result<GesturePolicy, ConfigError> }`.

### 2.7 Log/tracing trong application 🟠

`shortcut_service.rs:19,44,50` và `registry/store.rs:57` gọi `tracing::warn!` trực tiếp trong layer use-case → side effect hạ tầng. Nên trả lỗi/events về application và log ở adapter/bootstrap (hoặc inject `Notifier` port).

### 2.8 serde lọt vào application qua `common` 🟠

`registry/entry.rs:3`, `registry/store.rs:6` dùng `common::ShortcutBinding/ShortcutTarget` — các type này `#[derive(Serialize, Deserialize)]` (`libs/common/src/shortcuts.rs:2,4,10,19`). Dù feature `serde` được bật ở `Cargo.toml:33`, rule §4/§7 yêu cầu giữ serde ở adapter. **Sửa:** application dùng domain model riêng (`ResolvedShortcut`/`ShortcutCommand`), map DTO↔domain trong `adapters/outbound/configuration/keymap.rs` (đã có `ConfigFile` ở `:15-19` — mở rộng mapper ở đây).

---

## 3. §3 DDD building blocks

### 3.1 Anemic domain 🔴 (vấn đề lớn nhất)

- `domain/` chỉ **12 file**, không có aggregate/tracked ID/domain error/domain event (`rg` trả 0 cho `struct *Id`, `enum *Event`, `impl Error` trong `domain/`).
- Trong khi đó, các state machine/policy thật nằm ở adapter:

| File | Nội dung thuần có thể đưa về domain |
|---|---|
| `overlays/edge_gesture/geometry.rs:6,8-111` (9.2 KB) | ngưỡng kích hoạt, lọc hướng, toán vùng overlay, smoothing — phụ thuộc `ui_kit::…EdgeGestureShape/Side` (UI type) |
| `overlays/switcher/state/handler.rs:12-176` + `models/switcher.rs:68-180` | chọn/wrap alt-tab, key-repeat, quyết định đóng — đang lẫn `gtk4::Pixbuf` & smithay `Window` |
| `modules/blur/engine/rules.rs:11,30-146` (6.1 KB) | rule áp dụng blur (wildcard, namespace loại trừ, match app/title) — policy thuần + I/O config |
| `modules/window/animation/lifecycle.rs:12-167` (5.8 KB) | state machine chuyển trạng thái cửa sổ, focus handoff, invariant `:22,35,51-56,70-73` — **ứng viên aggregate rõ nhất** |
| `modules/auto_rotate/controller.rs:30-52` (5.7 KB) | policy xoay (ngưỡng đọc ổn định, baseline/output, chọn touch transform) |

- Thêm `modules/input/gestures.rs:6-82`, `input/touch/gesture/edge_pull.rs:62-94`, `app/state.rs:142-169` — rule `GesturePolicy → WindowIntent`/chọn cursor.

**Sửa (theo rule "right-size"):** không dời Smithay/GTK. Tách **phần quyết định thuần** thành domain service/value object nhận số liệu đã map (`Intent`, `WindowId`, `Transform` của riêng domain), adapter chỉ map event → gọi domain → map result. Bắt đầu với `window/animation/lifecycle.rs` và `blur/engine/rules.rs` (lợi ích test cao nhất).

### 3.2 Value object & bool flag 🟠

- `domain/gesture.rs:2-16` — `GesturePolicy` có **8 bool flag** + field `pub(crate)`, không có constructor validate ("must be X if Y" không được type hóa). Rule §3: *"Model lifecycle states with enums/typestates instead of bool flags"*; value object cần field private + `try_new`.
- `domain/shortcuts/models.rs:4-9` — `Shortcut { modifiers, key, command, enabled }` public field, không validate (command rỗng bị chặn ở adapter/page khác nhau).
- `domain/window/geometry.rs:2-17` — `Point/Size/Rectangle<T>` public field, `Size` âm vẫn hợp lệ.
- `domain/window/titlebar.rs:28` — `TitlebarLayout::new(width, _maximized: bool)`: tham số bool **không dùng**; `:55-61` `button()` dùng `unwrap_or_default()` → trả `(0,0)` thay vì báo action không hợp lệ (invariant bị giấu).

**Sửa:** newtype validate cho `GesturePolicy` (hoặc ít nhất tách enum `SwipeAction`/`TapAction` thay 8 bool), `Shortcut::try_new`, `Size::try_new(non-negative)`, bỏ `_maximized`, đổi `button()` → `Option<Point<f64>>` hoặc `expect("action is one of the 3 layout buttons")`.

### 3.3 Chưa có domain error/event (thông tin)

Không có `DomainError` — chỉ có `ConfigError`/`LaunchError` (application) và `RegistrationError` (application). Nếu tách aggregate ở §3.1, thêm domain error tương ứng và map lên `ApplicationError` rồi transport (rule §2 "never skip layers").

---

## 4. §4 Ports & Adapters

### 4.1 Port nằm trong adapter + chứa type framework 🔴 (vi phạm lớn nhất)

`src/adapters/inbound/compositor/ports/input.rs` và `system.rs` định nghĩa **9 trait** đúng trong adapter, nhưng nội dung là port/application facade:

- `input.rs:11-29` import Smithay: `Space<Window>`, `WlSurface`, `Serial`, `KeyState`, `AxisFrame`, `Gesture*Event`, `ResizeEdge`, `Layer`, `Transform`.
- `input.rs:43-60` `WindowControl` (17 method), `:62-78` `HitTestQuery`, `:80-99` `InteractionBuffer` (20 method), `:101-152` `SeatSink` (25 method), `:154-162` `InputContext` = **supertrait bundle của 6 trait**.
- `system.rs:11-24` `SystemActions` trộn cả `reload_config`, `reload_shortcuts`, `shortcut_command`, `launch_command`, `lock_screen`, `trigger_screenshot`, `open_settings` — **use case của application**, không phải adapter mechanics.
- `system.rs:65-70` `RotationTarget` là **outbound port** đúng nghĩa (đọc/áp transform output) nhưng lại nằm ở inbound adapter, implement tại `auto_rotate/runtime/target.rs:8`.
- `input.rs:9` vừa `use common::{CaretSelection, CaretUnit}` vừa `pub(crate) use common::{…}` — import trùng.

**Rule bị vi phạm:** §4 *"Outbound ports speak in domain language, not SQL/HTTP/framework"*; §4 *"Keep port traits small and cohesive (ISP)"*; §7 anti-pattern *"Leaky repository port"* (ở đây là leaky input port); §5 *"zero business rules in use case — only orchestration"* nhưng use case lại nằm trong trait của adapter.

**Sửa (3 bước, không làm một lần):**
1. Đổi tên folder thành `adapters/inbound/compositor/contracts/` (hoặc `internal_ports/`) để **thừa nhận đây là internal seam**, không phải port Hexagonal; bỏ `InputContext` bundle, tách ISP theo handler cần gì.
2. Dời use case thuần (`reload_config`, `reload_shortcuts`, `launch_command`, `shortcut_command`) vào `application/ports` + handler; `BabydraState` chỉ implement adapter seam mỏng gọi application.
3. Dời `RotationTarget` sang `application/ports/` (outbound port thật), adapter `auto_rotate` implement.

### 4.2 Port application lộ OS type 🔴

`application/ports/usecase.rs:4,15-18`:

```rust
use std::ffi::OsStr;
fn spawn(&self, command: &str, wayland_display: &OsStr) -> Result<Self::Child, LaunchError>;
```

Rule §4: port phải nói ngôn ngữ domain, không `OsStr`/`WlSurface`. **Sửa:** newtype `WaylandDisplay(String)` trong domain; map sang `OsStr` trong `adapters/outbound/process/launcher.rs`. Thêm `type Child` → `Result<ChildHandle, LaunchError>` để không lộ kiểu hệ thống.

### 4.3 Adapter ghi thẳng vào state của application 🔴

- `application/shortcuts/service/shortcut_service.rs:30-32` — `shared() -> &Arc<RwLock<Vec<Shortcut>>>` lộ内部结构.
- `bootstrap/container.rs:25` — `keymap::spawn_watcher(shortcuts.shared().clone())`.
- `adapters/outbound/configuration/keymap.rs:74-90` — watcher **tự ghi** `*shared.write() = load()` tại `:84`, **bypass** use case `ShortcutService::reload()` (`shortcut_service.rs:39-46`).

Rule §5: application điều phối; adapter không được tự sửa state application. **Sửa:** inject closure/`ReloadShortcuts` port vào watcher, gọi `shortcuts.reload()`; bỏ `shared()` khỏi public API hoặc chuyển thành `snapshot() -> Vec<Shortcut>` (CQRS-lite).

### 4.4 Cross-adapter coupling 🟠

- `adapters/inbound/compositor/app/state.rs:12-13`, `app/models/facade/runtime.rs:10-11` — import trực tiếp `ipc::{BusSender, Event, CONFIG_RELOAD_TOPIC}` và `tools::settings::SettingsLauncher` (pub(crate) tại `settings/handler.rs:4,9`) — implementation của adapter khác, không phải port.
- `adapters/inbound/compositor/modules/auto_rotate/runtime/target.rs:1` — inbound adapter gọi thẳng outbound `adapters::outbound::display::configured_transform`, bypass application/domain port.
- Tương tự tại `app/bridge/{window,shortcuts,router,ime}.rs`, `app/models/bridge/system.rs:6`, `modules/window/ops.rs:7`.
- **Sửa:** đưa capability cần dùng vào `application/ports` (hoặc `compositor/contracts` đã đổi tên ở 4.1), wire ở `bootstrap/container.rs`.

### 4.5 Scope framework trong adapter ✅ / ⚠️

- ✅ `serde`/`toml` đúng chỗ: `adapters/outbound/configuration/keymap.rs:3,15-19` (`ConfigFile` DTO), map sang `Shortcut` domain ở `:44-59`.
- ✅ ACL có: `adapters/outbound/configuration/gesture.rs:3-24` map `services::models::GestureConfig` → `domain::GesturePolicy`.
- ⚠️ `adapters/inbound/ipc/mod.rs:8-12` re-export 14 type từ `common::protocol` → hai path cho cùng item; chọn một canonical path.
- ⚠️ `application/ports/errors.rs:4-6,17-19` — error struct `message: String`, không có variant/source; khi déjà §4.2 thêm port lỗi, chuyển sang enum `thiserror` hoặc ít nhất `source()`.

### 4.6 Standard adapter folder chưa đúng 🔴/🟠

Rule §2: inbound adapter folder gồm `mod.rs`, `router.rs`, `dto.rs`, `error_mapper.rs`, `handlers/<topic>.rs`. Thực tế **toàn crate không có file nào tên `dto.rs` hay `error_mapper.rs`** (glob xác nhận); `ipc/router/` là folder chứa `state/delivery/lifecycle/routing` (state machine transport), không phải router wiring; `BusError`/`ProtocolError` được map rời rạc ở 10+ chỗ (`ipc/router/lifecycle.rs:109`, `ipc/sender.rs:10`, `ipc/connection.rs:46,56`, `app/bus/host.rs:108,131,140`, …).

**Sửa (right-size):** không cần DTO cho mọi UI handler, nhưng với `ipc/` (có serde + protocol) nên có:
```text
adapters/inbound/ipc/
├── mod.rs
├── router.rs          # wiring (thay cho router/ state machine)
├── dto.rs             # Envelope/Message/Request/Response map từ common::protocol
├── error_mapper.rs    # ProtocolError/BusError/io::Error ->BusError/ApplicationError
├── connection.rs
├── sender.rs
└── handlers/{bus,config,ime,lock,window}.rs
```
Giữ `router/{state,delivery,lifecycle,routing}.rs` nếu state machine transport đủ phức tạp, nhưng đổi tên thành `protocol/` để khỏi nhầm với router wiring.

---

## 5. §5 Application layer — use case

Hiện application chỉ có: `ShortcutRegistry` (`registry/store.rs`), `ShortcutService` (`service/shortcut_service.rs`) và 4 port trait. So với 383 file adapter, đây là **application gần như trống** — vì các use case khác nằm ở `SystemActions` (`system.rs:11-24`) và `BabydraState`.

**Đề xuất tối thiểu (không viết lại compositor):**

| Use case mới | File | Port cần |
|---|---|---|
| `ReloadConfiguration` | `application/config/reload.rs` | `LoadGesturePolicy` (trait, §2.6), `ReloadShortcuts` |
| `ResolveShortcut` | `application/shortcuts/service/shortcut_service.rs` (đã có) | `ShortcutRepository`, `CommandLauncher` |
| `ApplyWindowTransition` | `application/window/transition.rs` | repository/state port do domain aggregate định nghĩa |
| `ToggleOverlay` | `application/overlay/toggle.rs` | `OverlayBridge` (dời từ adapter) |

Mỗi file theo đúng 4 phần của rule §2: Input struct → Output struct → Handler::{new, execute} → `#[cfg(test)] mod tests` với fake in-memory.

---

## 6. §6 Testing strategy

| Layer | Số `#[test]` (đếm được) | Đánh giá |
|---|---|---|
| domain | 8 | ✅ unit thuần, 0 I/O (`parser.rs`, `matcher.rs`, `models.rs`, `geometry.rs`, `titlebar.rs`) — nhưng **chưa test invariant** của value object (§3.2) |
| application | 14 | ✅ có fake tự viết (`service/tests.rs`, `registry/tests.rs`), không mock framework |
| adapters | 53 | ⚠️ phần lớn là UI/IPC; `README:373-375` thừa nhận test IPC phụ thuộc quyền socket → flaky trong sandbox |
| bootstrap | 0 | ⚠️ `autostart.rs:66-100` có test nhưng nằm trong composition root (nên dời cùng logic) |

**Khuyến nghị:**
1. Khi dời policy ở §3.1 về domain, viết unit test thuần cho từng rule (không cần Smithay display).
2. Với IPC: tách protocol test thuần (Envelope encode/decode qua buffer) khỏi integration test socket; đánh dấu test cần quyền bằng feature/env riêng.
3. Thêm contract test cho outbound adapters (`KeymapRepository`, `ShortcutCommandLauncher`) dùng temp dir thay vì config thật.

---

## 7. §7 Checklist & anti-patterns — verdict

| Checklist item | Verdict |
|---|---|
| Domain compile không có DB/HTTP/UI/serialization import | ⚠️ Source sạch, nhưng **feature leak** qua `Cargo.toml:32` (`animation/gtk`) & `:33` (`common/serde`) |
| Value object validate lúc tạo | ❌ `GesturePolicy`, `Shortcut`, `Size` field public, không validate |
| Aggregate enforce invariant qua method | ❌ Chưa có aggregate; state machine nằm ở adapter |
| Port dùng domain type, không DTO/DB row | ❌ `OsStr` (`usecase.rs:17`), Smithay types (`ports/input.rs`), serde DTO (`ShortcutBinding`) |
| `serde`/framework confined to adapters | ⚠️ serde đúng chỗ nhưng `common` bật featureuniversal; tracing trong application |
| Import đầu file | ❌ `lib.rs:6`, `bootstrap/mod.rs:7` |
| 0 comment inline | ✅ (ngoại trừ 2 `// SAFETY:` cần bổ sung thêm) |
| Enum/const ở `common` | ❌ 14 enum + 44 const inline |
| Threading qua `common::threading` | ⚠️ Đúng helper nhưng 3 worker sai loại |
| Domain/application có unit test nhanh | ✅ có, nhưng mỏng so với adapter |

**Anti-pattern hiện diện:** *Anemic domain* (§3.1), *Leaky port* (§4.1-4.2), *Adapter-centric design* (§5). **Không có:** global singleton state, cross-aggregate object graph, over-abstraction (port tuy to nhưng có nhu cầu thật).

---

## 8. §8 Commit convention — lộ trình đề xuất

Mỗi commit tự build + test xanh, scope theo layer:

1. `refactor(bootstrap): move run orchestration out of mod.rs and fix import order`
2. `refactor(adapters): flatten compositor/platform and move BlurParams out of mod.rs`
3. `refactor(common): centralize toolbar/gesture constants and public ontology enums`
4. `fix(application): replace OsStr with WaylandDisplay in AutostartLauncher port`
5. `refactor(adapters): turn compositor ports into internal contracts and restore ISP`
6. `refactor(application): move SystemActions use cases out of adapter; add RotationTarget port`
7. `fix(application): route keymap watcher through ReloadShortcuts port and map ConfigError`
8. `refactor(adapters): add ipc dto/error_mapper and remove pass-through wrappers`
9. `refactor(adapters): use registered workers for clipboard, apps-scan and settings-wait`
10. `refactor(domain): add GesturePolicy/Shortcut/Size validated constructors`
11. `refactor(domain): extract window transition state machine from compositor adapter`
12. `refactor(domain): extract blur applicability rules into a domain service`
13. `test(domain): add invariant tests and decouple IPC protocol tests from sockets`
14. `docs(adapters): add SAFETY comments to unsafe blocks and rustdoc to public API`

---

## 9. Cấu trúc mục tiêu (tóm tắt thay đổi)

```text
crates/BabyDraWM/src/
├── lib.rs                         # use ở đầu; chỉ pub fn run()
├── bootstrap/
│   ├── mod.rs                     # thuần mod/pub use
│   ├── orchestrator.rs            # ← dời run() từ mod.rs
│   ├── container.rs               # giữ nguyên; bỏ shared() wiring
│   ├── cli.rs, env.rs, runtime.rs, autostart.rs
├── domain/                        # mở rộng policy thuần
│   ├── gesture.rs                 # GesturePolicy validate + enum action
│   ├── motion.rs                  # const dời sang common
│   ├── shortcuts/{models,parser,matcher}.rs
│   ├── window/{geometry,titlebar,visual}.rs
│   ├── transition.rs              # ← từ compositor/modules/window/animation/lifecycle.rs
│   └── blur_rules.rs              # ← từ compositor/modules/blur/engine/rules.rs
├── application/
│   ├── ports/{mod,usecase,errors,clock,config,overlay}.rs
│   ├── config/reload.rs           # ← từ SystemActions
│   ├── window/transition.rs       # use case mới
│   └── shortcuts/{registry,service}/...  # giữ nguyên
└── adapters/
    ├── inbound/
    │   ├── ipc/{mod,router,dto,error_mapper,connection,sender,handlers/}.rs
    │   ├── tools/...              # giữ, đổi pub mod -> pub(crate) mod
    │   └── compositor/
    │       ├── contracts/         # ← đổi tên từ ports/ (internal seam, ISP)
    │       ├── modules/...        # dời policy thuần ra domain
    │       └── overlays/...       # dời state machine thuần ra domain/application
    └── outbound/
        ├── configuration/{mod,keymap,gesture}.rs   # map error đúng
        ├── display.rs
        └── process/launcher.rs
```

---

## 10. Definition of Done

```sh
cargo fmt --all -- --check
cargo check -p BabyDraWM --all-targets
cargo clippy -p BabyDraWM --all-targets -- -D warnings
cargo test  -p BabyDraWM
cargo build -p BabyDraWM --bin BabyDraWM
```

Ngưỡng `rg` sau mỗi commit:

| Kiểm tra | Kỳ vọng |
|---|---|
| `crate::adapters\|crate::bootstrap` trong `domain/`, `application/` | 0 |
| `smithay\|gtk4\|glib\|serde` trong `domain/` | 0 |
| `OsStr\|WlSurface\|Space<` trong `application/ports/` | 0 |
| `std::thread::spawn` trong toàn crate | 0 |
| `spawn_named` trong vòng `loop` chạy dài | 0 |
| `pub use ...::*` / `use ... as ...` | 0 |
| `//` comment không phải `// SAFETY:` | 0 |
| enum/const mới ngoài `libs/common` | chỉ private có lý do (§2.1) |
| folder >6 `.rs` / folder 1 subfolder | 0 |

---

## 11. Quyết định giữ nguyên (tránh đảo không cần thiết)

- **Smithay/udev/Wayland nằm ở `adapters/inbound/compositor`** — đúng: chúng là event driver thật, không phải domain.
- **`platform` thuộc inbound** (README:322-324) — đúng; chỉ sửa rule "subfolder ≥2".
- **`bootstrap/container.rs` là composition root duy nhất** — đúng, không dời wiring vào application.
- **`Arc<dyn …>` trong application ports** — giữ; tránh nhiễm type parameter vào `BabydraState` và handler.
- **`ipc/router/{state,delivery,lifecycle,routing}.rs`** — giữ nguyên nếu là state machine transport; chỉ đổi tên folder nếu cần phân biệt với wiring router.
- **0 global state trong BabyDraWM** — đạt; chỉ các `OnceLock` trong `libs/services` cần đánh giá riêng (không thuộc scope crate này nhưng là rủi ro thực tế khi test song song).
- **"0 comment inline"** — giữ; chỉ bổ sung `// SAFETY:`/`# Safety` (tài liệu an toàn) và rustdoc tối thiểu.
