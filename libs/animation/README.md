# `libs/animation` — Kiến trúc & tài liệu module

Crate `animation`: **nguyên tố animation độc lập với frame-rate**, dùng chung cho UI (BabyDraDE, ui-kit) và compositor (BabyDraWM).

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `libs/animation/` |
| Số file `.rs` | **56** (55 `src/` + 1 `tests/`) |
| Tổng dòng | **5580** (`src/` 5424 + `tests/` 156) |
| Dependency | `common` (bắt buộc), `gtk4` + `glib` (tuỳ chọn, feature `gtk`) |
| Test | **65 passed** (`cargo test -p animation --all-features` — 62 lib + 3 integration); **58 passed** khi không bật feature `gtk` |
| Comment trong code | **0** |
| Re-export từ `common` | **0** — người dùng tự `use common::…` |

---

## 1. Cây thư mục

Chữ số trong ngoặc = số dòng. Số sau tên thư mục = `file .rs / subdir`.

```text
libs/animation/
├── Cargo.toml                        # dep: common; optional: gtk4, glib; feature gtk
├── tests/                            (1 file)
│   └── router_flow.rs                (156)  integration: spec → router → frame, 0 GTK
└── src/                              (1 file / 3 subdir)
    ├── lib.rs                        (24)   facade: 3 mod pub + re-export API
    │
    ├── domain/                       (6 file / 3 subdir)   ← lõi thuần, 0 GTK
    │   ├── mod.rs                    (15)   index
    │   ├── animation.rs              (261)  SlotId, TrackInstruction, LayerSpec,
    │   │                                    AnimationSpec, AnimationSource
    │   ├── cancel.rs                 (10)   trait Cancel (+ blanket impl cho closure)
    │   ├── frame.rs                  (87)   GpuTransform + GpuFrame
    │   ├── property.rs               (511)  GpuAnimator — state machine per-property
    │   ├── time.rs                   (60)   tick_between (pub(crate)), Tween::cache_tick
    │   ├── easing/                   (5 file)              ← đường cong, 0 I/O
    │   │   ├── mod.rs                (8)
    │   │   ├── ext.rs                (54)   EasingExt::apply cho common::enums::Easing
    │   │   ├── standard.rs           (172)  24 hàm: quad/cubic/sine/quart/quint/expo/circ
    │   │   ├── overshoot.rs          (105)  10 hàm: back / elastic / bounce
    │   │   └── tests.rs              (115)  31 curve + 7 test
    │   ├── motion/                   (1 file / 3 subdir)   ← bộ dao động thời gian
    │   │   ├── mod.rs                (7)
    │   │   ├── tween/                (mod 3, handler 157, render 158)
    │   │   ├── spring/               (mod 4, handler 136, render 118, solver 53)
    │   │   └── stagger/              (mod 3, handler 59, render 69)
    │   └── presets/                  (2 file / 4 subdir)   ← catalog preset (domain-side)
    │       ├── mod.rs                (19)   index export thống nhất
    │       ├── window.rs             (278)  WindowMotion + WindowFrame
    │       ├── lock_screen/          (mod 9, layer 127, screen 220)
    │       ├── overlays/             (mod 7, search 100, shake 17, switcher 150)
    │       ├── presence/             (mod 11, dock 114, fade 51, panel 102,
    │       │                          pop 47, visualizer 47)
    │       └── slide/                (mod 5, motion 44, resize 139)
    │
    ├── application/                  (3 file / 1 subdir)   ← orchestration, 0 GTK
    │   ├── mod.rs                    (11)   index
    │   ├── router.rs                 (684)  AnimationRouter (+ 9 test)
    │   ├── testing.rs                (135)  FakeRenderEngine, FakeTarget (cfg(test))
    │   └── ports/                    (4 file)              ← port theo role
    │       ├── mod.rs                (7)
    │       ├── render.rs             (41)   RenderId, RenderTick, RenderEngine,
    │       │                                RenderEngineMut
    │       ├── target.rs             (65)   AnimationTarget, TargetBinding, SourceBinding
    │       └── play.rs               (56)   PlayOptions, AnimationHandle, PendingCallback
    │
    └── adapters/                     (2 file / 1 subdir)   ← implement port
        ├── mod.rs                    (4)
        ├── gpu.rs                    (252)  GpuRenderEngine + revision/presentation dedup
        └── gtk/                      (5 file, feature `gtk`)
            ├── mod.rs                (11)   facade re-export (+ alias PlayOptions)
            ├── runner.rs             (265)  play/play_all/play_source/play_sources/
            │                                sample/cancel + tick driver (+ 6 test)
            ├── target.rs             (119)  GtkGpuTarget — apply GpuFrame lên widget
            ├── generation.rs         (50)   AnimationGeneration + GenerationGuard
            └── visualizer.rs         (48)   run_audio_visualizer()
```

## 2. Nguyên tắc kiến trúc

```text
apps / ui-kit
    │  gọi preset + animation::gtk facade
    ▼
adapters/gtk ──────────────► application ◄────────────── adapters/gpu
(facade, target)             (router + ports)            (RenderEngine impl)
                                   │
                                   ▼
                                 domain
                        (spec, source, animator, motion,
                              easing, presets/)
                                   │
                                   ▼
                                 common
```

1. **`domain/`** — thuần dữ liệu và toán animation: `AnimationSpec`, `AnimationSource`, `GpuAnimator`, `Tween`/`Spring`/`Stagger`, easing, `domain/presets/`. Không biết GTK, không biết app.
2. **`application/`** — `AnimationRouter` điều phối vòng đời animation. Định nghĩa các port trong `application/ports/` theo role:
   - `render.rs` — `RenderEngine` (insert/remove/get/advance/is_animating_at, trả `RenderTick`, đúng 5 method router gọi) + `RenderEngineMut: RenderEngine` (ISP — `get_mut` chỉ dùng trong test).
   - `target.rs` — `AnimationTarget` (nhận `GpuFrame`, tự báo còn sống) + `TargetBinding` / `SourceBinding`.
   - `play.rs` — `PlayOptions` (`on_complete`, `on_cancel`, `cancel`), `AnimationHandle`, `PendingCallback`.
3. **`adapters/`** — cài đặt port:
   - `gpu::GpuRenderEngine`: quản lý animator, dedup presentation theo revision, giữ nguyên hành vi scheduler cũ.
   - `gtk`: chuyển frame thành opacity/transform CSS, facade thread-local chạy trên GTK frame clock.
4. **`domain/presets/`** — ghép property + duration/easing thành hiệu ứng có nghĩa. Preset khai báo trả `AnimationSpec`; preset có trạng thái implement `AnimationSource`. Nằm trong `domain/` nên compiler chặn adapter `use` sai đường (adapter chỉ được `use crate::domain::…`), không import GTK.
5. **Visibility**: module con private, `pub use` ở biên. Hằng số/enum dùng chung sống ở `libs/common`.
6. **Không comment trong code** — ý định biểu diễn bằng tên type/fn/field.
7. **Không wrapper pass-through** — call site gọi thẳng preset + facade.
8. **Composition root giữ tại `adapters/gtk/runner.rs`** — thread-local `AnimationRouter::new(GpuRenderEngine::new())` ở đây là composition root có chủ đích: điểm mà port của application gặp concrete GPU adapter. Chuyển wiring này vào `application/` sẽ buộc layer application phụ thuộc `adapters/gpu` — đảo ngược dependency rule.
9. **Static dispatch: giữ `Box<dyn RenderEngine>` + `Box<dyn AnimationTarget>`** — router đã `!Send` (sống trong `thread_local`), generic sẽ nhiễm type parameter vào mọi chữ ký (`AnimationRouter<GpuRenderEngine, GtkGpuTarget>` trong static, facade và test) trong khi lợi ích chỉ là vài vtable call mỗi frame so với việc ghi CSS mỗi frame. `AnimationSource` + callback giữ `dyn` có chủ đích (nguồn đa dạng, closure one-shot).
10. **Vị trí presets: `domain/presets`** — catalog phía domain, ranh giới do compiler enforce (mục 4).
11. **Root re-export `GpuRenderEngine` (`lib.rs:6`)** — tiện ích cho call site; ranh giới layer vẫn là `animation::adapters::gpu`.
12. **Đường dẫn `PlayOptions`** — canonical là `animation::PlayOptions`; `animation::gtk::PlayOptions` là alias có chủ đích (cùng type, hai path).
13. **Chính sách type common: giữ "0 re-export"** — người dùng tự `use common::…` (bảng đầu trang).
14. **Chính sách docs: giữ "0 comment"** — trade-off: `cargo doc` thưa, ý định sống ở README này + tên type/fn.
15. **`SlotId::MAIN/BACKDROP/CARD/CONTENT` giữ tại chỗ** (`domain/animation.rs`) — mọi consumer trong repo đều dùng typed const `SlotId::…`; `common` nằm dưới `domain` không thể đặt tên type `SlotId` nên hằng số `'static str` ở đó chỉ làm mất type safety, không mang lại gì cho cross-crate. Chúng là ontology của `SlotId`, không phải hằng số visual kiểu `FRAME_INTERVAL`.

---

## 3. Mô hình khai báo

### 3.1 `SlotId`

Định danh layer trong một animation. Một spec có thể chứa nhiều layer, mỗi layer gắn với một target GTK riêng:

```rust
SlotId::MAIN
SlotId::BACKDROP
SlotId::CARD
SlotId::CONTENT
SlotId::new("custom")
```

### 3.2 `LayerSpec` / `TrackInstruction`

Mỗi layer là danh sách lệnh trên `GpuProperty`:

```rust
spec.layer(SlotId::MAIN)
    .set(GpuProperty::Opacity, 0.0)
    .animate(GpuProperty::Opacity, 1.0, duration, Easing::EaseOutCubic)
    .animate_after(GpuProperty::TranslateY, 0.0, delay, duration, Easing::EaseOutBack)
    .spring(GpuProperty::ScaleX, 1.0, SpringConfig::BOUNCY);
```

Ba loại track:

| Track | Ý nghĩa |
|---|---|
| `Set` | đặt giá trị ngay tại `now` |
| `Tween` | nội suy tới `to` sau `delay` trong `duration` với `easing` |
| `Spring` | chạy lò xo tới `to` sau `delay` với `SpringConfig` |

### 3.3 `AnimationSpec`

Tập hợp `(SlotId, LayerSpec)`. API:

```rust
AnimationSpec::new()
AnimationSpec::single(SlotId::MAIN)
spec.layer(slot) -> &mut LayerSpec
spec.get(slot) -> Option<&LayerSpec>
spec.layers() -> impl Iterator<Item = (SlotId, &LayerSpec)>
spec.animator_at(slot, now) -> Option<GpuAnimator>
spec.duration() -> Duration
spec.is_empty() -> bool
```

Router biến mỗi layer không rỗng thành một `GpuAnimator`, đăng ký vào engine và gắn với target cùng `SlotId`.

### 3.4 `AnimationSource`

Seam cho animation có trạng thái hoặc thủ tục:

```rust
pub trait AnimationSource {
    fn frame_at(&self, now: Instant) -> GpuFrame;
    fn is_animating_at(&self, now: Instant) -> bool;
}
```

- `GpuAnimator` implement sẵn.
- `Box<dyn AnimationSource>` cũng implement (nhờ đó facade nhận source boxed).
- Các motion stateful implement trait này: `DockMotion`, `PanelMotion`, `SwitcherMotion`, `SearchMotion`, `WindowMotion`, `LayerLockMotion`, `AudioVisualizer`.
- `LockScreenMotion` là ngoại lệ: nó trả `LockPose` (không phải `GpuFrame`) nên chỉ dùng để sample pose; playback đi qua `lock_enter_spec` / `lock_exit_spec`.

---

## 4. Router & vòng đời

### 4.1 API router

Port nằm trong `application/ports/` theo role: `render.rs` (`RenderEngine`, `RenderEngineMut`, `RenderId`, `RenderTick`), `target.rs` (`AnimationTarget`, `TargetBinding`, `SourceBinding`), `play.rs` (`PlayOptions`, `AnimationHandle`, `PendingCallback`); `application/mod.rs` chỉ re-export.

```rust
let mut router = AnimationRouter::new(GpuRenderEngine::new());

let handle = router.play(spec, vec![TargetBinding::new(SlotId::MAIN, target)], options);
let handle = router.play_at(now, spec, bindings, options);   // base Instant cố định (deterministic)
let handle = router.play_source(Box::new(source), TargetBinding::new(SlotId::MAIN, target), options);
let handle = router.play_sources(vec![SourceBinding::from_boxed(slot, source, target)], options);

router.advance(now);              // trả về còn animation chạy hay không
router.cancel(handle);
router.is_running(handle);
router.sample(handle, slot, now); // lấy frame hiện tại của một slot
router.is_animating_at(now);
router.take_pending();            // Vec<PendingCallback> = Vec<Box<dyn FnOnce()>>
```

- `play_source` nhận `Box<dyn AnimationSource>` (không nhận `impl AnimationSource`): blanket impl `AnimationSource for Box<T>` khiến param generic sẽ phải box thêm một lần nữa.
- `SourceBinding::from_boxed(slot, source, target)` nhận source đã box, không re-box; `SourceBinding::new` box đúng một lần cho source + target.
- `RenderEngine` chỉ còn đúng 5 method mà router gọi; `get_mut` tách sang `RenderEngineMut: RenderEngine` (ISP).

### 4.2 `PlayOptions`

```rust
PlayOptions::new()
    .on_complete(move || { /* animation kết thúc bình thường */ })
    .on_cancel(move || { /* bị cancel hoặc target mất */ })
    .cancel(guard) // impl Cancel, ví dụ GenerationGuard
```

- `on_complete` chạy khi mọi layer settle.
- `on_cancel` chạy khi `Cancel::is_cancelled()` trả `true` hoặc target không còn sống.
- Mỗi callback chỉ chạy tối đa một lần.
- `cancel` cũng có blanket impl cho closure `Fn() -> bool`.

### 4.3 Các bước router chạy một animation

1. `play*` tạo `AnimationHandle`, dựng `LayerRun` cho từng layer/source.
2. Nếu không có layer nào → xếp `on_complete` vào pending.
3. Nếu cancel/target chết ngay → xếp `on_cancel`, không đăng ký engine.
4. `advance(now)`:
   - đánh dấu cancelled nếu guard kích hoạt hoặc target mất;
   - gọi `engine.advance(now)` và present frame cho target theo `RenderId`;
   - sample + present source custom (chỉ present khi frame đổi);
   - animation cancelled hoặc đã settle → remove khỏi danh sách, unregister engine, xếp callback tương ứng;
   - trả `true` nếu còn animation.
5. Adapter gọi `take_pending()` và thực thi callback ngoài borrow router.

### 4.4 `GpuRenderEngine`

- Cấp `RenderId` tăng dần, lưu `GpuAnimator` trong `Vec`.
- `advance(now)` chỉ trả frame khi:
  - revision của animator đổi, hoặc
  - animator đang chạy, hoặc
  - entry vừa ở trạng thái `Active` (cần frame cuối).
- `PresentationState { Pending, Active, Settled }` chống present lặp vô ích.
- `get_mut` chuyển sang trait `RenderEngineMut: RenderEngine` (ISP) — router chỉ dùng 5 method của `RenderEngine`; `get_mut` chỉ dùng trong test. `GpuRenderEngine` vẫn giữ method inherent `get_mut`.

---

## 5. Presets

### 5.1 Preset khai báo (trả `AnimationSpec`)

| Preset | Chữ ký / vai trò |
|---|---|
| `fade` | `fade(from, to, duration, easing)` — fade `MAIN` |
| `fade_after` | thêm `delay` trước khi chạy |
| `fade_layer` | ghi fade vào `spec` tại `slot` bất kỳ |
| `pop` | `pop(duration)` — opacity + scale + translateY overshoot |
| `pop_after` | pop có delay (dùng cho stagger icon) |
| `slide_in` | `slide_in(direction, distance, duration)` |
| `slide_out` | `slide_out(direction, distance, from_opacity, duration)` |
| `resize_width` | scale X theo tỉ lệ width, không đổi opacity |
| `resize_width_fade` | resize width + fade theo width = 0 |
| `resize_width_pop` | resize width + pop khi bắt đầu từ 0 |
| `resize_size` | resize cả width/height |
| `shake` | rung ngang khi input sai |

### 5.2 Preset stateful (`AnimationSource`)

| Type | Vai trò |
|---|---|
| `PanelMotion` | panel trượt + opacity; giữ bản mutated để `close_to_at` replay đúng trạng thái |
| `DockMotion` | selection position + highlight + presence của dock |
| `SwitcherMotion` | scroll/highlight/stage/presence của app switcher |
| `SearchMotion` | reveal/dismiss theo hàng; `frame_at` lấy frame phần tử đầu, `row_frame(i)` cho từng hàng |
| `WindowMotion` + `WindowFrame` | opening/closing/minimizing/restoring/transition; frame = scale, alpha, progress |
| `LayerLockMotion` + `LayerLockFrame` | lock layer: alpha + scale enter/exit |
| `LockScreenMotion` + `LockPose` | sample pose backdrop + card; playback dùng `lock_enter_spec` / `lock_exit_spec` |
| `AudioVisualizer` | cột sóng âm thanh, điều phối bởi `run_audio_visualizer` |

### 5.3 Spec tiện dụng cho lock screen

```rust
lock_enter_spec() -> AnimationSpec       // BACKDROP + CARD
lock_exit_spec(pose) -> AnimationSpec    // bắt đầu từ LockPose đã sample
layer_lock_enter_spec() -> AnimationSpec // layer surface enter
layer_lock_exit_spec(alpha, scale) -> AnimationSpec
```

---

## 6. GTK facade (feature `gtk`)

Thread-local router dùng `GpuRenderEngine`, chạy trên frame clock của widget đầu tiên:

```rust
use animation::gtk::{play, play_all, play_source, play_sources, sample, cancel, PlayOptions};
use animation::SlotId;

play(&widget, spec, PlayOptions::new());

play_all(
    spec,
    [
        (SlotId::BACKDROP, backdrop_widget),
        (SlotId::CARD, card_widget),
    ],
    PlayOptions::new().on_complete(|| { /* ... */ }),
);

play_source(&widget, motion, PlayOptions::new());

play_sources(
    vec![(SlotId::MAIN, Box::new(motion) as Box<dyn AnimationSource>, widget)],
    PlayOptions::new(),
);

let frame = sample(handle, SlotId::MAIN);
cancel(handle);
```

- `play` = `play_all` với đúng một target `SlotId::MAIN`.
- Widget đầu tiên trong danh sách target cung cấp frame clock. Nếu không có clock, animation bị cancel.
- Target được kiểm tra `root().is_some()` mỗi lần advance; widget bị gỡ → `on_cancel`.
- `GtkGpuTarget` tự thêm CSS class riêng, ghi opacity/transform, và dọn provider khi drop.
- `AnimationGeneration` / `GenerationGuard` là cơ chế cancel quen thuộc: animation mới `begin()` sẽ vô hiệu animation cũ.

**Tick driver** (chống advance trùng mỗi frame):

- Mỗi `play*` đăng ký một tick callback riêng trên frame clock; callback nào cũng gọi `advance_frame(frame_time())`, nhưng `should_advance(frame_key, last_seen)` chỉ cho **callback đầu tiên của mỗi frame** thực thi `router.advance()` + `take_pending()` một lần → 2 animation chạy đồng thời vẫn chỉ `present` mỗi target đúng 1 lần mỗi frame.
- Con dấu `LAST_ADVANCED_FRAME` reset về `None` khi router hết animation (`advance` trả `false`), nên `play*` kế tiếp tự gắn lại; không có cờ active nào có thể "kẹt" khi clock widget bị destroy → cấu trúc bất biến stall.
- Callback tick tự `Break` khi handle của nó không còn `is_running`; `cancel()` luôn `flush_pending()` ngay.

---

## 7. Animation Profile ở từng app

Mỗi app có file `domain/motion.rs` thuần (0 GTK), nơi khai báo preset mặc định cho UI. Call site không biết property/easing.

| File | Nội dung |
|---|---|
| `crates/BabyDraDE/src/domain/motion.rs` | `popover_enter/exit`, `island_expand/collapse/resize`, `tray_width_expand/collapse`, `skeleton_pop/icon_pop`, `wallpaper_fade`, `lock_enter/exit/shake` |
| `crates/BabyDraWM/src/domain/motion.rs` | `settings_panel`, `screenshot_toolbar_enter/exit` |

Ví dụ call site hiện tại:

```rust
play(
    &widget,
    crate::domain::motion::popover_enter(duration),
    PlayOptions::new()
        .on_complete(move || { /* ... */ })
        .on_cancel(move || { /* ... */ })
        .cancel(guard),
);
```

Với animation nhiều target:

```rust
play_all(
    crate::domain::motion::lock_enter(),
    [
        (SlotId::BACKDROP, backdrop.upcast()),
        (SlotId::CARD, card.upcast()),
    ],
    PlayOptions::new().cancel(guard),
);
```

Với motion sống lâu (dock, switcher, search, window, layer lock): app giữ motion và tự sample `frame_at(now)`, không đi qua router.

---

## 8. Luồng dữ liệu một khung hình

```text
call site (app)
   │  chọn preset từ profile, ví dụ domain::motion::lock_enter()
   ▼
AnimationSpec ──► AnimationRouter::play_all
   │                  │
   │                  ├─ mỗi layer → GpuAnimator → GpuRenderEngine
   │                  └─ TargetBinding(slot, GtkGpuTarget)
   ▼
GpuRenderEngine::advance(now)
   │  chỉ trả frame khi revision đổi / đang chạy / cần frame cuối
   ▼
RenderTick.frames: Vec<(RenderId, GpuFrame)>
   │
   ▼
AnimationTarget::present(frame)  ──► GtkGpuTarget
   │                                   │
   ▼                                   ▼
callback pending                 widget GTK (opacity / transform / css)
```

Với `AnimationSource` custom, router gọi trực tiếp `source.frame_at(now)` mỗi lần advance và chỉ present khi frame thay đổi.

---

## 9. Quy ước khi mở rộng

- **Thêm preset khai báo** → hàm trả `AnimationSpec` trong `domain/presets/<nhóm>/`, export ở `domain/presets/<nhóm>/mod.rs` rồi `domain/presets/mod.rs`.
- **Thêm preset stateful** → struct giữ `GpuAnimator`/`Tween`, implement `AnimationSource`, thêm constructor `*_at(now)` để test deterministic.
- **Thêm property** → thêm variant vào `common::GpuProperty` và xử lý trong `GpuAnimator` + `GtkGpuTarget` nếu cần.
- **Thêm curve** → hàm trong `domain/easing/{standard,overshoot}.rs` + variant `common::Easing` + nhánh trong `easing/ext.rs` (test tự phủ qua `ALL_CURVES`).
- **Thêm duration/easing dùng chung** → `libs/common/src/constants/visual/animation/`; không hardcode số lẻ.
- **Preset app** → chỉ thêm hàm trong `crates/<app>/src/domain/motion.rs`; không thêm wrapper vào crate animation.
- **Không đưa `gtk4`/`glib`** vào `domain/` (gồm cả `domain/presets/`) và `application/`.
- **Không thêm API cũ** kiểu `Effect`/`GpuEffect`; mọi animation mới đi qua `AnimationSpec` hoặc `AnimationSource`.

## 10. Kiểm thử

```bash
cargo fmt --all -- --check                                      # 0 diff
cargo clippy -p animation --all-targets --all-features -- -D warnings
cargo check -p animation                       # không cần GTK
cargo check -p animation --all-features        # có GTK
cargo test  -p animation                       # 58 passed (55 lib + 3 integration)
cargo test  -p animation --all-features        # 65 passed (62 lib + 3 integration)
cargo test  --workspace --all-features         # 485 passed (toàn bộ workspace)
```

65 test phân bố (số trong ngoặc = số test khi **không** bật feature `gtk`):

| File | Số test |
|---|---|
| `domain/property.rs` (gồm 2 test của `GpuProperty`) | 9 |
| `domain/motion/tween/render.rs` | 8 |
| `application/router.rs` (1 test cần `gtk`) | 9 (8) |
| `domain/easing/tests.rs` (31 curve) | 7 |
| `adapters/gpu.rs` | 4 |
| `domain/time.rs` | 4 |
| `domain/motion/spring/render.rs` | 4 |
| `adapters/gtk/runner.rs` (tick driver, chỉ `gtk`) | 6 (0) |
| `domain/motion/stagger/render.rs` | 3 |
| `domain/presets/window.rs` | 3 |
| `tests/router_flow.rs` (integration, qua public API, 0 GTK) | 3 |
| `domain/presets/lock_screen/screen.rs` | 2 |
| `domain/frame.rs`, `domain/presets/presence/{fade,panel}.rs` | 1 + 1 + 1 |
| **Tổng** | **65** (58 không `gtk`) |

Test contract cho `GtkGpuTarget::is_alive` / dọn CSS **optional, chưa viết**: cần display GTK thật (không có môi trường headless) — không block.

Ngoài crate (đều chạy lại với `--all-features`):

| Crate | Test |
|---|---|
| `BabyDraDE` | 69 passed |
| `BabyDraWM` | 133 passed |
| `babydra-greeter` (BabyDraLogin) | 11 passed |
| `common` | 34 passed |
| `ime` | 18 passed |
| `services` | 122 passed |
| `ui-kit` | 33 passed |

## 11. Trạng thái refactor

Đã hoàn thành:

1. **Tách layer Clean/Hexagonal** — `domain/`, `application/`, `adapters/`, `presets/`; xoá `core/`, `gtk/`, `effects/` cũ.
2. **Mô hình khai báo** — `AnimationSpec` + `LayerSpec` + `TrackInstruction`; preset registry; `AnimationSource` cho animation thủ tục/stateful.
3. **Router** — `AnimationRouter` nhận `AnimationSpec`/`AnimationSource`, quản lý nhiều target theo `SlotId`, lifecycle callback, cancel, sample frame.
4. **Port rõ ràng** — `RenderEngine`, `RenderId`, `RenderTick`, `AnimationTarget`, `TargetBinding`, `SourceBinding`, `PlayOptions`, `AnimationHandle`.
5. **GPU engine** — `GpuRenderEngine` giữ nguyên revision/presentation dedup; `get_mut` phục vụ test/chỉnh sửa.
6. **GTK facade** — `play`, `play_all`, `play_source`, `play_sources`, `sample`, `cancel`; `AnimationGeneration` vẫn là cơ chế cancel one-shot.
7. **Preset mới** — khai báo: `fade*`, `pop*`, `slide_*`, `resize_*`, `shake`, `lock_enter_spec`, `lock_exit_spec`; stateful: `PanelMotion`, `DockMotion`, `SwitcherMotion`, `SearchMotion`, `WindowMotion`, `LayerLockMotion`, `LockScreenMotion`, `AudioVisualizer`.
8. **Migrate toàn bộ call site** — BabyDraDE, BabyDraWM, ui-kit; không còn `GpuEffect`/`Effect`/`run`/`Run`/`run_all` ở call site.
9. **Kiểm tra** — `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings`, test 4 crate đều xanh.

Vòng này (checklist §1–§6):

10. **Tách port theo role + ISP** — `application/ports/{render,target,play}.rs`; `RenderEngine` đúng 5 method router gọi, `get_mut` chuyển sang `RenderEngineMut`; `PendingCallback = Box<dyn FnOnce()>` public (`take_pending() -> Vec<PendingCallback>`).
11. **Bộ test router** — 0 → 9 test ở `application/router.rs`, fake in-memory `FakeRenderEngine`/`FakeTarget` trong `application/testing.rs` (`cfg(test)`, không mock framework).
12. **Integration test** — `tests/router_flow.rs` (3 test) đi đường `AnimationSpec → AnimationRouter → Frame` qua public API, chạy được cả khi không bật feature `gtk`.
13. **Presets vào domain** — `presets/` → `domain/presets/` (`presets/window/motion.rs` → `domain/presets/window.rs`); adapter chỉ còn `use crate::domain::…`.
14. **Gỡ glob re-export** — `pub use presets::*;` đổi sang danh sách đích danh ở `lib.rs`.
15. **`#[non_exhaustive]` cho `TrackInstruction`** — thêm variant không còn là breaking change.
16. **Hết panic path trong production** — gom `spec.animator_for(slot, now)` fallback `unwrap_or_else(|| GpuAnimator::new_at(now))` thay cho 7 `expect()`; `expect`/`panic!` giờ chỉ còn trong test.
17. **GTK tick-driver dedup** — `advance_frame` + `should_advance(frame_key, last_seen)`: mỗi frame chỉ `advance()` một lần dù N callback; con dấu tự reset khi router hết animation; 6 test ở `adapters/gtk/runner.rs`.
18. **Gỡ double boxing** — `play_source` nhận `Box<dyn AnimationSource>`, `SourceBinding::from_boxed` nhận source đã box (không box lại).
19. **Flatten layout** — `domain/property.rs`, `domain/time.rs`, `adapters/gpu.rs`, `domain/presets/window.rs`; mọi thư mục ≤ 6 file `.rs`.
20. **Integration + DoD** — 65 test `--all-features` / 58 test không `gtk`, workspace 485 test xanh; `fmt` + `clippy -D warnings` + 6 cửa `rg` (0 comment, 0 glob re-export, 0 `Box<Box<`, 0 `gtk4`/`glib` trong domain/application, 0 `use crate::presets`) đều sạch.
