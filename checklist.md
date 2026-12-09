# Checklist refactor `libs/animation`

Trạng thái tổng quan: **hoàn tất code + migrate + kiểm tra build/lint/test**. Còn lại: cập nhật README, rà soát diff và chốt commit.

- Ngày bắt đầu: 2026-12-09
- Phạm vi: `libs/animation`, `crates/BabyDraDE`, `crates/BabyDraWM`, `libs/ui-kit`
- Kiến trúc đích: Clean/Hexagonal (`domain` / `application` / `adapters` / `presets`)
- API đích: `AnimationSpec` khai báo + preset registry + `AnimationSource`; router điều phối; GTK facade thread-local

---

## 0. Khảo sát & baseline

- [x] Đọc toàn bộ source `libs/animation/`
- [x] Liệt kê toàn bộ call site trong `BabyDraDE`, `BabyDraWM`, `ui-kit`
- [x] Chạy baseline: `cargo test -p animation --all-features` → 47 tests pass
- [x] Chốt mapping API cũ → API mới (xem bảng cuối file)

## 1. Tái cấu trúc thư mục

- [x] `core/` → `domain/`
- [x] `gtk/` → `adapters/gtk/`
- [x] `gtk/adapter/scheduler` → `adapters/gpu/engine.rs`
- [x] `effects/` → `presets/`
- [x] Xoá các thư mục cũ `core/`, `gtk/`, `effects/`
- [x] Làm phẳng `presets/effects/{lock_screen,overlays,presence,slide,window}` → `presets/*`
- [x] Xoá `presets/effects/mod.rs` và thư mục `presets/effects`

## 2. Domain layer

- [x] `domain/animation.rs`: `SlotId` (`MAIN`, `BACKDROP`, `CARD`, `CONTENT`)
- [x] `TrackInstruction` + `LayerSpec` (`Set` / `Tween` / `Spring`)
- [x] `AnimationSpec` nhiều layer, build `GpuAnimator` theo layer
- [x] `AnimationSource` (`frame_at` + `is_animating_at`)
- [x] `impl AnimationSource for GpuAnimator`
- [x] `impl AnimationSource for Box<T>` (hỗ trợ source boxed)
- [x] `domain/cancel.rs`: trait `Cancel` (+ impl cho closure)
- [x] `domain/frame.rs`: `GpuFrame`, `GpuTransform`
- [x] `domain/property/animator.rs`: `GpuAnimator`
- [x] Sửa import domain cho `clock.rs`, `animator.rs`, `tween/*`, `stagger/*`
- [x] `domain/mod.rs` với re-export công khai

## 3. Application layer (router)

- [x] `application/render.rs`: `RenderId`, `RenderTick`, `RenderEngine`
- [x] `application/router.rs`: `AnimationRouter`
- [x] Port `AnimationTarget` (`present`, `is_alive`)
- [x] `TargetBinding`, `SourceBinding`, `PlayOptions`, `AnimationHandle`
- [x] Lifecycle callback: `on_complete`, `on_cancel`, `cancel`
- [x] `cancel()` remove animation + set `Cancelled` + unregister + chạy `on_cancel`
- [x] `application/mod.rs`
- [x] Router instance dùng được độc lập (inject engine/target)

## 4. Adapters

### GPU

- [x] `GpuRenderEngine` implement `RenderEngine`
- [x] Giữ nguyên revision/presentation dedup
- [x] `get` / `get_mut` / remove theo `RenderId`
- [x] Test dedup: idle frame, frame thay đổi, dừng khi settle, remove
- [x] `adapters/gpu/mod.rs`

### GTK

- [x] `GtkGpuTarget` implement `AnimationTarget` + kiểm tra liveness
- [x] `runner.rs`: facade thread-local
- [x] API facade: `play`, `play_all`, `play_source`, `play_sources`, `sample`, `cancel`
- [x] `AnimationGeneration` / `GenerationGuard` giữ vai trò cancellation
- [x] `visualizer.rs`: adapter cho `AudioVisualizer`
- [x] Re-export `PlayOptions` từ `animation::gtk`
- [x] `adapters/gtk/mod.rs`, `adapters/mod.rs`

## 5. Presets

### Khai báo (trả `AnimationSpec`)

- [x] `fade`, `fade_after`, `fade_layer`
- [x] `pop`, `pop_after`
- [x] `slide_in`, `slide_out`
- [x] `resize_width`, `resize_width_fade`, `resize_width_pop`, `resize_size`
- [x] `shake`

### Stateful (`AnimationSource`)

- [x] `PanelMotion` (giữ stored mutable source cho close replay)
- [x] `DockMotion`
- [x] `SwitcherMotion` (+ `is_animating_at`)
- [x] `SearchMotion` (thêm `AnimationSource`, `frame_at` dùng frame phần tử 0)
- [x] `WindowMotion` + `WindowFrame` (open/close/minimize/restore/transition)
- [x] `LayerLockMotion` + `LayerLockFrame` (enter/exit spec)
- [x] `LockScreenMotion` + `LockPose` (chỉ dùng để sample pose; playback qua `lock_enter_spec` / `lock_exit_spec`)
- [x] `AudioVisualizer`
- [x] `presets/lock_screen/mod.rs`: tách `layer_*` và `screen_*`
- [x] `presets/mod.rs` export thống nhất

## 6. `lib.rs`

- [x] Khai báo module `domain`, `application`, `adapters`, `presets`
- [x] Root re-export API công khai
- [x] `gtk` re-export có feature-gate `#[cfg(feature = "gtk")]`
- [x] `cargo check -p animation --all-features` sạch

## 7. Migrate `BabyDraDE`

- [x] `src/domain/motion.rs`: chuyển toàn bộ builder sang `AnimationSpec`
- [x] `lock/transition.rs`: `play_all` + `SlotId::BACKDROP/CARD`, sample pose từ `LockScreenMotion`
- [x] `lock/window.rs`: `play` + `lock_shake`
- [x] `topbar/island/.../motion/transition.rs`: `play`/`play_all`, spec gộp `MAIN` + `CONTENT`
- [x] `topbar/island/.../popover/animation.rs`: `play` + `popover_exit`
- [x] `topbar/island/.../popover/lifecycle.rs`: `play` + `popover_enter`
- [x] `desktop/wallpaper/view.rs`: `play` + `wallpaper_fade`
- [x] `topbar/control/tray/controller.rs`: `play` + `tray_width_*`
- [x] `topbar/skeleton.rs`: `play` + stagger delay trong preset
- [x] Không còn call site dùng `run` / `run_all` / `Run` cũ

## 8. Migrate `BabyDraWM`

- [x] `src/domain/motion.rs`: `PanelMotion`, `slide_in/out`, preset toolbar
- [x] `tools/settings/chrome/window.rs`: `PanelMotion` + `play_source`
- [x] `screenshot_editor/render/toolbar.rs`: `play` + toolbar exit
- [x] `screenshot_editor/canvas/handler/commit.rs`: `play` + toolbar enter/exit
- [x] `overlays/switcher/models/switcher.rs`: `SwitcherMotion`
- [x] `overlays/switcher/state/handler.rs`: `SwitcherMotion::preview_at`
- [x] `overlays/switcher/render.rs`: `SwitcherMotion` (kể cả test)
- [x] `overlays/launcher/search/state/models.rs`: `SearchMotion`
- [x] `modules/window/models/animation.rs`: `WindowMotion` + `WindowFrame`
- [x] `modules/window/animation/lifecycle.rs`: open/close/minimize/restore/transition
- [x] `modules/wayland/protocols/layer_shell.rs`: `LayerLockMotion` + `LayerLockFrame`

## 9. Migrate `ui-kit`

- [x] `components/dock/state.rs`: `DockEffect` → `DockMotion`, giữ API nội bộ
- [x] Không còn import `Effect` / `effects::*` cũ

## 10. Kiểm tra chất lượng

- [x] `cargo check -p animation --all-features` pass
- [x] `cargo check -p BabyDraDE -p BabyDraWM -p ui-kit` pass
- [x] `cargo clippy -p animation --all-targets --all-features -- -D warnings` pass
- [x] `cargo clippy -p BabyDraDE -p BabyDraWM -p ui-kit --all-targets --all-features -- -D warnings` pass
- [x] `cargo test -p animation --all-features` → **47 passed**
- [x] `cargo test -p BabyDraDE -p BabyDraWM -p ui-kit --all-features` → **69 + 133 + 33 passed**, 0 failed
- [x] `cargo fmt --all` + `cargo fmt --all -- --check` sạch
- [x] `rg` xác nhận không còn `GpuEffect`, `Effect`, `DockEffect`, `SwitcherEffect`, `SearchReveal`, `WindowEffect`, `LayerLockEffect`, `LockScreenEffect`, `PanelPresence`, `FadeReveal`, `PopEffect`, `ResizeEffect`, `SlideEffect`, `ShakeEffect`
- [x] `rg` xác nhận không còn `.animator()` ở call site ngoài crate
- [x] Không còn thư mục rỗng / file cũ trong `libs/animation/src`

## 11. Dọn lịch sử & việc còn lại

- [x] Cập nhật `libs/animation/README.md` theo cây thư mục & API mới
- [x] Rà soát diff cuối (`git diff`, `git diff --cached`)
- [x] `git add -A` để dọn trạng thái rename/deleted trong index
- [x] Dọn commit refactor cũ: `git reset --soft cb6a2f6` (`feat(animation): add animation GPU render engine`)
- [x] Tạo backup trước khi dọn: `backup/animation-refactor-pre-clean` (de1dea7) và `backup/gpu-engine` (cb6a2f6)
- [ ] Chạy lại toàn bộ test workspace lần cuối trước khi commit (lần chạy trước bị gián đoạn; test 4 crate liên quan đã xanh)
- [ ] Commit phần kiến trúc mới (khi được yêu cầu)
- [ ] Force-push `origin/refactor` nếu muốn remote khớp lịch sử mới (hiện remote vẫn ở de1dea7)

---

## Phụ lục: mapping API cũ → mới

| Cũ | Mới |
|---|---|
| `FadeReveal` | `fade` / `fade_after` / `fade_layer` |
| `PopEffect` | `pop` / `pop_after` |
| `SlideEffect` | `slide_in` / `slide_out` |
| `ResizeEffect` | `resize_width`, `resize_width_fade`, `resize_width_pop`, `resize_size` |
| `ShakeEffect` | `shake` |
| `DockEffect` | `DockMotion` |
| `PanelPresence` | `PanelMotion` |
| `SwitcherEffect` | `SwitcherMotion` |
| `SearchReveal` | `SearchMotion` |
| `WindowEffect` / `WindowEffectFrame` | `WindowMotion` / `WindowFrame` |
| `LayerLockEffect` / `LayerLockEffectFrame` | `LayerLockMotion` / `LayerLockFrame` |
| `LockScreenEffect` / `LockScreenFrame` | `LockScreenMotion` / `LockPose` + `lock_enter_spec` / `lock_exit_spec` |
| `gtk::run` / `gtk::run_all` + `Run` | `gtk::play` / `gtk::play_all` + `PlayOptions` |
| `gtk::run` với stateful source | `gtk::play_source` / `gtk::play_sources` |
