# Input method trong BabyDraDE

BabyDraDE chạy engine gõ tiếng Việt **ngay trong compositor**. Không có daemon
IME bên ngoài, không có popup gợi ý. Âm tiết đang gõ được hiển thị bằng preedit
và được commit ngay khi gặp **bất kỳ phím không tạo chữ** (dấu câu, ký tự đặc
biệt, chữ số không dùng để gõ, dấu cách, phím điều khiển...), không chỉ dấu
<<<<<<< HEAD
cách; phím đó sau đó được forward nguyên vẹn cho client. Cách này tương thích
cả terminal không hỗ trợ `delete_surrounding_text`.
=======
cách; phím đó sau đó được forward nguyên vẹn cho client. Hai ngoại lệ là modifier:
nhấn `Shift` chỉ được forward, không commit; nhấn `Ctrl` thì commit âm tiết đang
gõ rồi phím `Ctrl` vẫn được forward. Cách này tương thích cả terminal không hỗ
trợ `delete_surrounding_text`.
>>>>>>> refs/remotes/origin/main

## 1. Kiến trúc

```
app (phím thô) → handle_ime() → EngineRegistry → EngineUpdate
                                      │
                                      └→ zwp_text_input_v3.commit_string() → app
```

Engine nằm ở crate `libs/ime`, tách hoàn toàn khỏi Smithay:

- `InputEngine`: trait chung cho mọi engine.
- `EngineRegistry`: chứa các ngôn ngữ, chọn ngôn ngữ active, và có chế độ
  bypass (forward raw, không compose) cho ô nhạy cảm.
- `en`: `EnglishEngine` — forward mọi phím, không compose.
- `vi`: `VietnameseEngine` — có registry con chứa 9 kiểu gõ (xem mục 4) và áp
  dụng charset đầu ra cho cả preedit lẫn commit.

Cả 9 kiểu gõ đều dùng `PresetEngine`, wrapper quanh định nghĩa của
`bamboo-core`. Engine bamboo được giữ liên tục trong suốt âm tiết. `auto_correct`
được bật cho hầu hết preset: tổ hợp hợp lệ mới lên dấu tiếng Việt, tổ hợp sai
giữ nguyên raw. Riêng `Microsoft layout` và `Telex 2` tắt `auto_correct` vì phím
dấu của chúng (`1`–`9`, `[` / `]`) tạo ra dạng viết không phải âm tiết đứng riêng;
bật auto-correct sẽ làm các phím này bị trả về raw hết.
Muốn thêm kiểu gõ: chọn preset của `bamboo-core`, tạo `PresetEngine` rồi
`register()` vào registry của `vi`.

Bảng mã đầu ra do `Charset` (17 lựa chọn) định nghĩa, chuyển đổi qua
`encode_charset()` của `bamboo-core`. Chọn bằng `ImeSetCharset`; chữ vẫn đi qua
`zwp_text_input_v3`, không mở thêm đường ra nào khác.

## 2. Luồng một phím

1. `modules/input/keyboard/mod.rs` chạy filter: launcher → switcher → shortcut →
   IME. IME là filter cuối cùng, chỉ chạy sau khi các shortcut đã được xử lý.
<<<<<<< HEAD
2. `filters::handle_ime()` bỏ qua phím nếu có Ctrl/Alt/Super/AltGr, hoặc ô nhập
=======
2. Modifier luôn được forward để client nhận đúng trạng thái phím: `Shift` (cùng
   Caps Lock, Alt, Super, AltGr) không đưa vào engine nên không commit; `Ctrl`
   khi bấm xuống commit âm tiết đang gõ rồi mới forward. Phím có Ctrl/Alt/Super/
   AltGr khác không được compose. `filters::handle_ime()` cũng bỏ qua nếu ô nhập
>>>>>>> refs/remotes/origin/main
   đang focus không có `zwp_text_input_v3` active (launcher, terminal thuần...).
   Trước khi đưa phím vào engine, `sync_ime_bypass()` đối chiếu trạng thái
   bypass với loại nội dung của ô đang focus (xem "Ô mật khẩu" bên dưới).
3. `EngineRegistry::process()` đưa keysym vào engine active, hoặc chỉ forward
   raw nếu đang ở chế độ bypass.
4. `EngineUpdate` gồm:
   - `delete_before`: số byte cần xóa trước con trỏ (dành cho engine cần thay thế).
   - `preedit`: âm tiết đang gõ, hiển thị ngay trong ứng dụng.
<<<<<<< HEAD
   - `commit`: âm tiết hoàn chỉnh, được gửi khi gặp bất kỳ phím không tạo chữ.
=======
   - `commit`: âm tiết hoàn chỉnh, được gửi khi gặp bất kỳ phím không tạo chữ hoặc khi bấm `Ctrl`.
>>>>>>> refs/remotes/origin/main
   - `forward`: phím có được đi tiếp vào app hay không.
5. `apply_ime_update()` gọi `delete_surrounding_text()`, `commit_string()` rồi
   `done(false)` trên `zwp_text_input_v3` đang active, và intercept phím nếu
   engine đã tiêu thụ.

Ví dụ `ee` hiển thị ngay `ê` dưới dạng preedit. Phím tạo chữ chỉ cập nhật
preedit và bị engine tiêu thụ; ngược lại, khi gõ dấu cách **hoặc bất kỳ phím
không tạo chữ nào** (`.`, `,`, `!`, `?`, chữ số với Telex, Tab, mũi tên...),
<<<<<<< HEAD
preedit được commit rồi phím đó được ứng dụng nhận nguyên vẹn. Với VNI, `1` /
=======
preedit được commit rồi phím đó được ứng dụng nhận nguyên vẹn. Nhấn `Shift` thì
preedit giữ nguyên (phím được forward để client xử lý chữ hoa); nhấn `Ctrl` thì
preedit được commit ngay, còn nhả `Ctrl` chỉ forward. Với VNI, `1` /
>>>>>>> refs/remotes/origin/main
`2` / `6` / `9` vẫn là phím tạo chữ nên không ngắt âm tiết. Backspace đi sửa preedit;
khi preedit rỗng thì chỉ forward. Với các preset bật `auto_correct`, từ sai như
`mymfyk`, `cashs`, `asdf` trả về nguyên raw thay vì bị bắt thành `mỳmyk`, `cáhs`,
`ádf`. Cách này tránh lỗi chuỗi bị lặp ở các terminal không áp dụng yêu cầu
xóa văn bản lân cận.

### Ô mật khẩu / nội dung nhạy cảm

Client báo loại nội dung qua `zwp_text_input_v3.set_content_type`. Khi purpose
là `password` / `pin`, hoặc hint có cờ `sensitive_data`, compositor bật chế độ
**bypass** của `EngineRegistry`: phím nào cũng được forward nguyên vẹn như gõ
tiếng Anh, không sinh preedit. Âm tiết đang gõ ở ô trước đó bị hủy (không được
commit) và preedit trên client bị xóa ngay khi chuyển sang ô nhạy cảm.

Engine đang chọn **không đổi**: rời ô password là gõ tiếng Việt bình thường lại
ngay, kể cả khi đang ở `vi`. Nói cách khác, chỉ có việc compose bị tạm tắt,
ngôn ngữ/kiểu gõ/bảng mã người dùng chọn vẫn được giữ nguyên.

Terminal thuần không có `zwp_text_input_v3` nên đã luôn IME bỏ qua sẵn. Terminal
có text-input nhưng không báo purpose `password` (ví dụ prompt `sudo`) thì vẫn
gõ tiếng Việt như thường; muốn gõ raw ở đó thì tự đổi sang `en` bằng tổ hợp ở
mục 3.

## 3. Đổi ngôn ngữ / kiểu gõ

| Tổ hợp | Tác dụng |
|---|---|
<<<<<<< HEAD
| Giữ `Ctrl + Shift`, bấm lại `Shift` hoặc `Control` | đổi `en` ↔ `vi` |

Engine được reset khi đổi ngôn ngữ, đổi kiểu gõ, hoặc khi focus thay đổi. Kiểu
gõ và bảng mã chọn qua tray của topbar (xem bên dưới).
=======
| Giữ `Ctrl + Shift`, rồi nhả `Shift` hoặc `Ctrl` | đổi `en` ↔ `vi` |

Chỉ đổi ngôn ngữ khi người dùng **nhả** một trong hai phím; giữ nguyên cả hai
thì không đổi. Nếu đang giữ `Ctrl + Shift` mà bấm thêm phím khác (kể cả shortcut
`Ctrl + Shift + key` từ keymap), compositor không nuốt phím đó và hủy lần đổi
đang chờ, để phím đi tới shortcut/client như bình thường. Engine được reset khi
đổi ngôn ngữ, đổi kiểu gõ, hoặc khi focus thay đổi. Kiểu gõ và bảng mã chọn qua
tray của topbar (xem bên dưới).
>>>>>>> refs/remotes/origin/main

Ngoài phím tắt, icon IME nằm ngay trong tray của topbar do compositor vẽ, cạnh
ô nhiệt độ. Icon hiển thị ngôn ngữ hiện tại (`EN` / `VI`) và có menu:

- `English` / `Tiếng Việt`.
- Submenu `Kiểu gõ` → 9 kiểu gõ (mục 4).
- Submenu `Bảng mã` → 17 charset đầu ra (mục 4).

Icon và menu này dùng chung protocol bus của dự án, không phải D-Bus hay một
process riêng: compositor phát trạng thái qua topic `ime/state` (retained, nên
subscriber muộn vẫn nhận ngay), còn khi bấm menu thì gửi
`Request::ImeSetLanguage`, `Request::ImeSetMethod` hoặc `Request::ImeSetCharset`.
Nhờ vậy icon luôn đồng bộ với state của engine mà không cần service hay tiến
trình riêng nào khác. Sự kiện `ImeStateChanged` cũng mang theo charset hiện tại.
<<<<<<< HEAD
=======
Mỗi khi ngôn ngữ hoặc kiểu gõ đổi, dynamic island của topbar hiện tên tương ứng
(tên ngôn ngữ khi đổi `EN`/`VI`, tên kiểu gõ khi đổi kiểu gõ).
>>>>>>> refs/remotes/origin/main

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

Dấu thanh được đặt tự động theo nguyên âm chính của âm tiết. Các chữ số VNI
luôn là phím tạo chữ, kể cả `1`; còn với Telex, chữ số là phím không tạo chữ nên
sẽ commit preedit rồi được forward nguyên vẹn.

`auto_correct` được bật cho mọi kiểu gõ trừ `Microsoft layout` và `Telex 2`: tổ
hợp không tạo được âm tiết tiếng Việt trả về đúng các phím đã gõ (`mymfyk`,
`cashs`, `asdf`), còn tổ hợp hợp lệ vẫn lên dấu bình thường (`hoaf` → `hòa`,
`tieengs` → `tiếng`). Hai preset ngoại lệ giữ `auto_correct = false` để `1`–`9`
và `[` / `]` vẫn tạo được dạng viết riêng của chúng (`a1` → `aă`, `aa[` → `âơ`).

Các kiểu gõ còn lại (dùng chung định nghĩa của `bamboo-core`):

| Kiểu gõ | Ghi chú |
|---|---|
| `Telex`, `VNI` | Preset chuẩn của bamboo-core. |
| `VIQR` | Dấu bằng dấu câu: `^`, `'`, `` ` ``, `?`, `~`, `.`, `+`, `(`, `dd`. |
| `Microsoft layout` | Phím số `1`–`9` cho dấu và hình thái âm. |
| `Telex 2` | Telex + `[` / `]` / `{` / `}` cho `ơ` / `ư` hoa thường. |
| `Telex W` | Telex với `w` chuyển thành `ư`. |
| `Telex + VNI` | Chấp nhận cả chữ cái Telex lẫn chữ số VNI. |
| `Telex + VNI + VIQR` | Cả ba nhóm phím trên. |
| `VNI Bàn phím tiếng Pháp` | AZERTY: `é`, `"`, `'`, `(`, `-`, `è`, `_`, `ç`, `à`, `&`. |

Với mọi kiểu gõ, phím không tạo chữ đều commit preedit rồi được client nhận lại
nguyên vẹn (dấu câu, ký tự đặc biệt, dấu cách, phím điều khiển); sự kiện nhả
phím thì chỉ forward. Riêng VIQR và `Telex + VNI + VIQR` dùng chính dấu câu
(`^`, `'`, `` ` ``, `?`, `~`, `.`, `+`, `(`) làm phím tạo chữ, nên muốn ngắt từ
ở hai kiểu này thì dùng dấu phẩy, dấu cách hoặc phím điều khiển.

Bảng mã đầu ra (`ImeSetCharset`): `Unicode` (mặc định), `TCVN3 (ABC)`,
`VNI Windows`, `Unicode tổ hợp`, `Windows 1258 codepage`, `VIQR`, `VISCII`,
`VPS`, `BKHCM 1`, `BKHCM 2`, `Vietware X`, `Vietware Full`, `UTF-8`,
`NCR Decimal`, `NCR Hex`, `Unicode C string Hex`, `Unicode C string Decimal`.
Mặc dù có tên là UTF-8/NCR/C string, kết quả vẫn là một chuỗi Unicode gửi qua
`commit_string()`; các bảng mã 1 byte dùng mã byte tương ứng làm điểm code
Unicode, nên cần font/encoding phù hợp ở phía client.

## 5. Protocol được giữ lại / bỏ đi

- Giữ: `zwp_text_input_v3` (`TextInputManagerState` + `delegate_text_input_manager!`).
  Đây là đường duy nhất để đưa chữ vào client, và cũng là nơi compositor đọc
  `set_content_type` để nhận diện ô mật khẩu.
- Bỏ: `zwp_input_method_v2`, `zwp_virtual_keyboard_v1`, keyboard grab, popup
  role `zwp_input_popup_surface_v2`, env `QT_IM_MODULE`/`GTK_IM_MODULE`/...,
  và không khởi chạy IME bên ngoài.

Smithay 0.7 chỉ gửi `enter`/`leave` cho text input khi có instance input method.
Vì không còn instance nào, `focus_changed()` trong `delegates/seat.rs` gọi trực
tiếp `text_input.enter()` / `leave()` để client vẫn nhận trạng thái focus.

## 6. Giới hạn hiện tại

- Chưa hỗ trợ lựa chọn kiểu đặt dấu `hòa`/`hoà` của Unikey (đang dùng kiểu mới).
- `auto_correct` bật theo preset (tắt riêng cho `Microsoft layout` và `Telex 2`),
  chưa có tùy chọn tắt từ UI: từ sai trả về nguyên raw/English; dấu câu và ký tự
  đặc biệt luôn được commit rồi forward nguyên vẹn cho client, engine không nuốt.
- Chưa gõ được vào ô search của launcher nội bộ: ô đó là UI do compositor vẽ,
  không phải client có `zwp_text_input_v3`.
- Terminal có text-input v3 nhưng không báo purpose `password` (ví dụ prompt
  `sudo` của terminal emulator) không tự nhận diện được là ô mật khẩu; phải đổi
  sang `en` bằng tay.
- Qt5 dùng text-input v2 nên không nhận chữ từ đường này; cần Qt6 hoặc app dùng
  text-input v3.
- Các bảng mã 1 byte (TCVN3, VNI Windows, VISCII, VPS, BKHCM, Vietware) tạo ra
  chuỗi có điểm code tương ứng với byte legacy; cần font/encoding phù hợp ở
  client để hiển thị đúng.
