# libs/ime — Bộ gõ tiếng Anh và tiếng Việt

`ime` là lõi bộ gõ thuần của BabyDraDE. Nó nhận sự kiện phím thô (mã phím,
trạng thái nhấn/nhả, modifier), quyết định có soạn chữ đứng trước hay chuyển
tiếp phím cho ứng dụng, và trả về preedit (vùng đang soạn hiển thị tại chỗ)
hoặc commit (văn bản chốt). Crate này không biết Wayland, GTK hay màn hình;
`BabyDraWM` bao quanh nó và nối với giao thức text-input v3.

Ý nghĩa của thiết kế: đưa bộ gõ vào trong compositor thay vì một daemon IME
ngoài. Khi phím đến, compositor đã biết cửa sổ nào đang focus, nên chuyển
phím hay soạn chữ được quyết định tại một chỗ, không cần ứng dụng phải hỗ
trợ giao thức IME riêng ngoài `zwp_text_input_v3`.

## 1. Thông tin nhanh

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `libs/ime/` |
| Phụ thuộc nội bộ | Không có |
| Phụ thuộc ngoài | `bamboo-core 0.6` |
| Nơi tiêu thụ | `crates/BabyDraWM` (đăng ký engine mặc định bằng `builtin_registry()`) |
| Ngôn ngữ đã có | Tiếng Anh (`en`), tiếng Việt (`vi`) |

## 2. Cây thư mục

```text
libs/ime/
├── Cargo.toml
└── src/
    ├── lib.rs        # Re-export API; builtin_registry() tạo registry en+vi
    ├── model.rs      # EngineId, MethodId, Charset, KeyEvent, EngineUpdate
    ├── engine.rs     # Trait InputEngine: hợp đồng của một engine/duck typing
    ├── registry.rs   # EngineRegistry: giữ danh sách engine, engine đang chọn,
    │                 #   cơ chế bypass (chuyển tiếp khi tắt bộ gõ)
    ├── error.rs      # ImeError: engine/method/charset không hợp lệ
    ├── en/
    │   ├── mod.rs
    │   └── engine.rs # EnglishEngine: luôn forward, không soạn
    └── vi/
        ├── mod.rs
        ├── engine.rs # VietnameseEngine: bọc registry method + charset đầu ra
        ├── charset.rs# Mã hóa preedit/commit sang bảng mã đầu ra đã chọn
        ├── preset.rs # Preset khởi tạo sẵn (tên method/charset mặc định)
        └── methods/
            ├── mod.rs
            ├── core/           # Phương pháp nền, tự cài đặt tối thiểu
            │   ├── mod.rs
            │   ├── telex.rs    # Telex gốc rễ (dấu bằng phím chữ, vd. aa -> a^/...)
            │   └── vni.rs      # VNI gốc rễ (dấu bằng phím số phía sau)
            ├── standard/       # Biến thể chuẩn của từng họ
            │   ├── mod.rs
            │   ├── microsoft.rs
            │   ├── telex2.rs
            │   ├── telex_w.rs
            │   └── viqr.rs
            └── combined/       # Kết hợp khi người dùng quen nhiều kiểu gõ
                ├── mod.rs
                ├── telex_vni.rs
                ├── telex_vni_viqr.rs
                └── vni_french.rs
```

## 3. Mô hình dữ liệu

Định nghĩa nằm trong `model.rs`:

| Kiểu | Ý nghĩa |
|---|---|
| `EngineId` | Định danh ngôn ngữ: `EN` (`"en"`), `VI` (`"vi"`), hoặc chuỗi tự đặt khi đăng ký thêm engine |
| `MethodId` | Định danh phương pháp gõ trong engine tiếng Việt (9 giá trị có sẵn, xem mục 5) |
| `Charset` | Bảng mã đầu ra (17 giá trị, xem mục 6); mặc định `Unicode` |
| `KeyEvent` | Một phím: `sym` (mã keysym), `state` (Press/Release), `modifiers` (Shift/Ctrl/Alt/Super dạng bit) |
| `EngineUpdate` | Kết quả xử lý một phím: `preedit`, `commit`, `delete_before` (số ký tự phải xóa phía trước con trỏ vì preedit đổi), `forward` (có chuyển tiếp phím xuống dưới hay không) |
| `Modifiers` | Tập cờ modifier kèm theo phím |

`KeyEvent::pressed(sym)` là constructor tắt cho phím nhấn không modifier,
hay dùng trong test và khi gọi nhanh từ phía compositor.

Hợp đồng engine nằm trong `engine.rs`:

```text
InputEngine
  id()               -> ngôn ngữ của engine
  display_name()     -> tên hiển thị trong UI/settings
  process(event)     -> EngineUpdate cho phím vừa tới
  reset()            -> bỏ vùng soạn đang treo
  set_surrounding_text(text, cursor)  # mạc định làm rỗng: báo cho engine biết
                                      # đoạn văn quanh con trỏ của ứng dụng
  select_method(id)  -> đổi phương pháp gõ (mặc định báo UnsupportedMethod)
  active_method()    -> phương pháp đang dùng (mặc định None)
  select_charset(c)  -> đổi bảng mã đầu ra (mặc định báo UnsupportedCharset)
  active_charset()   -> bảng mã đang dùng (mặc định None)
```

`EngineRegistry` (`registry.rs`) giữ một danh sách `Box<dyn InputEngine>`,
chỉ một engine đang hoạt động tại một thời điểm, và thêm cơ chế bypass:

- `activate(id)` chuyển engine, engine cũ được `reset()` để không còn vùng
  soạn treo.
- `process(event)` chuyển tiếp cho engine đang chọn; khi bypass bật, toàn bộ
  phím được `EngineUpdate::forward()` mà không gọi engine nào.
- `set_bypass(true)` đồng thời hủy vùng soạn đang treo của engine hiện tại.
  Hạ bypass xuống khôi phục soạn với cùng một engine như trước. Tính chất
  này được test bằng một engine giả trong `registry.rs`.

## 4. Hai engine có sẵn

### 4.1 Tiếng Anh (`en/engine.rs`)

`EnglishEngine` không soạn chữ: mọi phím được trả `EngineUpdate::forward()`.
Dùng engine này khi muốn tắt tiếng Việt mà vẫn giữ cùng một cơ chế đăng ký
engine của compositor. Nó không hỗ trợ method/charset riêng; chọn method
khi đang ở engine tiếng Anh sẽ trả lỗi không hỗ trợ ở tầng registry.

### 4.2 Tiếng Việt (`vi/engine.rs`)

`VietnameseEngine` chứa hai lựa chọn độc lập:

1. Phương pháp gõ: một `EngineRegistry` con chứa 9 method, mỗi method là một
   engine triển khai thuật toán của `bamboo-core` qua các wrapper trong
   `vi/methods/`.
2. Bảng mã đầu ra: `Charset` đang chọn, mặc định `Unicode`. Khi method trả
   preedit/commit, engine mã hóa lại văn bản sang bảng mã này trước khi trả
   (`vi/charset.rs`), để ứng dụng nhận đúng dạng ký tự nó mong đợi.

Việc chọn method/charset có hiệu lực ngay và reset vùng soạn, vì preedit
đang treo thuộc về cách gõ cũ.

## 5. Chín phương pháp gõ

Tất cả đều dùng lại lõi thuật toán của `bamboo-core`; các file trong
`vi/methods/` chủ yếu khai báo cấu hình ngắn gọn của từng phương pháp
(đâu là phím dấu, đâu là lối thoát, thứ tự chuyển đổi) thay vì viết lại bộ
máy trạng thái:

| `MethodId` | Nhóm thư mục | Ý nghĩa ngắn |
|---|---|---|
| `TELEX` | `core/telex.rs` | Telex gốc: dấu thanh và dấu phụ đặt bằng phím chữ sau nguyên âm |
| `VNI` | `core/vni.rs` | VNI gốc: dấu thanh và dấu phụ đặt bằng phím số sau từ |
| `VIQR` | `standard/viqr.rs` | VIQR: dùng ký tự tách dấu theo chuẩn VIQR |
| `MICROSOFT` | `standard/microsoft.rs` | Kiểu gõ theo bàn phím Microsoft |
| `TELEX_2` | `standard/telex2.rs` | Biến thể Telex 2 |
| `TELEX_W` | `standard/telex_w.rs` | Biến thể Telex W |
| `TELEX_VNI` | `combined/telex_vni.rs` | Nhận cả hai kiểu Telex và VNI |
| `TELEX_VNI_VIQR` | `combined/telex_vni_viqr.rs` | Nhận Telex, VNI và VIQR |
| `VNI_FRENCH` | `combined/vni_french.rs` | VNI dùng với bố cục/phong cách kiểu Pháp |

Chia thư mục `core`/`standard`/`combined` chỉ là cách tổ chức khai báo;
mọi method đều đăng ký vào registry con của `VietnameseEngine` như nhau.
Thêm phương pháp mới thường gồm khai báo wrapper về `bamboo-core`, đăng ký
vào constructor của `VietnameseEngine`, thêm hằng số `MethodId` và điểm
đổi method ở phía compositor/shell nếu cần chọn bằng giao diện.

## 6. Mười bảy bảng mã đầu ra

`Charset` có 17 giá trị, khai báo trong `model.rs` và mã hóa tại
`vi/charset.rs`: `Unicode` (mặc định), `Tcvn3`, `VniWindows`,
`UnicodeCompound`, `Windows1258`, `Viqr`, `Viscii`, `Vps`, `Bkhcm1`,
`Bkhcm2`, `VietwareX`, `VietwareFull`, `Utf8`, `NcrDecimal`, `NcrHex`,
`UnicodeCStringHex`, `UnicodeCStringDecimal`.

`Charset::ALL` liệt kê toàn bộ để giao diện tạo danh sách lựa chọn;
`FromStr` chấp nhận cả mã (`"tcvn3"`) lẫn tên hiển thị không phân biệt hoa
thường, vì giá trị đến từ giao diện hoặc từ bus IPC đều là chuỗi.

Chỉ khi bảng mã khác `Unicode` thì preedit và commit mới bị mã hóa lại.
Tiếng Anh và `forward` không bị ảnh hưởng.

## 7. Cách thức hoạt động khi một phím đến

```text
compositor (BabyDraWM) nhận phím từ seat
  -> đóng gói thành KeyEvent { sym, state, modifiers }
  -> EngineRegistry::process(event)
       bypass? ------------------> forward (ứng dụng nhận phím gốc)
       engine=en? ----------------> forward
       engine=vi?
           method (bamboo-core) xử lý phím
             -> EngineUpdate { preedit?, commit?, delete_before, forward }
           nếu charset != Unicode: mã hóa preedit/commit
  -> compositor áp dụng EngineUpdate lên text-input v3 của client focus:
       preedit thay thế vùng đang soạn (xóa delete_before ký tự phía trước)
       commit chốt một đoạn văn bản
       forward=true: phím không thuộc vùng soạn được gửi tiếp xuống client
```

Quy ước biên quan trọng:

- Bất kỳ phím nào không thuộc vùng đang soạn (kể cả dấu câu, phím điều
  hướng, phím chức năng) đều đi kèm hành vi "chốt preedit hiện tại rồi chuyển
  tiếp phím đó cho ứng dụng" ở tầng compositor. Thuật toán ở crate này trả
  thông tin vùng soạn và cờ chuyển tiếp; compositor chịu trách nhiệm áp dụng
  thứ tự chốt-rồi-chuyển.
- `set_surrounding_text` giúp method biết đoạn văn quanh con trỏ để xử lý
  đúng khi người dùng sửa giữa từ; không phải method nào cũng dùng tới nó.
- Đổi ngôn ngữ/phương pháp/bảng mã giữa chừng luôn đi kèm `reset()` ở tầng
  registry/compositor bridge, nên không có preedit nào bị diễn giải lẫn theo
  hai cách gõ.

## 8. Khởi tạo và điểm vào

`builtin_registry()` trong `lib.rs` tạo registry gồm `EnglishEngine` rồi
`VietnameseEngine`, engine đầu tiên (tiếng Anh) được kích hoạt mặc định.
`BabyDraWM` gọi hàm này khi dựng state compositor và giữ registry trong
`state.ime`. Đổi ngôn ngữ/phương pháp/bảng mã từ shell đi qua bus IPC tới
bridge trong compositor, không đi qua crate này.

## 9. Kiểm thử

Crate thuần dữ liệu nên test bằng phím giả lập: registry test phủ cơ chế
bypass (bật/tắt bypass, hủy vùng soạn treo, giữ nguyên engine khi khôi
phục), engine test phủ việc đăng ký đủ 9 method và mã hóa theo charset.
Không cần màn hình hay quyền thiết bị: chạy `cargo test -p ime`.
