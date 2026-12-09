# `libs/animation` — Planning refactor cấu trúc & Clean Code

> Tài liệu này là **kết quả rà soát hiện trạng** (đọc toàn bộ 55 file `.rs` trong `src/` + integration test), đối chiếu với hai rule set: `rust-hexagonal` (Ports & Adapters / DDD) và `rust-best-practices`. Mọi điểm nêu đều có bằng chứng `file:line`. Mục tiêu không phải viết lại crate, mà là **chỉ ra phần nào thực sự chưa đúng, phần nào cần sửa, phần nào chỉ là tối ưu**, và đóng khung lại các quyết định thiết kế đang bị "ngầm định".

---

## 0. Kết luận ngắn gọn

Cảm nhận "chia cấu trúc chưa đúng" là **có cơ sở một phần**: khung 3 layer (`domain` → `application` → `adapters`) đã đúng hướng và phần lớn đã sạch (README §11 liệt kê 20 hạng mục đã làm). Tuy nhiên vẫn còn **6 nhóm điểm chưa đạt / vi phạm** (§2), **8 điểm cần cải thiện** (§3) và **6 điểm chỉ nên tối ưu khi có đo lường** (§4). Đặc biệt có 3 điểm gây "lệch cảm nhận" về kiến trúc:

1. `application` vẫn `use crate::adapters::gtk` trong test (`application/router.rs:505`) → mũi tên dependency đi **ngược vào trong** dù chỉ là `#[cfg(test)]`.
2. **Composition root thực sự nằm trong adapter** dưới dạng `thread_local!` toàn cục (`adapters/gtk/runner.rs:12-16`), không phải module `bootstrap`/`runtime` riêng → dễ hiểu nhầm là "adapter ôm application".
3. `domain/motion/*/handler.rs` lại chứa **state machine của domain**, còn `render.rs` chứa các `impl` sampling của chính type đó → đặt tên theo kiểu application (`handler`) trong domain, và tách một type thành 2 file tuỳ ý.

> **Không nên** vì thế mà đảo lớn kiến trúc. Phần `domain` thuần (0 `gtk4`/`glib`), port tách theo role, fake in-memory, 0 panic production, ≤6 file/thư mục… đều đã đúng và cần **giữ nguyên** (xem §5).

---

## 1. Bảng audit theo rule

| Rule | Trạng thái | Bằng chứng / ghi chú |
|---|---|---|
| `domain` không import `gtk4`/`glib`/I/O | ✅ Đạt | `rg` trong `src/domain` trả 0 kết quả |
| `application` không import adapter | ❌ **Vi phạm** | `application/router.rs:505` (test `cfg(feature="gtk")`) |
| Port tách theo role, ISP | ✅ Đạt (có dư) | `application/ports/{render,target,play}.rs`; nhưng `RenderEngineMut` là trait **chết** (§2.4) |
| Adapter implement port, ACL ở adapter | ✅ Đạt | `adapters/gpu.rs:100-150`, `adapters/gtk/target.rs:72-89` |
| Value object validated, field private | ⚠️ Chưa đạt | `GpuFrame`/`GpuTransform` field `pub`, bị mutate sau construct (§3.1) |
| Enum/const tập trung ở `libs/common` | ⚠️ Chưa đạt một phần | 6 enum + 3 cụm magic number còn nằm trong feature crate (§2.2, §2.3) |
| Không comment inline `//`, `/* */` | ✅ Đạt | 0 kết quả `rg` |
| Rustdoc `///` trên public item | ❌ **Vi phạm** | 0 rustdoc trong toàn crate → `cargo doc` gần như trống (§2.5) |
| Import ở đầu file | ✅ Đạt | `router.rs:505` nằm trong `#[cfg(test)] mod tests` → đúng rule import, **sai rule layer** |
| Không wrapper pass-through | ❌ **Vi phạm** | `RenderEngineMut::get_mut` forwarding; hàng loạt `fn x()` → `x_at(Instant::now())` (§2.4, §4.1) |
| Không `enum`/`const` magic inline | ❌ **Vi phạm** | spring thresholds, damping band (§2.3) |
| Không thread `spawn` raw trong feature | ✅ Đạt | 0 kết quả; GTK tick callback dùng frame clock |
| ≤6 file `.rs`/thư mục, không folder 1 file | ✅ Đạt | Kiểm tra thực tế: max = 6 (`domain`, `presence`) |
| `mod.rs` là index thuần | ✅ Đạt | Mọi `mod.rs` chỉ `mod` + `pub use` |
| Test domain 0 I/O, deterministic | ❌ **Vi phạm** | `domain/motion/stagger/render.rs:39-51` dùng `sleep` + `Instant::now()` (§2.6) |
| Test application dùng fake in-memory | ✅ Đạt | `application/testing.rs`; nhưng bị nhân bản ở integration test (§3.5) |
| `Rc/Arc/Box` không lộ ra public signature | ⚠️ Chưa đạt | `run_audio_visualizer(..., Rc<Cell<bool>>)` và `play_sources(Vec<(…, Box<dyn …>, Widget)>)` (§3.3) |
| Không `unwrap/expect/panic` production | ✅ Đạt | 3 hit đều nằm trong `#[cfg(test)]` |
| Mỗi public item 1 path | ⚠️ Chưa đạt | `PlayOptions`, `GpuRenderEngine` đều có 2 path (§3.6) |
| Constructor không làm I/O/time | ⚠️ Chưa đạt | `Default`/`new()` gọi `Instant::now()` ở nhiều nơi (§4.1) |

---

## 2. Điểm chưa đạt (vi phạm rõ ràng — ưu tiên sửa)

### 2.1 `application` phụ thuộc `adapters` (dù chỉ trong test)

`application/router.rs:502-505`:

```rust
#[cfg(feature = "gtk")]
fn the_generation_guard_cancels_via_the_cancel_option() {
    use crate::adapters::gtk::{AnimationGeneration, GenerationGuard};
```

Dependency rule nói `adapters → application → domain`. Chiều ngược lại, dù chỉ test, làm cho `application` **không còn tự test được độc lập** và buộc bật feature `gtk` để chạy 1 test. Hệ quả thực tế: README §10 phải ghi riêng dòng "58 test khi không bật gtk".

**Cách sửa (chọn 1):**
- **Ưu tiên:** dùng fake `Cancel` ngay trong `application/testing.rs` (`struct FakeCancel(Cell<bool>)` implement `domain::Cancel`), test chạy mọi feature.
- Hoặc chuyển test này sang `adapters/gtk/generation.rs` — nơi `GenerationGuard` thuộc về — và giữ router test thuần application.

### 2.2 Enum/const chưa tập trung về `libs/common`

Rule của `rust-hexagonal` §2: *"Put every enum in `libs/common/src/enums/`, every const in `libs/common/src/constants/`"*. Thực tế:

| Item | Vị trí | Tính chất |
|---|---|---|
| `TrackInstruction` | `domain/animation.rs:32` | **public**, re-export ở `lib.rs:23` → ontology cross-crate |
| `SlotId::MAIN/BACKDROP/CARD/CONTENT` | `domain/animation.rs:12-15` | public const, README §2.15 chủ động giữ lại |
| `Track` | `domain/property.rs:11` | private, nội bộ animator |
| `RunningStatus`, `LayerSource` | `application/router.rs:9,14` | private, nội bộ router |
| `PresentationState` | `adapters/gpu.rs:8` | private, nội bộ engine |
| `AlphaMode` | `domain/presets/window.rs:12` | private, nội bộ preset |

**Đề xuất phân xử thay vì dọn máy móc:**
- Đưa **ontology dùng chung** (`TrackInstruction`, `Easing::ALL` — xem §3.7) vào `common`; giữ nguyên `SlotId::*` tại chỗ **nhưng ghi thành ngoại lệ có lý do trong file này** (đã có lý do ở README §2.15).
- Giữ 5 enum private đúng chỗ — chuyển chúng vào `common` sẽ vi phạm rule "private by default" và tạo public API rác. Đây là **xung đột giữa 2 rule**, cần chọn *private* cho item nội bộ.
- Thêm comment giải thích ngoại lệ vào `planning.md` (không vào code) để reviewer không tưởng là sót.

### 2.3 Magic number trong domain

```rust
// domain/motion/spring/handler.rs:54-55 và :72-73 (lặp 2 lần)
settle_threshold: 0.001,
settle_velocity_threshold: 0.01,

// domain/motion/spring/solver.rs:13,28
_ if zeta < 0.9999 => ...
_ if zeta <= 1.0001 => ...

// domain/motion/spring/handler.rs:83-84
position_threshold.max(1e-6)
```

Trong khi đó `domain/easing/overshoot.rs:1-4` đã làm đúng: dùng `CURVE_BACK_C1`, `CURVE_BOUNCE_D1` từ `common::constants::visual::animation`. Sự không nhất quán này dễ gây drift khi chỉnh cảm giác lò xo.

**Sửa:** thêm `SPRING_SETTLE_POSITION`, `SPRING_SETTLE_VELOCITY`, `SPRING_MIN_THRESHOLD`, `SPRING_CRITICAL_LOW/HIGH` vào `libs/common/src/constants/visual/animation/`; dùng ở cả 3 file.

### 2.4 `RenderEngineMut` là trait chết + wrapper pass-through

`RenderEngineMut` chỉ được:
- định nghĩa `application/ports/render.rs:39-41`,
- re-export qua 2 lớp (`ports/mod.rs:6`, `application/mod.rs:8`),
- implement ở `adapters/gpu.rs:146-150` bằng cách gọi lại inherent method:

```rust
impl RenderEngineMut for GpuRenderEngine {
    fn get_mut(&mut self, id: RenderId) -> Option<&mut GpuAnimator> {
        GpuRenderEngine::get_mut(self, id)
    }
}
```

**Không có call site nào dùng trait bound `RenderEngineMut`** — test gọi thẳng `GpuRenderEngine::get_mut` (`adapters/gpu.rs:228`). Đây vi phạm đồng thời: *"Define a trait only for generic programming"* và *"No pass-through wrappers"*.

**Sửa:** xoá trait `RenderEngineMut`, 2 dòng re-export và `impl`; giữ nguyên `GpuRenderEngine::get_mut` inherent (`adapters/gpu.rs:92-97`). Giảm 1 khái niệm trong API mà không mất khả năng test.

### 2.5 Public API không có rustdoc

Rule `rust-best-practices` §10 yêu cầu `///` trên mọi public item. Crate có **0 rustdoc**, README §2.14 coi đó là trade-off có chủ đích.

Cần phân biệt hai loại comment:
- `//` / `/* */` (giải thích nội bộ) → **hexagonal cấm**, và crate đang làm đúng.
- `///` (tài liệu API, `cargo doc`) → **best-practices bắt buộc**, không phải comment giải thích code.

**Đề xuất:** giữ "0 comment inline", nhưng thêm rustdoc tối thiểu (1 dòng summary + `# Panics`/`# Errors` khi có) cho các public entry point: `AnimationRouter`, `AnimationSpec`, `AnimationSource`, `PlayOptions`, `GpuFrame`, facade `gtk::{play, play_all, play_source, play_sources, sample, cancel}`, `GpuRenderEngine`. Đây là thay đổi **docs-only**, không đụng logic.

### 2.6 Test domain dùng thời gian thật

`domain/motion/stagger/render.rs:39-51`:

```rust
use std::thread::sleep;
...
sequence.reveal(Duration::from_millis(20));
sleep(Duration::from_millis(10));
let lead = sequence.progress(0);
```

Rule: *"Anything doing I/O, time, randomness must be mockable"*; test domain phải **0 I/O, deterministic**. Test này có thể flaky trên máy tải cao và làm chậm suite.

**Sửa:** dùng `progress_at(index, now)` với `Instant` cố định: `reveal_at`, `base + 10ms`, `base + 20ms` → assert `lead ≥ first ≥ second` mà không sleep. Pattern này đã có sẵn ở khắp nơi (`*_at(now)`), chỉ test này chưa theo.

---

## 3. Điểm cần cải thiện (không sai rule, nhưng tạo nợ)

### 3.1 `GpuFrame` / `GpuTransform` có field public và bị sửa sau khi tạo

`domain/frame.rs:4-10,38-44` để mọi field `pub` (chỉ có `#[non_exhaustive]` chặn khởi tạo literal từ crate ngoài). Domain tự mutate:

- `domain/presets/overlays/search.rs:84-88`: `frame.opacity = …; frame.transform.translate_y = …;`
- `domain/presets/presence/visualizer.rs:38-40`: `frame.transform.scale_y = …; frame.transform.translate_y = …;`

Rule *"make invalid states unrepresentable / private fields"* bị lặng lẽ bẻ qua: `clamp_unit`/`non_negative` ở `GpuAnimator::frame_at` (`property.rs:278-286`) bị bypass sau khi frame đã ra khỏi animator.

**Sửa (giữ hiệu năng, không clone):** chuyển field thành private + getter, thêm builder tiêu thụ giá trị:

```rust
impl GpuFrame {
    pub fn with_opacity(self, opacity: f64) -> Self { /* clamp_unit */ }
    pub fn with_transform(self, transform: GpuTransform) -> Self { /* ... */ }
}
```

`GtkGpuTarget`/app vẫn đọc qua getter; discount vẫn là `Copy` (5 `f64`/`u64`) nên không tốn heap.

### 3.2 Tên file `handler.rs` / `render.rs` trong `domain/motion` gây hiểu nhầm layer

- `domain/motion/tween/handler.rs` chứa **struct `Tween` + mọi transition** (constructor, retarget, snap) — đó là aggregate/state machine, không phải "handler".
- `domain/motion/tween/render.rs` chứa `impl Tween { fn value(), frame_tick(), … }` — tức là **cùng một type bị tách impl sang file khác** chỉ để nhóm "đọc/ghi".

Rule đặt tên: *"name a leaf module after its primary item"*; rule aggregate: `aggregate.rs`, `value_objects.rs`, `service.rs`. `handler` là từ của application layer.

**Sửa (đổi tên, không đổi logic):**

```text
domain/motion/tween/{mod.rs, state.rs, sample.rs}
domain/motion/spring/{mod.rs, state.rs, solver.rs, sample.rs}
domain/motion/stagger/{mod.rs, state.rs, sample.rs}
```

Tuỳ chọn gộp lại thành `tween.rs` / `spring.rs` / `stagger.rs` nếu muốn ít file hơn (hiện mỗi folder 3-4 file, vẫn ≤6).

### 3.3 `Rc`/`Box` lộ trong public signature của adapter

- `adapters/gtk/visualizer.rs:9-13`: `run_audio_visualizer(driver, bars, is_playing: Rc<Cell<bool>>)`.
- `adapters/gtk/runner.rs:63-66`: `play_sources(sources: Vec<(SlotId, Box<dyn AnimationSource>, gtk4::Widget)>)`.

Rule: *"Keep Rc, Arc, Box and RefCell out of public signatures"*. Với adapter thì việc lộ `gtk4::Widget` là tự nhiên (boundary), nhưng `Rc<Cell<bool>>` bắt call-site phải biết cơ chế shared-state — nên giấu đi.

**Sửa:** nhận `impl Fn() -> bool + 'static` (hoặc define `trait PlaybackState { fn is_playing(&self)->bool }`) rồi box **bên trong**; trả về handle nhỏ để caller giữ. Với `play_sources`, đã có `SourceBinding` ở application — façade nên nhận `Vec<SourceBinding>`/`impl IntoIterator<Item=SourceBinding>` thay vì tuple tự chế.

### 3.4 Composition root là biến toàn cục trong adapter

`adapters/gtk/runner.rs:12-16`:

```rust
thread_local! {
    static ROUTER: RefCell<AnimationRouter> =
        RefCell::new(AnimationRouter::new(GpuRenderEngine::new()));
    static LAST_ADVANCED_FRAME: Cell<Option<i64>> = const { Cell::new(None) };
}
```

README §2.8 biện minh đúng về mặt dependency (không đưa wiring vào `application`), nhưng **vị trí và hình thức** vẫn là nợ: mọi lời gọi façade đều đi qua 1 singleton ẩn, test phải `reset_driver()` (`runner.rs:184-189`) để dọn state giữa các case → test không chạy song song được.

**Sửa (tách file, không đổi layer):** đưa wiring vào `adapters/gtk/runtime.rs`:

```rust
pub struct AnimationRuntime {
    router: AnimationRouter,
    last_frame: Option<i64>,
}
impl AnimationRuntime {
    pub fn new() -> Self { Self { router: AnimationRouter::new(GpuRenderEngine::new()), .. } }
}
```

`runner.rs` chỉ giữ façade mỏng nhận `&AnimationRuntime`; thread-local trở thành **tiện ích** (`with_runtime(...)`) chứ không phải nơi định nghĩa logic. Khi đó test tạo runtime riêng, bỏ `reset_driver()`.

### 3.5 Fake bị nhân bản giữa unit test và integration test

`application/testing.rs` có `FakeRenderEngine`/`FakeTarget` (`cfg(test)`), còn `tests/router_flow.rs:10-41` viết lại `FakeTarget` y hệt. Rule §6 khuyến khích **dùng chung in-memory adapter**.

**Sửa:** chuyển fake sang `adapters/outbound/in_memory/{mod.rs, engine.rs, target.rs}` (hoặc giữ trong `application/testing.rs` nhưng bật qua feature `test-util`) để cả unit lẫn integration test cùng dùng một implementation.

### 3.6 Một public item có 2 path

- `PlayOptions`: `animation::PlayOptions` **và** `animation::gtk::PlayOptions` (`adapters/gtk/mod.rs:11`, README §2.12).
- `GpuRenderEngine`: `animation::GpuRenderEngine` **và** `animation::adapters::gpu::GpuRenderEngine` (`lib.rs:5`).

Rule: *"Expose each public item at exactly one path"*. Alias hiện có chủ đích (tương thích call-site), nhưng nên có lộ trình: giữ canonical `animation::PlayOptions`, đánh dấu alias `#[deprecated(note = "use animation::PlayOptions")]` ở bản kế tiếp rồi xoá ở major.

### 3.7 Test easing không phủ đầy đủ tập hợp

`domain/easing/tests.rs:11` khai báo `ALL_CURVES: [Easing; 31]`, nhưng `common::enums::animation::easing::Easing` có **34** variant; 3 variant (`EaseInOutBounce`, `Smoothstep`, `Smootherstep`) được assert tay ở dòng 51-56. Thêm easing mới trong tương lai sẽ **không tự động được test endpoint**.

**Sửa:** thêm `Easing::ALL: [Easing; N]` ngay trong `common` (ontology thuộc common), cho test iterate `Easing::ALL`; bỏ danh sách viết tay.

### 3.8 `WindowMotion::from_spec_at` — 8 tham số, có `bool`

`domain/presets/window.rs:158-167` nhận `start_opacity, start_scale, target_opacity, target_scale, progress_inverts: bool, alpha: AlphaMode, duration, now`. `bool` là private nên không vi phạm rule public signature, nhưng rule chung: *"constructor with 4+ loose arguments should group them into semantic types"*.

**Sửa:** gom thành `WindowTransition { start, target, alpha, duration }` (start/target gồm opacity+scale). `progress_inverts` biến thành enum `Progress::Direct/Inverted` thay vì bool.

---

## 4. Điểm có thể tối ưu (chỉ làm khi có đo lường / khi sửa chỗ liên quan)

### 4.1 API "ngầm định thời gian" và hàng loạt wrapper `x()` → `x_at(Instant::now())`

Ví dụ `domain/property.rs:95-227`: `new/set/animate/spring/settle/frame/cache_tick` đều gọi `Instant::now()` rồi forward sang bản `*_at`. `Tween`, `Spring`, `Stagger`, `DockMotion`, `WindowMotion`, `SearchMotion` đều lặp pattern này. Đây là nguồn gốc của cả test dùng `sleep` (§2.6) và của việc `Default` gọi I/O/time (`property.rs:88-99`, `tween/handler.rs:16-21`).

**Đề xuất dài hạn:** thêm `Clock` port trong `application/ports/clock.rs` (`fn now() -> Instant`), `SystemClock` ở `adapters`, `FixedClock` ở in-memory. Domain/application **chỉ nhận `Instant` truyền vào**; `Instant::now()` chỉ xuất hiện ở façade GTK/inbound. Giảm ~50% bề mặt API và làm test deterministic tuyệt đối. Đây là thay đổi lớn — nên làm **sau** các fix P0/P1, đứng riêng 1 commit.

### 4.2 Dynamic dispatch `Box<dyn RenderEngine>` / `Box<dyn AnimationTarget>`

README §2.9 đã biện minh đúng (router `!Send`, thread-local, vtable rẻ so với ghi CSS). Giữ nguyên. Chỉ cân nhắc thêm một biến thể static `AnimationRuntime<R: RenderEngine>` cho consumer không-GTK nếu profile cho thấy vtable/nhấp là nút thắt — **hiện tại không có bằng chứng**, nên không đổi.

### 4.3 `Vec` + linear scan trong router/engine

`AnimationRouter::advance` (`router.rs:236-292`) có các vòng lặp `for frame { for animation { for layer { find(...) } } }`, và `GpuRenderEngine` dùng `Vec<(id, animator)>` + `.position(...)`. Với số animation/property hiện tại (~10 layer × 7 track) là O(n²) không đáng kể. Chỉ đổi sang `HashMap<RenderId, usize>`/`Arena` khi profile chỉ ra; đồng ý giữ cấu trúc đơn giản.

### 4.4 `#[inline]` rải rác

Nhiều fn nhỏ có `#[inline]` (ví dụ `tween/handler.rs` gần như mọi method). Rust đã inline tự động ở mức này; `#[inline]` chỉ cần thiết khi cross-crate generic. Không cần gỡ, nhưng **không thêm mới** khi mở rộng.

### 4.5 `AnimationHandle`/`RenderId::get`

Bare `get` được rule cho phép ("one obvious thing to get"). Giữ nguyên; không đổi thành `get_*`.

### 4.6 `next_id.wrapping_add(1).max(1)`

Có ở `router.rs:348` và `gpu.rs:103` — sau `u64::MAX` sẽ quay về 1 và có thể trùng ID còn sống. Xác suất thực tế ~0, nhưng nếu đã đụng code đó, đổi sang `checked_add(...).unwrap_or(1)` + assert debug là hợp lý. Không block.

---

## 5. Điểm đã đúng — giữ nguyên, không refactor lại

| Hạng mục | Bằng chứng |
|---|---|
| `domain`/`application` sạch `gtk4`, `glib` | 0 match `rg` |
| Port tách theo role (`render`/`target`/`play`) | `application/ports/` |
| `#[non_exhaustive]` trên `TrackInstruction`, `GpuFrame`, `GpuTransform` | `animation.rs:31`, `frame.rs:2,36` |
| `#[must_use]` trên frame/animator/engine | `frame.rs:3,37`, `property.rs:81`, `gpu.rs:47` |
| 0 panic/unwrap production; 0 comment inline; 0 glob re-export | `rg` sạch |
| Folder cap ≤6 file, `mod.rs` index thuần | kiểm tra thực tế 15 thư mục |
| Fake in-memory không dùng mock framework | `application/testing.rs` |
| Tick-driver dedup theo frame key, tự reset | `adapters/gtk/runner.rs:120-137` + 6 test |
| Hằng số visual/animation đã nằm ở `common` | `common/src/constants/visual/animation/` |
| Quyết định "presets nằm trong domain" | đúng: compiler chặn adapter import sai hướng |

---

## 6. Cấu trúc mục tiêu đề xuất

```text
libs/animation/src/
├── lib.rs                      # facade: re-export theo 1 path/item (xem §3.6)
├── domain/
│   ├── mod.rs                  # index
│   ├── animation.rs            # SlotId, TrackInstruction, AnimationSpec, LayerSpec
│   ├── animator.rs             # ← đổi từ property.rs (GpuAnimator)
│   ├── cancel.rs
│   ├── frame.rs                # field private + with_* builder (§3.1)
│   ├── time.rs
│   ├── easing/                 # mod, ext, standard, overshoot, tests
│   ├── motion/
│   │   ├── mod.rs
│   │   ├── tween/    {mod.rs, state.rs, sample.rs}      # ← handler/render đổi tên
│   │   ├── spring/   {mod.rs, state.rs, solver.rs, sample.rs}
│   │   └── stagger/  {mod.rs, state.rs, sample.rs}
│   └── presets/                # giữ nguyên cây, đã ≥2 subdir & ≤6 file
├── application/
│   ├── mod.rs
│   ├── router.rs               # bỏ use adapters (§2.1)
│   ├── ports/{mod.rs, render.rs, target.rs, play.rs, clock.rs?}  # clock chỉ khi làm §4.1
│   └── testing.rs              # hoặc dời ra in_memory (§3.5)
└── adapters/
    ├── mod.rs
    ├── gpu.rs                  # bỏ RenderEngineMut (§2.4)
    ├── in_memory/{mod.rs, engine.rs, target.rs}   # fake dùng chung (§3.5)
    └── gtk/
        ├── mod.rs              # façade, bỏ alias PlayOptions sau deprecation
        ├── runtime.rs          # ← composition root có tên riêng (§3.4)
        ├── runner.rs           # façade mỏng, không thread_local logic
        ├── target.rs
        ├── generation.rs
        └── visualizer.rs
```

Không tạo folder `bootstrap/` riêng cho crate library này: `adapters/gtk/runtime.rs` đã đóng vai trò composition root mà không vi phạm rule "no single-file folders".

---

## 7. Lộ trình & commit đề xuất

Thứ tự để **mỗi commit tự build/test/xanh** (Conventional Commits, scope theo layer):

1. `test(domain): replace sleep-based stagger test with fixed instants`
2. `test(easing): iterate Easing::ALL instead of a hand-maintained curve list`
3. `refactor(application): drop dead RenderEngineMut trait`
4. `test(application): replace GTK generation-guard test with FakeCancel`
5. `refactor(common): centralize spring settle and critical-band constants`
6. `refactor(domain): make GpuFrame immutable through with_* builders`
7. `refactor(domain): rename motion handler/render modules to state/sample`
8. `refactor(adapters): extract gtk AnimationRuntime and hide Rc from visualizer API`
9. `refactor(adapters): share in-memory fakes across unit and integration tests`
10. `docs(animation): add rustdoc to public API without adding inline comments`
11. `refactor(application): introduce Clock port and migrate implicit-now call sites` *(lớn, tách riêng)*
12. `refactor: deprecate duplicate path aliases (PlayOptions, GpuRenderEngine)` *(breaking — major)*

---

## 8. Definition of Done

Chạy từ workspace root:

```bash
cargo fmt --all -- --check
cargo clippy -p animation --all-targets --all-features -- -D warnings
cargo check -p animation
cargo check -p animation --all-features
cargo test  -p animation               # ≥58, không cần GTK
cargo test  -p animation --all-features # ≥65
cargo doc   -p animation --no-deps      # phải có doc cho public entry point
```

Ngưỡng `rg` sau mỗi commit:

| Kiểm tra | Kỳ vọng |
|---|---|
| `gtk4\|glib` trong `src/domain`, `src/application` | 0 |
| `use crate::adapters` trong `src/application` | 0 |
| `//`, `/* */` trong `src/` | 0 |
| `unwrap\|expect\|panic!` ngoài `#[cfg(test)]` | 0 |
| `pub use ...::*` | 0 |
| Enum/const định nghĩa mới ngoài `libs/common` | chỉ private & có lý do trong §2.2 |

---

## 9. Ghi chú quyết định (để tránh tranh luận lại)

- **Giữ `SlotId::*` tại `domain/animation.rs`**: chúng là ontology của type `SlotId`, không phải hằng số visual (`FRAME_INTERVAL`, `POP_START_SCALE`… đã ở `common`). Đưa `&'static str` vào `common` làm mất type safety mà không mang lại lợi ích cross-crate.
- **Giữ enum private trong feature crate**: rule "mọi enum về common" chỉ áp dụng cho enum là một phần của API/ontology. `Track`, `RunningStatus`, `PresentationState`, `AlphaMode` là chi tiếtimplement → private là rule ưu tiên hơn.
- **Giữ `Box<dyn ...>` trong router**: `AnimationRouter` là `!Send`/thread-local; static dispatch sẽ nhiễm type parameter vào mọi façade và test mà lợi ích không đo được.
- **Giữ presets trong `domain/presets`**: ranh giới do compiler enforce, adapter chỉ `use crate::domain::…`.
- **"0 comment inline" ≠ "0 rustdoc"**: `///` là tài liệu API, cần bổ sung; `//` giải thích code thì tiếp tục cấm.
