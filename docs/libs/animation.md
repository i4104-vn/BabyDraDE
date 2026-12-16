# libs/animation — Hệ thống animation độc lập với nhịp khung hình

`animation` cung cấp nguyên tố chuyển động dùng chung cho giao diện GTK
(shell, ui-kit) và cho compositor. Hệ thống tách ba câu hỏi vốn hay bị trộn
lẫn: "hiệu ứng là gì" (spec/preset, khai báo bằng dữ liệu), "đang ở thời
điểm nào của hiệu ứng" (tính theo thời gian tuyệt đối, không đếm frame), và
"ai vẽ kết quả lên widget" (target/adapter của từng môi trường).

Nhờ tính theo mốc thời gian (`Instant`) thay vì cộng dồn bước mỗi frame,
animation cho kết quả nhất quán dù tốc độ làm tươi là 60 Hz, 120 Hz hay
máy chậm bỏ qua vài frame. Phần lõi không phụ thuộc GTK; phần nối với widget
GTK nằm sau feature `gtk`.

Tài liệu chuyên sâu về thiết kế nội bộ của crate này còn có sẵn tại
`libs/animation/README.md`. File này tóm tắt cấu trúc và cách dùng để tra cứu
nhanh trong bộ tài liệu chung.

## 1. Thông tin nhanh

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `libs/animation/` |
| Phụ thuộc nội bộ | `libs/common` (enum/hằng số thời lượng, easing, thuộc tính GPU) |
| Phụ thuộc ngoài | Tùy chọn `gtk4`/`glib` khi bật feature `gtk` (mặc định tắt) |
| Nơi tiêu thụ | `BabyDraDE`, `BabyDraWM` (công cụ GTK và overlay), `ui-kit` |
| Mô hình kiến trúc | `domain` (thuần dữ liệu/toán) -> `application` (router) -> `adapters` (GPU engine, GTK facade) |

## 2. Cây thư mục

```text
libs/animation/
├── Cargo.toml                 # dep bắt buộc common; gtk4/glib tùy chọn
├── README.md                  # Tài liệu chuyên sâu của riêng crate này
├── tests/
│   └── router_flow.rs         # Kiểm thử tích hợp qua API công khai, không GTK
└── src/
    ├── lib.rs                 # Re-export: spec, router, facade gtk, preset
    ├── domain/                # Lõi thuần: không GTK, không I/O
    │   ├── mod.rs
    │   ├── animation.rs       # SlotId, LayerSpec, TrackInstruction,
    │   │                      #   AnimationSpec, AnimationSource
    │   ├── cancel.rs          # Trait Cancel + hiện thực cho closure Fn()->bool
    │   ├── frame.rs           # GpuFrame, GpuTransform (trạng thái hình ảnh tại t)
    │   ├── property.rs        # GpuAnimator: máy trạng thái tính giá trị thuộc tính tại t
    │   ├── time.rs            # Tiện ích thời gian (tick giữa hai mốc, cache tick)
    │   ├── easing/
    │   │   ├── mod.rs
    │   │   ├── ext.rs         # EasingExt::apply nối enum trong common với hàm tính
    │   │   ├── standard.rs    # Đường cong bậc: linear, quad, cubic, sine, quart, ...
    │   │   ├── overshoot.rs   # Đường cong vượt ngưỡng: back, elastic, bounce
    │   │   └── tests.rs
    │   ├── motion/            # Bộ dao động theo thời gian dùng lại được
    │   │   ├── mod.rs
    │   │   ├── tween/         # mod.rs, handler.rs (điều khiển), render.rs (tính giá trị tại t)
    │   │   ├── spring/        # mod.rs, handler.rs, render.rs, solver.rs (giải lò xo)
    │   │   └── stagger/       # mod.rs, handler.rs, render.rs (hiệu ứng lần lượt)
    │   └── presets/           # Catalog hiệu ứng dựng sẵn phía domain
    │       ├── mod.rs
    │       ├── window.rs      # WindowMotion/WindowFrame cho cửa sổ
    │       ├── lock_screen/
    │       │   ├── mod.rs
    │       │   ├── layer.rs   # LayerLockMotion: vào/ra của lớp khóa màn hình
    │       │   └── screen.rs  # LockScreenMotion + LockPose của toàn màn hình khóa
    │       ├── overlays/
    │       │   ├── mod.rs
    │       │   ├── search.rs  # SearchMotion: mở/đóng launcher theo từng hàng
    │       │   ├── shake.rs   # shake: rung ngang khi nhập sai
    │       │   └── switcher.rs# SwitcherMotion: cuộn/preview của trình chuyển cửa sổ
    │       ├── presence/
    │       │   ├── mod.rs
    │       │   ├── dock.rs    # DockMotion: chọn, nổi bật, hiện diện của dock
    │       │   ├── fade.rs    # fade/fade_after/fade_layer (khai báo)
    │       │   ├── panel.rs   # PanelMotion: trượt + mờ cho panel
    │       │   ├── pop.rs     # pop/pop_after (khai báo)
    │       │   └── visualizer.rs # AudioVisualizer: cột sóng âm thanh
    │       └── slide/
    │           ├── mod.rs
    │           ├── motion.rs  # slide_in/slide_out (khai báo)
    │           └── resize.rs  # resize_width*, resize_size (khai báo)
    ├── application/           # Điều phối vòng đời, không biết GTK
    │   ├── mod.rs
    │   ├── router.rs          # AnimationRouter: phát, hủy, lấy mẫu, callback
    │   ├── testing.rs         # FakeRenderEngine/FakeTarget cho test trong crate
    │   └── ports/
    │       ├── mod.rs
    │       ├── render.rs      # RenderEngine, RenderId, RenderTick
    │       ├── target.rs      # AnimationTarget, TargetBinding, SourceBinding
    │       └── play.rs        # PlayOptions, AnimationHandle, PendingCallback
    └── adapters/              # Cài đặt port cho môi trường cụ thể
        ├── mod.rs
        ├── gpu.rs             # GpuRenderEngine: giữ animator, khử present trùng
        └── gtk/               # [feature gtk] cầu nối widget GTK
            ├── mod.rs         # Facade: play/play_all/play_source/play_sources/sample/cancel
            ├── runner.rs      # Router thread-local + tick driver theo frame clock
            ├── target.rs      # GtkGpuTarget: áp GpuFrame lên widget (CSS opacity/transform)
            ├── generation.rs  # AnimationGeneration/GenerationGuard để hủy thế hệ cũ
            └── visualizer.rs  # run_audio_visualizer(_with_levels): cột sóng âm, mức thật hoặc giả lập
```

## 3. Mô hình khai báo animation

### 3.1 Hai cách mô tả một hiệu ứng

| Cách | Kiểu chính | Khi nào dùng |
|---|---|---|
| Khai báo toàn bộ bằng dữ liệu | `AnimationSpec` gồm nhiều `LayerSpec` theo `SlotId`, mỗi layer gồm danh sách `TrackInstruction` (`Set`/`Tween`/`Spring`) | Hiệu ứng cố định: mở/đóng panel, fade, pop, resize, khóa màn hình. Dễ test vì chỉ là dữ liệu |
| Thủ tục có trạng thái | `AnimationSource` (`frame_at(now)` + `is_animating_at(now)`) | Hiệu ứng tự giữ vị trí/độ nổi bật theo tương tác: dock, switcher, search, cửa sổ, lớp khóa màn hình, visualizer |

`SlotId` (`MAIN`, `BACKDROP`, `CARD`, `CONTENT`, hoặc `SlotId::new("tên")`)
định danh từng lớp mục tiêu trong một hiệu ứng nhiều lớp. Router gắn mỗi
layer với đúng widget có cùng slot; call site không tự tính thứ tự.

### 3.2 Thuộc tính được điều khiển

Mỗi track nhắm tới một `GpuProperty` của `libs/common` (opacity, các thành
phần translate/scale, ...). `GpuAnimator` biến danh sách track của một layer
thành giá trị hiện tại tại thời điểm `t` bằng cách đánh giá các tween lò xo
đã cấu hình — không có danh sách bước tích lũy theo frame.

Preset trong `domain/presets/` ghép thuộc tính, thời lượng và easing thành
hiệu ứng có nghĩa, ví dụ:

- Nhóm khai báo (`AnimationSpec`): `fade`, `fade_after`, `fade_layer`,
  `pop`, `pop_after`, `slide_in`, `slide_out`, `resize_width`,
  `resize_width_fade`, `resize_width_pop`, `resize_size`, `shake`, cùng các
  hàm tiện ích `lock_enter_spec`, `lock_exit_spec`,
  `layer_lock_enter_spec`, `layer_lock_exit_spec`.
- Nhóm có trạng thái (`AnimationSource`): `PanelMotion`, `DockMotion`,
  `SwitcherMotion`, `SearchMotion`, `WindowMotion` (+`WindowFrame`),
  `LayerLockMotion` (+frame), `LockScreenMotion` (+`LockPose` để lấy tư thế
  rồi phát bằng spec), `AudioVisualizer`.

### 3.3 Motion và easing

- `Tween`: nội suy có thời lượng cố định theo easing, có `delay` tùy chọn qua
  `animate_after`.
- `Spring`: lò xo Newton tới đích với cấu hình trong `common` (`SMOOTH`,
  `BOUNCY`, ...); solver giải tại thời điểm cần thay vì mô phỏng từng bước.
- `Stagger`: mở/đóng lần lượt nhiều phần tử theo hàng/cột.
- Easing trong `common::Easing` có hàm tính ở `domain/easing/standard.rs`
  (24 đường cong cơ bản) và `overshoot.rs` (back/elastic/bounce); `EasingExt`
  nối hai phía.

## 4. Router và vòng đời

`AnimationRouter` nằm ở tầng application, nhận các port qua constructor
thay vì tự biết môi trường vẽ:

```text
call site / preset
   -> AnimationSpec hoặc AnimationSource
   -> router.play* kèm TargetBinding(slot, target) và PlayOptions
   -> mỗi layer được đăng ký vào RenderEngine
   -> mỗi nhịp: engine.advance(now) -> RenderTick(buffer GpuFrame)
   -> router present frame cho từng AnimationTarget còn sống
   -> callback on_complete/on_cancel được gom vào pending, chạy ngoài borrow
```

Các port tách theo vai trò trong `application/ports/`:

| File | Nội dung |
|---|---|
| `render.rs` | `RenderEngine` (5 thao tác router gọi: insert/remove/get/advance/is_animating_at), `RenderId`, `RenderTick`; `get_mut` tách riêng thành `RenderEngineMut` vì chỉ dùng trong test |
| `target.rs` | `AnimationTarget` (`present(frame)`, `is_alive()`), `TargetBinding`, `SourceBinding` |
| `play.rs` | `PlayOptions` (`on_complete`, `on_cancel`, một `Cancel`), `AnimationHandle`, `PendingCallback = Box<dyn FnOnce()>` |

`PlayOptions` là nơi gắn điều kiện hủy: nhận một `Cancel` bất kỳ (closure
`Fn() -> bool`, hoặc `GenerationGuard` của adapter GTK). Khi điều kiện đúng
hoặc target mất (widget đã gỡ khỏi cây), router xếp `on_cancel`, gỡ đăng ký
khỏi engine và không present nữa. Callback chỉ chạy tối đa một lần.

`GpuRenderEngine` ở adapter GPU giữ các `GpuAnimator` theo `RenderId` và
khử present trùng bằng trạng thái trình bày (pending/active/settled theo
revision): chỉ phát frame khi giá trị đổi, đang chuyển động hoặc vừa kết
thúc cần frame cuối. Cách này giữ nguyên hành vi scheduler cũ trong bản
refactor.

## 5. Facade GTK

Khi bật feature `gtk`, call site giao diện chỉ dùng facade trong
`animation::gtk`:

```rust
play(&widget, spec, options);
play_all(spec, [(SlotId::MAIN, widget)], options);
play_source(&widget, motion, options);
play_sources(vec![(slot, boxed_source, widget)], options);
sample(handle, SlotId::MAIN);
cancel(handle);
```

Cách hoạt động:

- Một router dùng `GpuRenderEngine` được giữ ở thread-local của luồng GTK,
  được khởi tạo tại `adapters/gtk/runner.rs` (điểm nối composition root có
  chủ đích giữa port của application và engine cụ thể).
- Widget mục tiêu đầu tiên cung cấp frame clock. Mỗi `play*` đăng ký một tick
  callback trên clock đó, nhưng chỉ callback đầu tiên của mỗi frame thực thi
  `advance()` — các callback còn lại tự rút lui khi handle kết thúc. Nhờ vậy
  hai animation chạy đồng thời vẫn chỉ present mỗi target đúng một lần mỗi
  frame.
- `GtkGpuTarget` ghi `opacity`/`transform` bằng một CSS provider riêng của
  từng target, kiểm tra widget còn nằm trong cây (`root().is_some()`) mỗi lần
  advance và dọn provider khi rơi.
- `AnimationGeneration`/`GenerationGuard`: `begin()` tạo thế hệ mới và vô
  hiệu các animation cũ dùng guard cũ, là cơ chế hủy quen dùng cho chuyển
  trạng thái nhanh (mở rồi đóng panel ngay, ...).

`PlayOptions` dùng qua đường `animation::PlayOptions` là đường chính;
đường `animation::gtk::PlayOptions` là alias cùng kiểu để call site tiện import.

## 6. Profiling theo ứng dụng

Preset dùng chung nằm trong crate này, còn preset riêng của từng app nằm
trong `domain/motion.rs` của app đó:

| File | Nội dung riêng |
|---|---|
| `crates/BabyDraDE/src/domain/motion.rs` | Hiệu ứng của shell: popover vào/ra, island mở rộng/thu nhỏ, skeleton/toolbox, hình nền, khóa màn hình |
| `crates/BabyDraWM/src/domain/motion.rs` | Hiệu ứng của compositor: panel Settings, toolbar screenshot |

Nguyên tắc: call site trong app chỉ biết tên preset của app, không biết thuộc
tính/easing cụ thể. Đổi cảm giác chuyển động của riêng shell không cần sửa
crate dùng chung.

## 7. Cách thêm mới

- Hiệu ứng cố định mới: viết hàm trả `AnimationSpec` trong
  `domain/presets/<nhóm>/`, export qua `mod.rs` của nhóm và của presets.
- Hiệu ứng có trạng thái mới: tạo struct giữ `GpuAnimator`/`Tween`/`Spring`,
  triển khai `AnimationSource`, thêm constructor `*_at(now)` để test xác định
  (không phụ thuộc đồng hồ thật).
- Thuộc tính hình ảnh mới: thêm biến thể vào `common::GpuProperty`, tính trong
  `GpuAnimator` (`domain/property.rs`) và áp dụng trong `GtkGpuTarget`.
- Đường cong mới: thêm hàm ở easing, thêm biến thể `common::Easing` và nhánh
  trong `ext.rs`.

## 8. Kiểm thử

Phần lõi chạy không cần GTK: test easing, tween/spring/stagger, animator,
router với fake engine/target (`application/testing.rs`) và test tích hợp
`tests/router_flow.rs` đi đường spec -> router -> frame. Phần GTK có thêm
test cho tick driver trong `runner.rs`. Chạy:

```sh
cargo test -p animation
cargo test -p animation --all-features
```
