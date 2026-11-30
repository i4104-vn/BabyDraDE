# Input method trong BabyDraDE

BabyDraDE chạy engine gõ tiếng Việt **ngay trong compositor**. Không có daemon
IME bên ngoài, không có popup gợi ý. Âm tiết đang gõ được hiển thị bằng preedit
và chỉ được commit khi gặp dấu cách hoặc ký tự ngắt; cách này tương thích cả
terminal không hỗ trợ `delete_surrounding_text`.

## 1. Kiến trúc

```
app (phím thô) → handle_ime() → EngineRegistry → EngineUpdate
                                      │
                                      └→ zwp_text_input_v3.commit_string() → app
```

Engine nằm ở crate `libs/ime`, tách hoàn toàn khỏi Smithay:

- `InputEngine`: trait chung cho mọi engine.
- `EngineRegistry`: chứa các ngôn ngữ, chọn ngôn ngữ active.
- `en`: `EnglishEngine` — forward mọi phím, không compose.
- `vi`: `VietnameseEngine` — có registry con chứa `telex` và `vni`.

Muốn thêm kiểu gõ khác: implement `InputEngine`, `register()` vào registry của
`vi`. Không sửa registry hay hai method hiện có.

## 2. Luồng một phím

1. `modules/input/keyboard/mod.rs` chạy filter: launcher → switcher → shortcut →
   IME. IME là filter cuối cùng, chỉ chạy sau khi các shortcut đã được xử lý.
2. `filters::handle_ime()` bỏ qua phím nếu có Ctrl/Alt/Super/AltGr, hoặc ô nhập
   đang focus không có `zwp_text_input_v3` active (launcher, terminal thuần...).
3. `EngineRegistry::process()` đưa keysym vào engine active.
4. `EngineUpdate` gồm:
   - `delete_before`: số byte cần xóa trước con trỏ (dành cho engine cần thay thế).
   - `preedit`: âm tiết đang gõ, hiển thị ngay trong ứng dụng.
   - `commit`: âm tiết hoàn chỉnh, được gửi khi gặp ký tự ngắt.
   - `forward`: phím có được đi tiếp vào app hay không.
5. `apply_ime_update()` gọi `delete_surrounding_text()`, `commit_string()` rồi
   `done(false)` trên `zwp_text_input_v3` đang active, và intercept phím nếu
   engine đã tiêu thụ.

Ví dụ `ee` hiển thị ngay `ê` dưới dạng preedit; khi gõ dấu cách, `ê` được commit
và dấu cách được ứng dụng nhận như bình thường. Điều này tránh lỗi chuỗi bị lặp
ở các terminal không áp dụng yêu cầu xóa văn bản lân cận.

## 3. Đổi ngôn ngữ / kiểu gõ

| Tổ hợp | Tác dụng |
|---|---|
| `Super + Space` | đổi `en` ↔ `vi` |
| `Super + Shift + Space` | đổi `telex` ↔ `vni` (bật `vi` nếu đang ở `en`) |

Engine được reset khi đổi ngôn ngữ, đổi kiểu gõ, hoặc khi focus thay đổi.

Ngoài phím tắt, icon IME nằm ngay trong tray của topbar do compositor vẽ, cạnh
ô nhiệt độ. Icon hiển thị ngôn ngữ hiện tại (`EN` / `VI`) và có menu:

- `English` / `Tiếng Việt`.
- Submenu `Tiếng Việt` → `Telex` / `VNI`.

Icon và menu này dùng chung protocol bus của dự án, không phải D-Bus hay một
process riêng: compositor phát trạng thái qua topic `ime/state` (retained, nên
subscriber muộn vẫn nhận ngay), còn khi bấm menu thì gửi
`Request::ImeSetLanguage` hoặc `Request::ImeSetMethod`. Nhờ vậy icon luôn đồng
bộ với state của engine mà không cần service hay tiến trình riêng nào khác.

## 4. Bảng gõ

Telex (theo Unikey):

| Ký tự | Phím |
|---|---|
| â / ê / ô | `aa` / `ee` / `oo` |
| ă | `aw` |
| ơ / ư | `ow` / `uw` (hoặc `w` đứng riêng) |
| đ | `dd` |
| sắc / huyền / hỏi / ngã / nặng | `s` / `f` / `r` / `x` / `j` |
| xóa dấu | `z`, hoặc bấm lại phím dấu (vd `ass` → `as`) |

VNI:

| Ký tự | Phím |
|---|---|
| â / ê / ô | `6` |
| ơ / ư | `7` |
| ă | `8` |
| đ | `d9` (hoặc `dd`) |
| sắc / huyền / hỏi / ngã / nặng | `1` / `2` / `3` / `4` / `5` |
| xóa dấu | `0` |

Dấu thanh được đặt tự động theo nguyên âm chính của âm tiết.

## 5. Protocol được giữ lại / bỏ đi

- Giữ: `zwp_text_input_v3` (`TextInputManagerState` + `delegate_text_input_manager!`).
  Đây là đường duy nhất để đưa chữ vào client.
- Bỏ: `zwp_input_method_v2`, `zwp_virtual_keyboard_v1`, keyboard grab, popup
  role `zwp_input_popup_surface_v2`, env `QT_IM_MODULE`/`GTK_IM_MODULE`/...,
  và không khởi chạy IME bên ngoài.

Smithay 0.7 chỉ gửi `enter`/`leave` cho text input khi có instance input method.
Vì không còn instance nào, `focus_changed()` trong `delegates/seat.rs` gọi trực
tiếp `text_input.enter()` / `leave()` để client vẫn nhận trạng thái focus.

## 6. Giới hạn hiện tại

- Chưa hỗ trợ lựa chọn kiểu đặt dấu `hòa`/`hoà` của Unikey (đang dùng kiểu mới).
- Chưa gõ được vào ô search của launcher nội bộ: ô đó là UI do compositor vẽ,
  không phải client có `zwp_text_input_v3`.
- Qt5 dùng text-input v2 nên không nhận chữ từ đường này; cần Qt6 hoặc app dùng
  text-input v3.
- Chưa hỗ trợ các kiểu gõ khác ngoài `Telex` và `VNI` trong menu `Input Method`
  của các IME khác: `VNI Bàn phím tiếng Pháp`, `VIQR`, `Microsoft layout`,
  `Telex 2`, `Telex + VNI`, `Telex W`, `Telex + VNI + VIQR`, `Custom`. Mọi kiểu
  khác đều bị từ chối qua `ImeSetMethod`.
- Chưa có lựa chọn bảng mã đầu ra (`Output charset`): ngoài `Unicode` (mặc định,
  gửi qua `zwp_text_input_v3.commit_string()`), chưa hỗ trợ `BKHCM 1`,
  `NCR Decimal`, `VNI Windows`, `Windows 1258 codepage`, `Unicode tổ hợp`,
  `Vietware X`, `Vietware Full`, `Unicode C string Hex`, `VPS`, `UTF-8`,
  `NCR Hex`, `Unicode C string Decimal`, `TCVN3 (ABC)`, `VIQR`, `VISCII`,
  `BKHCM 2`. Không chuyển đổi bảng mã trên đường text-input v3.
