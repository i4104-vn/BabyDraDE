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
- `vi`: `VietnameseEngine` — có registry con chứa 10 kiểu gõ (xem mục 4) và áp
  dụng charset đầu ra cho cả preedit lẫn commit.

Các kiểu gõ mới dùng `PresetEngine`, wrapper quanh định nghĩa của `bamboo-core`;
`telex` và `vni` giữ nguyên engine cũ. Muốn thêm kiểu gõ: implement `InputEngine`
hoặc tạo `PresetEngine` rồi `register()` vào registry của `vi`.

Bảng mã đầu ra do `Charset` (17 lựa chọn) định nghĩa, chuyển đổi qua
`encode_charset()` của `bamboo-core`. Chọn bằng `ImeSetCharset`; chữ vẫn đi qua
`zwp_text_input_v3`, không mở thêm đường ra nào khác.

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
- Submenu `Kiểu gõ` → 10 kiểu gõ (mục 4).
- Submenu `Bảng mã` → 17 charset đầu ra (mục 4).

Icon và menu này dùng chung protocol bus của dự án, không phải D-Bus hay một
process riêng: compositor phát trạng thái qua topic `ime/state` (retained, nên
subscriber muộn vẫn nhận ngay), còn khi bấm menu thì gửi
`Request::ImeSetLanguage`, `Request::ImeSetMethod` hoặc `Request::ImeSetCharset`.
Nhờ vậy icon luôn đồng bộ với state của engine mà không cần service hay tiến
trình riêng nào khác. Sự kiện `ImeStateChanged` cũng mang theo charset hiện tại.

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

Các kiểu gõ còn lại (dùng chung định nghĩa của `bamboo-core`):

| Kiểu gõ | Ghi chú |
|---|---|
| `Telex`, `VNI` | Engine cũ, giữ hành vi trước đây. |
| `VIQR` | Dấu bằng dấu câu: `^`, `'`, `` ` ``, `?`, `~`, `.`, `+`, `(`, `dd`. |
| `Microsoft layout` | Phím số `1`–`9` cho dấu và hình thái âm. |
| `Telex 2` | Telex + `[` / `]` / `{` / `}` cho `ơ` / `ư` hoa thường. |
| `Telex W` | Telex với `w` chuyển thành `ư`. |
| `Telex + VNI` | Chấp nhận cả chữ cái Telex lẫn chữ số VNI. |
| `Telex + VNI + VIQR` | Cả ba nhóm phím trên. |
| `VNI Bàn phím tiếng Pháp` | AZERTY: `é`, `"`, `'`, `(`, `-`, `è`, `_`, `ç`, `à`, `&`. |
| `Custom` | Phím được cấu hình qua `VietnameseEngine::set_custom_rules()`. |

Bảng mã đầu ra (`ImeSetCharset`): `Unicode` (mặc định), `TCVN3 (ABC)`,
`VNI Windows`, `Unicode tổ hợp`, `Windows 1258 codepage`, `VIQR`, `VISCII`,
`VPS`, `BKHCM 1`, `BKHCM 2`, `Vietware X`, `Vietware Full`, `UTF-8`,
`NCR Decimal`, `NCR Hex`, `Unicode C string Hex`, `Unicode C string Decimal`.
Mặc dù có tên là UTF-8/NCR/C string, kết quả vẫn là một chuỗi Unicode gửi qua
`commit_string()`; các bảng mã 1 byte dùng mã byte tương ứng làm điểm code
Unicode, nên cần font/encoding phù hợp ở phía client.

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
- Chưa có UI cho phép nhập quy tắc `Custom`; chỉ đổi được qua API
  `VietnameseEngine::set_custom_rules()`.
- Các bảng mã 1 byte (TCVN3, VNI Windows, VISCII, VPS, BKHCM, Vietware) tạo ra
  chuỗi có điểm code tương ứng với byte legacy; cần font/encoding phù hợp ở
  client để hiển thị đúng.
