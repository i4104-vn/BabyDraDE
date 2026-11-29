# Input method trong BabyDraDE: fcitx5 hoạt động thế nào và vì sao phải thêm các phần đó

Tài liệu này trả lời trực tiếp câu hỏi: **fcitx5 vốn là một app riêng, tại sao chúng ta phải sửa compositor?**

Câu trả lời ngắn: đúng là fcitx5 là app riêng, nhưng trên Wayland một app riêng **không thể tự chèn chữ vào app khác**. Mọi luồng dữ liệu giữa các app đều đi qua compositor. Vì vậy compositor phải "mở cổng" và làm trung gian. Chúng ta không nhúng fcitx5 vào WM; chúng ta cấp cho nó một đường dẫn.

---

## 1. Hai mô hình: X11 và Wayland

| | X11 | Wayland (BabyDraDE dùng Smithay) |
|---|---|---|
| Ai quản lý input method? | **X server** có sẵn giao thức XIM | **Không có trung tâm**. Compositor là trung gian duy nhất |
| fcitx5 đăng ký ở đâu? | Đăng ký làm XIM server với X server | Bind các global `zwp_*` do compositor tạo ra |
| App gửi phím cho ai? | Gửi cho X server → X server chuyển cho fcitx5 | Gửi cho compositor → compositor chuyển cho fcitx5 |
| WM có cần sửa không? | **Không**. Chỉ cần set `XMODIFIERS=@im=fcitx` | **Có**. Phải tạo global và delegate |

Trên X11, fcitx5 trông đúng là "một app không liên quan tới WM", vì X server đứng giữa. Trên Wayland không có cái "X server" đó: các client bị cách ly, không nói chuyện trực tiếp được với nhau. Muốn fcitx5 (client A) gõ chữ vào một app (client B), **bắt buộc phải đi qua compositor**.

---

## 2. fcitx5 thực sự là cái gì

fcitx5 là một **daemon/client-server framework** bằng C++, gồm 4 loại addon:

| Loại addon | Vai trò | Ví dụ |
|---|---|---|
| **Frontend** | Cách fcitx5 nói chuyện với app | `xim`, `dbus`, `wayland`, `ibus` |
| **Input engine** | Đổi phím thành chữ | `unikey` (tiếng Việt), `pinyin`, `anthy` |
| **UI** | Vẽ cửa sổ gợi ý | classic / Kimpanel |
| **Module** | Tích hợp hệ thống | `wayland`, `xcb`, `notificationitem` |

Điểm quan trọng:

- Engine (như Unikey) **nằm trong tiến trình fcitx5**, không nằm trong compositor.
- Mỗi app/client được fcitx5 gọi là một **input context**.
- Tùy vào frontend mà fcitx5 nhận phím theo đường khác nhau:
  - `xim` ← app X11 qua X server
  - `dbus` ← Gtk/Qt IM module (client-side plugin)
  - `wayland` ← compositor qua `zwp_input_method_v2`

BabyDraDE chọn đường **`wayland`**, tức là frontend native của Wayland. Đó là lý do phải sửa compositor.

---

## 3. Ba protocol global và lý do từng cái

```
 App (GTK/Qt/native) ── zwp_text_input_v3 ──▶ Compositor ── zwp_input_method_v2 ──▶ fcitx5 + Unikey
        ▲                                                                          │
        └───────── commit_string / preedit (text_input_v3) ◀─────────────────────────┘
        ▲                                                                          │
        └───────── key chưa xử lý (virtual_keyboard_v1) ◀────────────────────────────┘
```

| Global | Ai dùng | Chuyện gì xảy ra nếu thiếu |
|---|---|---|
| `zwp_text_input_v3` | App → compositor | App không có cách nào nói *"tôi có ô nhập ở đây, con trỏ ở tọa độ này"*, cũng không nhận được chữ fcitx5 gửi lại. App Wayland thuần không gõ được chữ nào. |
| `zwp_input_method_v2` | fcitx5 → compositor | fcitx5 không thể `activate`, gửi `commit_string`, xin grab bàn phím, hay tạo popup. Nó sẽ rớt về DBus/XIM. |
| `zwp_virtual_keyboard_v1` | fcitx5 → compositor → app | Những phím fcitx5 **không tiêu thụ** (chữ thường, Enter, mũi tên...) không có đường quay lại app → bị mất. |

Ngoài 3 global còn có **keyboard grab**, không phải global riêng mà là một request của `zwp_input_method_v2`: fcitx5 xin chiếm quyền nhận toàn bộ phím thô để compose chuỗi nhiều phím (Telex: `a` → `á` cần nhìn cả chuỗi, không phải một phím đơn lẻ).

---

## 4. Luồng hoạt động từng bước

### 4.1 Khởi động

1. `WaylandRuntime::new()` tạo 3 global (xem `modules/wayland/models/runtime.rs`).
2. Compositor export `WAYLAND_DISPLAY` = socket của chính nó.
3. Autostart chạy lệnh `fcitx5`; `ProcessLauncher` truyền `WAYLAND_DISPLAY` đó cho tiến trình con.
4. fcitx5 khởi động, thấy global `zwp_input_method_v2` → bật Wayland frontend (mặc định khi có `WAYLAND_DISPLAY`) → bind vào compositor.

### 4.2 App focus ô nhập

5. App tạo `zwp_text_input_v3` cho ô text.
6. Khi keyboard focus đổi, Smithay gọi `text_input.set_focus()` và `text_input.enter()` → gửi `activate` sang fcitx5 kèm `surrounding_text`, `content_type`, `done`.

### 4.3 Bạn gõ phím

7. Phím cứng đi vào `handle_keyboard()` (`modules/input/keyboard/mod.rs`).
8. **Filter shortcut của WM chạy trước** → `Super+Q`, `Alt+Tab`... vẫn hoạt động dù fcitx5 đang grab.
9. `keyboard.input()` → `input_forward()` → vì đang có grab, phím được gửi tới fcitx5 qua `zwp_input_method_keyboard_grab_v2.key`.
10. Unikey trong fcitx5 quyết định:
    - **Tiêu thụ** (đang compose): gửi `set_preedit_string("á")` + `commit_string("á")` + `done` → Smithay chuyển tiếp cho app qua `zwp_text_input_v3` → chữ hiện lên.
    - **Không tiêu thụ**: fcitx5 tạo virtual keyboard và gửi lại phím → Smithay đưa thẳng tới `wl_keyboard` của app.

### 4.4 Cửa sổ gợi ý

11. fcitx5 tạo surface với role `zwp_input_popup_surface_v2`.
12. Smithay gọi callback `new_popup()` của compositor → ta đưa popup vào `PopupManager`.
13. `Window::render_elements()` của Smithay tự render popup đó cùng cây surface của cửa sổ đang focus → candidate window hiện đúng chỗ.

---

## 5. Ánh xạ từng phần chúng ta thêm vào code

### 5.1 Ba global trong `modules/wayland/models/runtime.rs`

```rust
TextInputManagerState::new::<BabydraState>(display_handle);
InputMethodManagerState::new::<BabydraState, _>(display_handle, |_| true);
VirtualKeyboardManagerState::new::<BabydraState, _>(display_handle, |_| true);
```

**Vì sao phải làm vậy:** các struct này chỉ là wrapper quanh `GlobalId`. Nếu tạo rồi để ở biến local, `GlobalId` bị drop → global biến mất → fcitx5 không bind được. Vì vậy ta lưu chúng vào `ProtocolExtensions` để giữ sống suốt vòng đời compositor.

Tham số `|_| true` là bộ lọc client: cho phép mọi client bind. Đây là mặc định của anvil (compositor mẫu của Smithay). Có thể siết lại sau này nếu muốn chỉ fcitx5 được grab bàn phím.

### 5.2 Ba delegate macro trong `delegates/input_method.rs`

```rust
delegate_input_method_manager!(BabydraState);
delegate_text_input_manager!(BabydraState);
delegate_virtual_keyboard_manager!(BabydraState);
```

**Vì sao phải làm vậy:** `wayland-server` dùng dispatch tĩnh. Mỗi interface (`ZwpTextInputV3`, `ZwpInputMethodV2`, `ZwpVirtualKeyboardV1`, ...) cần một impl `Dispatch`/`GlobalDispatch` trên kiểu `State` của compositor. Macro tạo các impl đó và nối chúng tới `InputMethodManagerState`/`TextInputManagerState`/`VirtualKeyboardManagerState`. Thiếu macro là compile lỗi.

### 5.3 `impl InputMethodHandler` — 4 callback

Smithay không tự biết popup nên đặt vào `Space` của bạn ở đâu, nên nó gọi lại 4 hàm này:

| Callback | Vai trò | Nếu để trống |
|---|---|---|
| `new_popup(surface)` | Đưa popup vào `PopupManager` để được render | Candidate window không bao giờ hiện |
| `dismiss_popup(surface)` | Dọn popup khi fcitx5 deactivate | Popup cũ tồn lại, vẽ chồng lên app |
| `popup_repositioned(surface)` | Báo khi con trỏ text đổi vị trí | Không sao: geometry được chia sẻ qua `Arc<Mutex<...>>`, frame sau tự lấy giá trị mới |
| `parent_geometry(parent)` | Trả rectangle của cửa sổ cha | Popup không biết đặt ở đâu; Wayland **không có tọa độ toàn cục** cho client, nên chỉ compositor mới trả được |

`parent_geometry` tìm cửa sổ có `toplevel.wl_surface() == parent` trong `Space`, rồi trả `window.geometry()`. Đây chính là đoạn "dịch" từ không gian Wayland sang không gian compositor mà fcitx5 không tự làm được.

### 5.4 Dọn biến môi trường IM trong `app/bootstrap/input_method.rs`

**Đây là nguyên nhân trực tiếp của lỗi "mất gạch chân / nuốt chữ / nhảy chữ".**

Trước đây compositor set `GTK_IM_MODULE=fcitx`. Dù ta đã bỏ dòng set đó, biến này vẫn có thể **được kế thừa từ phiên đăng nhập** (ví dụ `/etc/environment`, `~/.profile`, hoặc một compositor host khi chạy nested). Khi đó xảy ra **hai đường input cùng lúc**:

```
phím → GTK IM module (D-Bus) → fcitx5    ┐
phím → compositor → zwp_input_method_v2 → fcitx5  ┘  ← fcitx5 có 2 input context
```

Hậu quả: phím bị xử lý hai lần hoặc rớt giữa hai context; preedit/commit bị áp dụng sai serial → app bỏ qua preedit (không có gạch chân) và chữ bị nuốt/nhảy.

Vì vậy ta **chủ động xóa** `GTK_IM_MODULE` (`std::env::remove_var`) trước khi GTK khởi tạo, thay vì chỉ "không set nếu chưa có". GTK khi đó tự dùng `zwp_text_input_v3` — một đường duy nhất, sạch.

Các biến còn lại:

- `QT_IM_MODULES="wayland;fcitx"`: Qt 6.8.2+ chọn module Wayland native trước, fallback sang fcitx — tránh cùng lỗi như GTK.
- `QT_IM_MODULE=fcitx`: vẫn cần cho Qt5 (Smithay 0.7.0 chỉ có text-input-**v3**, Qt5 không hỗ trợ).
- `SDL_IM_MODULE=fcitx`, `INPUT_METHOD=fcitx`, `XMODIFIERS=@im=fcitx` (chỉ có tác dụng khi có XWayland).

### 5.5 Thêm `fcitx5` vào autostart

Compositor không tự spawn fcitx5. Autostart là nơi phù hợp vì `ProcessLauncher` **đã set `WAYLAND_DISPLAY`** cho tiến trình con. Nhờ vậy không phải viết thêm code launch.

**Tránh xung đột phiên bản thứ hai:** fcitx5 từ chối chạy hai lần trên cùng một D-Bus session bus ("Is there another fcitx already running?"). Ở phiên nested/dev thường đã có một `fcitx5 -d` của host; instance ta spawn sẽ thoát ngay → compositor không có input method Wayland. Lệnh autostart mặc định vì vậy tự bảo vệ:

```sh
if pgrep -x fcitx5 >/dev/null 2>&1 && command -v dbus-run-session >/dev/null 2>&1; \
then exec dbus-run-session -- fcitx5; else exec fcitx5; fi
```

Khi đã có fcitx5, ta chạy instance của mình trên **private D-Bus session bus**. Cấu hình fcitx5 nằm trên filesystem (`~/.config/fcitx5`) nên vẫn áp dụng; chỉ `fcitx5-remote` từ shell bên ngoài không điều khiển được instance này.

Hệ quả: fcitx5 bị kill khi compositor thoát (vòng lặp trong `app/runtime.rs` kill toàn bộ child autostart) — hành vi nhất quán với các feature khác.

### 5.6 Giới hạn của launcher nội bộ

Ô tìm kiếm của launcher là UI do **compositor tự vẽ**, không phải một Wayland client: nó chèn trực tiếp ký tự từ keysym trong `handle_launcher()` và **không có `zwp_text_input_v3`**. fcitx5 vì thế không thể gửi preedit/commit vào đó. Đây là thiết kế hiện tại, không phải lỗi protocol — muốn gõ tiếng Việt có preedit phải dùng một ứng dụng Wayland thật (GTK/Qt/native), không phải ô search của launcher.

---

## 6. Tại sao không nhúng thẳng code fcitx5 vào WM

Không phải không thể, mà là **ngược lại với mục tiêu ít code**:

- Core fcitx5 là thư viện C++17 `libfcitx5core`, dùng CMake + `Fcitx5::Core`.
- Engine là file `.so` được `AddonManager` **dlopen lúc chạy** từ `lib/fcitx5` + `share/fcitx5`.
- Muốn nhúng phải viết lớp FFI qua ABI C++, tự khởi tạo `Instance`/`AddonManager`, tự viết frontend addon, tự đóng gói engine. Dự án fcitx5-android làm kiểu đó — và đó là cả một dự án riêng.
- Engine Unikey dùng giấy phép GPLv2+, cần cân nhắc nếu link tĩnh.

Với cách hiện tại, compositor **không biết và không cần biết** engine bên trong fcitx5 là gì. Bạn đổi Unikey sang Bamboo hay engine tiếng Trung thì **không sửa một dòng WM**.

---

## 7. Đường IM module/DBus (cái cũ) và lý do không chọn làm chính

Đường đó vẫn chạy: cài `fcitx5-gtk` + `fcitx5-qt`, set `GTK_IM_MODULE`/`QT_IM_MODULE`, fcitx5 giao tiếp qua DBus. Không cần sửa compositor. Nhưng có 3 hạn chế trên Wayland:

1. **Chỉ cho app có IM module** (GTK/Qt/SDL). App Wayland thuần dùng text-input thì không nhận được chữ.
2. **Popup không đặt đúng chỗ**: fcitx5 không biết con trỏ text ở đâu nếu compositor không gửi `text_input_rectangle`. Nó fallback sang cửa sổ X11 → mà BabyDraDE **chưa có XWayland** → không thấy cửa sổ gợi ý.
3. **Phím đi qua toolkit**, không qua compositor → khó đồng bộ với shortcut và keyboard grab của WM.

Đường native (đang dùng) giải quyết cả 3 và là cách KWin, Sway, Wayfire dùng.

---

## 8. Chi tiết riêng của Smithay 0.7.0 (để tránh hiểu nhầm)

- Smithay 0.7.0 **chỉ có `zwp_text_input_v3`**, không có v2. Đó là lý do Qt5 vẫn cần `QT_IM_MODULE`.
- Tài liệu Smithay bản mới hơn nhắc tới `KeyboardHandle::input_forward_bypassing_grab()` và việc so sánh `keyboard_grab_client()` với virtual keyboard client để tránh loop. **API đó không có trong 0.7.0**: virtual keyboard của bản này inject key thẳng vào `wl_keyboard` của client (`for_each_focused_kbds(...).key()`), nên không cần viết đoạn bypass.
- Text input chỉ gọi `enter()` khi đã có instance input method — nên fcitx5 chưa chạy thì app vẫn hoạt động bình thường.
- Popup đã được render sẵn bởi `Window::render_elements()` → không cần viết render element riêng.

---

## 9. Cấu hình và kiểm tra

Bật/tắt:

```toml
# ~/.babydra/babydra.conf
[autostart]
commands = ["babydra-desktop", "babydra-topbar", "fcitx5"]
```

Bỏ `fcitx5` khỏi danh sách để tắt. Giá trị mặc định là lệnh có private D-Bus guard ở mục 5.5; bạn có thể thay bằng `fcitx5` nếu chắc chắn session chỉ có một instance.

Cài đặt tối thiểu:

```bash
# ví dụ Arch
pacman -S fcitx5 fcitx5-unikey
# rồi bật Unikey trong fcitx5-configtool
```

Kiểm tra:

- `fcitx5-diagnose` — xem mục *Frontends setup* có dòng `frontend:wayland` không.
- `wayland-info | grep -i input` — thấy `zwp_input_method_v2`, `zwp_text_input_v3`, `zwp_virtual_keyboard_v1`.
- Log compositor: `~/.babydra/logs/window-manager.log`.

### Khắc phục: mất gạch chân, nuốt chữ, nhảy chữ

Thứ tự kiểm tra:

1. `echo $GTK_IM_MODULE` trong app đang test. Nếu khác rỗng → bạn đang chạy phiên cũ hoặc app được khởi động từ nơi khác; compositor đã xóa biến này, nhưng app sinh ra trước đó vẫn giữ nó. Khởi động lại app.
2. `pgrep -a fcitx5` — nếu có nhiều instance, tự dùng lệnh autostart mặc định (private D-Bus bus) hoặc tắt instance host.
3. Đảm bảo test trong app Wayland thật (GTK/Qt/native), không phải ô search của launcher nội bộ (xem 5.6).
4. `fcitx5 --verbose=key_trace=5` để xem fcitx5 có nhận phím và commit hay không.

---

## 10. Tóm tắt một câu

> fcitx5 là app riêng, nhưng trên Wayland app riêng không gõ chữ vào app khác được; compositor phải mở 3 cổng protocol và cắm 4 callback để làm trung gian — engine Unikey vẫn nằm hoàn toàn trong tiến trình fcitx5.
