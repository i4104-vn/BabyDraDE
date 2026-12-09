Checklist cải thiện libs/animation — áp dụng rust-hexagonal
Mục tiêu: nâng mức tuân thủ từ ~90% (theo audit trước) lên ~100%, tập trung vào chỗ yếu nhất là application/router và ranh giới facade. Nguyên tắc đi kèm: right-size — không ép DDD thừa vào code animation thuần; enum state máy nội bộ thì giữ private, chỉ đưa ontology dùng chung vào common.
0. Nguyên tắc giữ trong suốt quá trình
- ☐ Mọi thay đổi giữ cargo check -p animation (không feature) và --all-features đều pass; không có gtk4/glib lọt vào domain/, application/, presets/.
- ☐ Giữ mod.rs thuần mod + pub use; không đưa logic vào index module (hiện 18/18 file đã đạt).
- ☐ Giữ convention "0 comment" của repo; biography/ý định chỉ ghi trong README, không ghi // trong source.
- ☐ use luôn ở đầu file (ngoại lệ duy nhất: #[cfg(test)] mod tests); private → pub(crate) → pub chỉ ở biên layer.
- ☐ Không thêm pass-through wrapper mới; trait impl được phép forward sang inherent method (như GtkGpuTarget::present → apply).
- ☐ Enum/const dùng chung giữa các crate → libs/common; enum trạng thái nội bộ (PresentationState, RunningStatus, LayerSource, Track, AlphaMode) giữ private tại chỗ — không đẩy lên common vô tội vạ.
- ☐ Không dùng std::thread::spawn trực tiếp (hiện không có); nếu cần thread nền → common::threading::spawn_*.
- ☐ Error flow: crate hiện không có Result public → N/A; nếu thêm lỗi thì domain error → application error → adapter map, không trả String/Box<dyn Error>.
1. Application layer — ưu tiên P0
- ☐ Tách port theo role (application/ports/): render.rs (RenderEngine, RenderId, RenderTick), target.rs (AnimationTarget, bindings), play.rs (PlayOptions, AnimationHandle, callback). application/mod.rs chỉ re-export.
- ☐ Interface Segregation cho RenderEngine: get_mut (render.rs:34) chỉ được dùng trong test (engine.rs:222) → tách thành RenderEngineMut: RenderEngine hoặc trait riêng để port chính chỉ còn 5 method mà router thực sự gọi.
- ☐ Tạo fake in-memory cho application test (§6): FakeRenderEngine (lưu Vec<(RenderId, GpuAnimator)>, advance trả tick giả), FakeTarget { alive, frames }. Đặt dưới application/testing.rs với #[cfg(test)] hoặc adapters/in_memory/ — không cần mock framework.
- ☐ Test router (hiện 0 test trên 454 dòng): play → advance → on_complete đúng 1 lần; cancel() → on_cancel + unregister; target is_alive=false → cancel; GenerationGuard kích hoạt → cancel; multi-slot play_all; custom source dedup frame (router.rs:152-161); handle đã finish thì is_running=false.
- ☐ Public alias cho callback: đổi take_pending() -> Vec<Callback> (router.rs:445) thành Vec<Box<dyn FnOnce()>> hoặc pub type PendingCallback = Box<dyn FnOnce()>.
- ☐ Đánh giá static dispatch (§4): AnimationRouter đang Box<dyn RenderEngine> + Box<dyn AnimationTarget> cho dù mọi target đều là GtkGpuTarget. Cân nhắc AnimationRouter<E: RenderEngine, T: AnimationTarget>; giữ dyn cho AnimationSource (source đa dạng) và callback. Ghi rõ trade-off (!Send, nhiễm type parameter) trước khi đổi.
- ☐ Composition root: runner.rs:14 đang khởi tạo AnimationRouter::new(GpuRenderEngine::new()) ngay trong adapter. Quyết định: giữ facade như tiny composition root có chủ đích, hoặc chuyển wiring ra app. Ghi结论 vào README §2.
2. Adapter GTK — ưu tiên P0/P1
- ☐ [P0] Sửa advance trùng (runner.rs:103-114): mỗi tick callback đang advance toàn router → N lần/frame với play_all/multi-transition (lock/transition.rs:208). Đổi thành một tick driver thread-local duy nhất: play* chỉ đăng ký animation, driver gọi router.advance() + take_pending() một lần mỗi frame. Tiêu chí: 2 animation chạy đồng thời → mỗi present được gọi đúng 1 lần/frame.
- ☐ [P1] Bỏ double boxing (runner.rs:55 + router.rs:64): play_source box rồi SourceBinding::new box lại → Box<Box<dyn AnimationSource>>. Cho SourceBinding::new nhận Box<dyn AnimationSource> hoặc dùng constructor riêng cho đường boxed.
- ☐ [P1] Gỡ coupling adapter → presets (visualizer.rs:3): đưa presets vào domain::presets (xem §3) hoặc định nghĩa port SignalSource trong domain rồi adapter nhận source từ caller. Sau đó sơ đồ phụ thuộc README.md:82-94 khớp code.
- ☐ [P2] Duplicate path: PlayOptions có 2 path (animation::PlayOptions, animation::gtk::PlayOptions ở gtk/mod.rs:11). Chọn một path canonical, path kia giữ alias + ghi chú trong doc.
- ☐ [P2] Root re-export adapter: lib.rs:6 đưa GpuRenderEngine lên root. Giữ nhưng ghi rõ đây là tiện ích, layer boundary vẫn là animation::adapters::gpu.
3. Ranh giới lib.rs / vị trí presets — P1
- ☐ Thay pub use presets::*; (lib.rs:19) bằng danh sách đích danh như các re-export khác — neon京东 hết glob re-export trong crate.
- ☐ Quyết định vị trí presets: hiện là module ngang hàng thứ 4 nhưng thực chất trả domain value / implement domain trait. Đưa về domain::presets để dependency rule được compiler enforce, hoặc giữ nguyên nhưng ghi rõ trong lib.rs/README rằng đây là domain-side catalog. Tiêu chí: sau đổi, adapters/gtk/visualizer.rs chỉ còn use crate::domain::….
- ☐ #[non_exhaustive] cho TrackInstruction (domain/animation.rs:31) — public enum dễ bị downstream match; thêm variant mới hiện là breaking change (GpuFrame/GpuTransform đã làm đúng ở frame.rs:2,36).
- ☐ Chốt chính sách type common: giữ "0 re-export" như README:13 (chấp nhận consumer phụ thuộc common) hoặc re-export Easing, GpuProperty, SpringConfig, SlideDirection để crate tự-contained. Cập nhật README theo lựa chọn.
- ☐ Chốt chính sách docs: convention "0 comment" đang làm cargo doc trống. Nếu giữ, ghi rõ trade-off; nếu muốn docs, chỉ thêm //! ở lib.rs + /// ở API biên, không đụng code nội bộ.
4. Layout & convention (§1, §2) — P2
- ☐ Giữ nguyên giới hạn ≤6 file .rs/thư mục: hiện domain 4, domain/easing 5, application 3, adapters/gtk 5 — đạt; thêm file phải tách topic subfolder.
- ☐ Đánh giá flatten các folder chỉ có 1 file logic: domain/property/animator.rs → domain/property.rs, domain/time/clock.rs → domain/time.rs, adapters/gpu/engine.rs → adapters/gpu.rs, presets/window/motion.rs → presets/window.rs. domain/motion/mod.rs là hub có 3 subdir → giữ nguyên.
- ☐ SlotId::MAIN/BACKDROP/CARD/CONTENT (domain/animation.rs:12-15) là magic string ngữ nghĩa: cân nhắc đưa vào common::constants::visual::animation::slots theo rule centralized constants.
- ☐ Rà soát 7 expect() production (domain/animation.rs:187, presets/lock_screen/{layer:60,screen:89,92}, presence/{dock:28,panel:45}, window/motion.rs:194): gom helper spec.animator_for(slot, now) -> Option<_> rồi fallback unwrap_or_else(|| GpuAnimator::new_at(now)) nếu muốn hết panic path trong library.
5. Testing (§6)
- ☐ Domain unit test: giữ nguyên (đã đủ theo skill — thuần, zero I/O).
- ☐ Application test với in-memory fake: bổ sung (mục 1) — tiêu chí ≥6 test bao phủ lifecycle.
- ☐ Adapter test: GPU engine đã có 4 test dedup (engine.rs:170-245); cân nhắc test contract cho GtkGpuTarget::is_alive/cleanup CSS nếu có môi trường headless — đánh dấu optional, không block.
- ☐ Integration test ở tests/ cho đường AnimationSpec → Router → Frame với fake target (public API), không cần GTK.
6. Definition of Done
- ☐ cargo fmt --all -- --check
- ☐ cargo clippy -p animation --all-targets --all-features -- -D warnings
- ☐ cargo check -p animation và cargo check -p animation --all-features
- ☐ cargo test -p animation --all-features (số test tăng từ 47, router có test)
- ☐ cargo test --workspace --all-features — ô còn lại của checklist.md:156
- ☐ rg xác nhận: không gtk4::/glib:: trong domain/application/presets; không glob re-export; không Box<Box<dyn…>>; adapter không use crate::presets::…
- ☐ Cập nhật libs/animation/README.md §2 (sơ đồ phụ thuộc), §4 (router), §10 (phân bổ test) theo kết quả thực tế.