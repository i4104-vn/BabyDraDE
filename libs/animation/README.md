# `libs/animation` — Kiến trúc & tài liệu module

Crate `animation`: **nguyên tố animation độc lập với frame-rate**, dùng chung cho UI (BabyDraDE, ui-kit) và compositor (BabyDraWM).

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `libs/animation/` |
| Số file `.rs` | **55** |
| Tổng dòng | **4786** |
| Dependency | `common` (bắt buộc), `gtk4` + `glib` (tuỳ chọn, feature `gtk`) |
| Test | **47 passed** (`cargo test -p animation --all-features`) |
| Comment trong code | **0** |
| Re-export từ `common` | **0** — người dùng tự `use common::…` |

---

## 1. Cây thư mục

Chữ số trong ngoặc = số dòng. Số sau tên thư mục = `file .rs / subdir`.

```text
libs/animation/
├── Cargo.toml                        # dep: common; optional: gtk4, glib; feature gtk
└── src/                              (1 file / 4 subdir)
    ├── lib.rs                        (19)   facade: 4 mod pub + re-export API
    │
    ├── domain/                       (5 file / 4 subdir)   ← lõi thuần, 0 GTK
    │   ├── mod.rs                    (14)   index
    │   ├── animation.rs              (254)  SlotId, TrackInstruction, LayerSpec,
    │   │                                    AnimationSpec, AnimationSource
    │   ├── cancel.rs                 (10)   trait Cancel (+ blanket impl cho closure)
    │   ├── frame.rs                  (87)   GpuTransform + GpuFrame
    │   ├── property/                 (2 file)
    │   │   ├── mod.rs                (3)
    │   │   └── animator.rs           (511)  GpuAnimator — state machine per-property
    │   ├── time/                     (2 file)
    │   │   ├── mod.rs                (3)
    │   │   └── clock.rs              (60)   tick_between (pub(crate)), Tween::cache_tick
    │   ├── easing/                   (5 file)              ← đường cong, 0 I/O
    │   │   ├── mod.rs                (8)
    │   │   ├── ext.rs                (54)   EasingExt::apply cho common::enums::Easing
    │   │   ├── standard.rs           (172)  24 hàm: quad/cubic/sine/quart/quint/expo/circ
    │   │   ├── overshoot.rs          (105)  10 hàm: back / elastic / bounce
    │   │   └── tests.rs              (115)  31 curve + 7 test
    │   └── motion/                   (1 file / 3 subdir)   ← bộ dao động thời gian
    │       ├── mod.rs                (7)
    │       ├── tween/                (mod 3, handler 157, render 158)
    │       ├── spring/               (mod 4, handler 136, render 118, solver 53)
    │       └── stagger/              (mod 3, handler 59, render 69)
    │
    ├── application/                  (3 file)              ← orchestration, 0 GTK
    │   ├── mod.rs                    (7)    index
    │   ├── render.rs                 (39)   RenderId, RenderTick, trait RenderEngine
    │   └── router.rs                 (454)  AnimationRouter, AnimationTarget, bindings,
    │                                        PlayOptions, AnimationHandle
    │
    ├── adapters/                     (1 file / 2 subdir)   ← implement port
    │   ├── mod.rs                    (4)
    │   ├── gpu/                      (2 file)
    │   │   ├── mod.rs                (3)
    │   │   └── engine.rs             (246)  GpuRenderEngine + revision/presentation dedup
    │   └── gtk/                      (1 file / 1 subdir, feature `gtk`)
    │       ├── mod.rs                (11)   facade re-export
    │       ├── runner.rs             (121)  play/play_all/play_source/play_sources/sample/cancel
    │       ├── target.rs             (119)  GtkGpuTarget — apply GpuFrame lên widget
    │       ├── generation.rs         (50)   AnimationGeneration + GenerationGuard
    │       └── visualizer.rs         (48)   run_audio_visualizer()
    │
    └── presets/                      (1 file / 5 subdir)   ← preset theo domain
        ├── mod.rs                    (19)   index export thống nhất
        ├── lock_screen/              (mod 9, layer 129, screen 224)
        ├── overlays/                 (mod 7, search 100, shake 17, switcher 150)
        ├── presence/                 (mod 11, dock 116, fade 51, panel 104,
        │                              pop 47, visualizer 47)
        ├── slide/                    (mod 5, motion 44, resize 139)
        └── window/                   (mod 3, motion 280)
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
                        (spec, source, animator, motion, easing)
                                   │
                                   ▼
                                 common
```

1. **`domain/`** — thuần dữ liệu và toán animation: `AnimationSpec`, `AnimationSource`, `GpuAnimator`, `Tween`/`Spring`/`Stagger`, easing. Không biết GTK, không biết app.
2. **`application/`** — `AnimationRouter` điều phối vòng đời animation. Định nghĩa các port:
   - `RenderEngine`: insert/remove/get/advance animator theo `RenderId`, trả `RenderTick`.
   - `AnimationTarget`: nhận `GpuFrame`, tự báo còn sống hay không.
   - `TargetBinding` / `SourceBinding`: ghép `SlotId` với target và source.
   - `PlayOptions`: `on_complete`, `on_cancel`, `cancel`.
3. **`adapters/`** — cài đặt port:
   - `gpu::GpuRenderEngine`: quản lý animator, dedup presentation theo revision, giữ nguyên hành vi scheduler cũ.
   - `gtk`: chuyển frame thành opacity/transform CSS, facade thread-local chạy trên GTK frame clock.
4. **`presets/`** — ghép property + duration/easing thành hiệu ứng có nghĩa. Preset khai báo trả `AnimationSpec`; preset có trạng thái implement `AnimationSource`. Không import GTK.
5. **Visibility**: module con private, `pub use` ở biên. Hằng số/enum dùng chung sống ở `libs/common`.
6. **Không comment trong code** — ý định biểu diễn bằng tên type/fn/field.
7. **Không wrapper pass-through** — call site gọi thẳng preset + facade.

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

```rust
let mut router = AnimationRouter::new(GpuRenderEngine::new());

let handle = router.play(spec, vec![TargetBinding::new(SlotId::MAIN, target)], options);
let handle = router.play_source(source, TargetBinding::new(SlotId::MAIN, target), options);
let handle = router.play_sources(vec![SourceBinding::new(slot, source, target)], options);

router.advance(now);              // trả về còn animation chạy hay không
router.cancel(handle);
router.is_running(handle);
router.sample(handle, slot, now); // lấy frame hiện tại của một slot
router.is_animating_at(now);
router.take_pending();            // lấy callback đã sẵn sàng để chạy
```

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
- `get_mut` cho phép chỉnh animator đang đăng ký (dùng trong test và cho phép mở rộng).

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

- **Thêm preset khai báo** → hàm trả `AnimationSpec` trong `presets/<nhóm>/`, export ở `presets/<nhóm>/mod.rs` rồi `presets/mod.rs`.
- **Thêm preset stateful** → struct giữ `GpuAnimator`/`Tween`, implement `AnimationSource`, thêm constructor `*_at(now)` để test deterministic.
- **Thêm property** → thêm variant vào `common::GpuProperty` và xử lý trong `GpuAnimator` + `GtkGpuTarget` nếu cần.
- **Thêm curve** → hàm trong `domain/easing/{standard,overshoot}.rs` + variant `common::Easing` + nhánh trong `easing/ext.rs` (test tự phủ qua `ALL_CURVES`).
- **Thêm duration/easing dùng chung** → `libs/common/src/constants/visual/animation/`; không hardcode số lẻ.
- **Preset app** → chỉ thêm hàm trong `crates/<app>/src/domain/motion.rs`; không thêm wrapper vào crate animation.
- **Không đưa `gtk4`/`glib`** vào `domain/`, `application/`, `presets/`.
- **Không thêm API cũ** kiểu `Effect`/`GpuEffect`; mọi animation mới đi qua `AnimationSpec` hoặc `AnimationSource`.

## 10. Kiểm thử

```bash
cargo check -p animation                       # không cần GTK
cargo check -p animation --all-features        # có GTK
cargo clippy -p animation --all-targets --all-features -- -D warnings
cargo test  -p animation --all-features        # 47 passed
cargo test  --workspace --all-features         # toàn bộ workspace
```

47 test phân bố:

| File | Số test |
|---|---|
| `domain/property/animator.rs` (gồm 2 test của `GpuProperty`) | 9 |
| `domain/motion/tween/render.rs` | 8 |
| `domain/easing/tests.rs` (31 curve) | 7 |
| `adapters/gpu/engine.rs` | 4 |
| `domain/time/clock.rs` | 4 |
| `domain/motion/spring/render.rs` | 4 |
| `domain/motion/stagger/render.rs` | 3 |
| `presets/window/motion.rs` | 3 |
| `presets/lock_screen/screen.rs` | 2 |
| `domain/frame.rs`, `presets/presence/{fade,panel}.rs` | 1 + 1 + 1 |
| **Tổng** | **47** |

Ngoài crate:

| Crate | Test |
|---|---|
| `BabyDraDE` | 69 passed |
| `BabyDraWM` | 133 passed |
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
