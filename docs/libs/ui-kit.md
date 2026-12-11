# libs/ui-kit — Bộ thành phần giao diện GTK dùng chung

`ui-kit` gom các widget, helper vẽ và stylesheet mà shell, greeter và công
cụ GTK của compositor cùng dùng. Mục đích là để một nút bấm, một popover hay
một icon trong BabyDraDE trông và hoạt động giống hệt ở màn hình đăng nhập
hay trong Settings, mà không phải sao chép code giao diện giữa ba binary.

Crate này là tầng trình bày: nó không quyết định dữ liệu đến từ đâu. Dữ
liệu và logic nằm ở các binary (`BabyDraDE`, `BabyDraLogin`, công cụ của
`BabyDraWM`) và ở `libs/services`; `ui-kit` chỉ dựng widget và nhận callback.

## 1. Thông tin nhanh

| Hạng mục | Giá trị |
|---|---|
| Đường dẫn | `libs/ui-kit/` |
| Phụ thuộc nội bộ | `libs/animation`, `libs/common`, `libs/services` |
| Phụ thuộc ngoài chính | `gtk4`, `gtk4-layer-shell`, `gdk-pixbuf`, `cairo-rs`, `chrono` |
| Nơi tiêu thụ | `BabyDraDE` (shell), `BabyDraLogin` (greeter), công cụ GTK của `BabyDraWM` (Settings, file dialog, screenshot editor dùng một phần) |

## 2. Cây thư mục

```text
libs/ui-kit/
├── Cargo.toml
├── assets/                     # Tài sản nhúng vào binary lúc biên dịch
│   ├── logo.png                # Logo dùng cho nút chương trình/topbar
│   ├── icon_aliases.json       # Ánh xạ tên icon cần đổi sang tên thật
│   ├── dark/                   # 89 file SVG icon cho theme tối
│   ├── light/                  # 89 file SVG icon cho theme sáng
│   └── styles/
│       ├── README.md
│       ├── babydrade/          # dark.css, light.css, shared.css cấp dự án
│       └── core/shared/
│           ├── calendar/       # calendar.css
│           ├── control_center/ # control_center.css, power.css
│           ├── island/         # system_island.css
│           ├── launcher/       # launcher.css
│           ├── panel/          # clock/control...
│           │                   #   panel.css, clock.css, status.css,
│           │                   #   tray.css, taskbar.css, workspaces.css,
│           │                   #   system_monitor.css
│           ├── settings/       # clipboard.css, power.css, sound_effects.css
│           ├── shared/         # button.css, card.css, dialog.css, input.css,
│           │                   #   scrollbar.css, sidebar.css
│           └── themes/
│               └── babydra-default/css/  # theme.css, dark.css, light.css
└── src/
    ├── lib.rs                  # Re-export toàn bộ API công khai theo nhóm
    ├── locale.rs               # watch_locale_change: vẽ lại khi đổi ngôn ngữ
    ├── style.rs                # append_custom_css: nạp CSS tùy biến của user
    ├── theme/
    │   ├── mod.rs              # load_ui_kit_styles
    │   ├── engine.rs           # init_theme, set_dark_mode, reload, build_css
    │   ├── dark_css.rs         # CSS theme tối nhúng (chuỗi hằng)
    │   ├── light_css.rs        # CSS theme sáng nhúng (chuỗi hằng)
    │   └── shared_css.rs       # CSS dùng cho cả hai chế độ
    ├── layer_shell/
    │   ├── mod.rs
    │   ├── context.rs          # LayerWindowConfig: cấu hình cửa sổ layer-shell
    │   └── handler.rs          # init_layer_window: gắn layer, anchor, zone
    ├── components/
    │   ├── mod.rs
    │   ├── dock/
    │   │   ├── mod.rs
    │   │   ├── draw.rs         # draw_dock: vẽ dock từ state
    │   │   ├── layout.rs       # DockLayout: hình học icon, vùng chứa, chỉ số
    │   │   └── state.rs        # DockState: vị trí, hiện diện, hover, đóng/mở
    │   ├── edge_gesture/
    │   │   ├── mod.rs
    │   │   ├── draw.rs         # draw_edge_gesture, edge_bulge_path
    │   │   ├── layout.rs       # EdgeGestureSide/Shape, compute_depth
    │   │   └── state.rs        # EdgeGestureState: kéo cạnh, tiến độ, kích hoạt
    │   ├── file_chooser/
    │   │   ├── mod.rs
    │   │   ├── dialog.rs       # show(): dựng toàn bộ hộp thoại chọn file
    │   │   ├── state.rs        # Trạng thái duyệt file của hộp thoại
    │   │   ├── actions/        # mod.rs, toolbar.rs, wiring.rs (nút hành động)
    │   │   └── browse/         # mod.rs, format.rs, list.rs, navigation.rs, sidebar.rs
    │   ├── misc/
    │   │   ├── mod.rs
    │   │   ├── controls/       # button.rs, pill.rs, slider.rs, spotlight.rs, tile.rs
    │   │   └── indicators/     # badge.rs, disc.rs, icon.rs, separator.rs
    │   └── overlay/
    │       ├── mod.rs
    │       ├── context_menu/
    │       │   ├── mod.rs
    │       │   ├── construct.rs   # ContextMenuBuilder: vị trí, width, items
    │       │   ├── items.rs       # Hàng mục menu, submenu, item nguy hiểm
    │       │   ├── models.rs      # ContextMenu + hook hiển thị/đóng toàn cục
    │       │   └── widget.rs
    │       └── popover/
    │           ├── mod.rs
    │           ├── geometry/
    │           │   ├── mod.rs
    │           │   ├── types.rs   # FitPolicy, ScreenRect, PopoverFit
    │           │   ├── fit.rs     # flip/clamp/fit rect, rect theo vị trí con trỏ
    │           │   ├── apply.rs   # fit_popover cho widget thật (tọa độ màn hình)
    │           │   ├── widget.rs  # Rect của widget so với màn hình
    │           │   └── tests.rs
    │           └── widgets/
    │               ├── mod.rs
    │               ├── base.rs    # FluentPopover: khối popover cơ bản
    │               └── tooltip.rs # TooltipPopover, CardTooltip, TooltipRow
    ├── drawing/                # Vẽ tùy biến bằng cairo (không dùng widget sẵn)
    │   ├── mod.rs
    │   ├── battery.rs          # draw_cairo_battery, màu theo mức pin
    │   ├── cairo.rs            # bo góc, text, font đậm, panel dock, màu theo app
    │   ├── chart.rs            # draw_metric_chart: biểu đồ chỉ số hệ thống
    │   ├── ethernet.rs         # Biểu tượng ethernet vẽ tay
    │   └── image.rs            # Cắt tròn/vuông, mặt nạ tròn cho avatar/thumbnail
    └── icons/
        ├── mod.rs
        ├── widget.rs           # Icon (widget hiển thị icon), set_image_from_icon,
        │                       #   fallback icon, get_icon theo tên/theme/svg
        ├── app.rs              # Icon của ứng dụng theo window/pid/tên tiến trình
        ├── filesystem.rs       # Đọc pixbuf từ file/GIcon
        ├── theme.rs            # get_theme_icon_pixbuf theo theme hệ thống
        ├── assets/image.rs     # SVG icon đóng gói (dark/light), logo, icon có màu
        └── resolver/
            ├── mod.rs          # resolve_icon: chọn cặp sáng/tối cho một tên icon
            └── pairs.rs        # Bảng ghép cặp tên icon -> file svg tương ứng
```

## 3. Mô tả từng phần

### 3.1 Theme và stylesheet (`theme/`, `style.rs`, `assets/styles/`)

`init_theme()` là điểm vào khi ứng dụng khởi động: nó chọn chế độ sáng hay
tối (đọc từ theme hệ thống qua `libs/services`), nạp CSS dùng chung và CSS
theo chế độ từ các chuỗi hằng nhúng hoặc từ file trong
`assets/styles/`, rồi gắn vào màn hình GTK mặc định. `set_dark_mode` đổi chế
độ trong lúc chạy, `reload_theme`/`init_theme` lần nữa dùng khi phát hiện
theme hệ thống thay đổi. `is_dark_mode()` cho các phần còn lại của ứng dụng
biết chế độ hiện tại.

CSS tùy biến của người dùng nếu có được nạp thêm bằng `append_custom_css`
mà không cần biên dịch lại.

### 3.2 Cửa sổ layer-shell (`layer_shell/`)

`init_layer_window` bọc việc đặt một cửa sổ GTK thành layer-shell surface:
cấu hình lớp hiển thị, cạnh neo (anchor), vùng độc quyền và khoảng cách.
Cấu hình đi qua `LayerWindowConfig`; các surface của shell (topbar, desktop,
lock screen) và greeter đều qua đây thay vì lặp lại cùng một đoạn khởi tạo ở
từng nơi.

### 3.3 Components

- `misc/controls/`: nút kiểu Fluent (`FluentButton`), hộp pill chứa các nút
  nhỏ (`PillBox`), slider có gắn nhãn và debounce (`PillSlider`,
  `SettingsSlider`), tile chuyển đổi/trạng thái (`ToggleTile`, square tile,
  nút màu, nút icon), hiệu ứng spotlight quanh widget.
- `misc/indicators/`: `Badge` (số/thông báo nhỏ), `CircularDisc` (hình tròn
  chứa glyph), `Icon` từ file hoặc glyph dự phòng, `VerticalSeparator`.
- `overlay/popover/`: khối popover cơ bản và tooltip dạng card. Phần hình
  học (`geometry/`) tính vị trí để popover không tràn màn hình: đo rect của
  widget neo và màn hình, lật phía khi thiếu chỗ (`flip_position`), kẹp tọa
  độ trong biên, áp `FitPolicy` và căn theo con trỏ khi cần. Đây là phần
  từng gây lỗi tràn màn hình ở các panel; tách riêng để kiểm thử hình học.
- `overlay/context_menu/`: menu chuột phải kiểu builder, hỗ trợ submenu,
  icon theo tên/GIcon, nhạy/không nhạy theo trạng thái, mục nguy hiểm dạng
  phá hủy, và hook toàn cục để đóng mọi menu khi mở một panel khác.
- `dock/` và `edge_gesture/`: dock và cử chỉ kéo cạnh màn hình dùng chung
  giữa compositor overlay và shell — chia thành layout (hình học thuần),
  state (tiến độ, hover, mở/đóng) và draw (vẽ cairo) để compositor tự vẽ
  được mà không cần GTK widget.
- `file_chooser/`: hộp thoại chọn file hoàn chỉnh (duyệt thư mục qua
  `libs/services`, sidebar vị trí nhanh, toolbar hành động, danh sách file
  có định dạng kích thước/thời gian). Dùng bởi chế độ `--filedialog-chooser`
  của `BabyDraWM` và có thể mở từ shell.

### 3.4 Vẽ tùy biến (`drawing/`)

Một số chỉ báo không dựng bằng widget được như pin, biểu đồ CPU/RAM, biểu
tượng ethernet hay avatar tròn. Các hàm ở đây vẽ trực tiếp bằng cairo: bo
tròn, đặt chữ vừa khung, xén ảnh tròn/vuông, chọn màu theo app_id. `battery`
chọn màu theo mức sạc; `chart` vẽ biểu đồ chỉ số hệ thống của system monitor
trong topbar.

### 3.5 Icon (`icons/`)

Hệ thống icon gồm ba nguồn được hợp nhất ở một chỗ:

1. Icon ứng dụng thật: tra cứu theo cửa sổ, pid hoặc tên tiến trình
   (`app.rs`), resolve qua `.desktop` entry/GIcon, có cache tên tiến trình.
2. Theme icon của hệ thống (`theme.rs` qua `libs/services`).
3. Bộ SVG đóng gói của dự án trong `assets/dark` và `assets/light`, ghép
   cặp sáng/tối bằng `resolver/pairs.rs` và đổi tên bằng biển bí danh
   `icon_aliases.json` khi tên chuẩn của freedesktop không có trong bộ này.

`get_icon`/`set_image_from_icon` trên widget xử lý cả ba nguồn và tự đặt
icon dự phòng khi không tìm thấy. `assets/image.rs` còn cung cấp logo.png
nhúng cho nút khởi động/topbar.

## 4. Cách thức hoạt động

Crate không có vòng lặp riêng; widget được dựng trong luồng GTK của ứng
dụng sở hữu. Ba cơ chế đáng chú ý:

- Đổi theme/locale: `theme::engine` phát lại CSS khi đổi chế độ, còn
  `locale::watch_locale_change` nhận thông báo đổi ngôn ngữ từ `services`
  và gọi callback để bề mặt liên quan tự dựng lại.
- Popover/menu: hình học được tính từ rect thật của widget và màn hình
  tại thời điểm mở; khi cửa sổ đổi kích thước hoặc di chuyển, call site gọi
  lại hàm fitted thay vì tự đoán tọa độ.
- Animation trên widget dùng `libs/animation` facade; ui-kit không chứa
  engine animation riêng. Ví dụ dock/edge gesture nhận giá trị tiến độ đã
  tính từ bên ngoài và chỉ vẽ.

## 5. Phụ thuộc và liên hệ

- Nội bộ: `animation` (chuyển động mẫu cho một số component), `common`
  (hằng số hình học), `services` (theme, icon theme, i18n).
- Ngoài: `gtk4` + `gtk4-layer-shell` cho bề mặt, `gdk-pixbuf` cho ảnh,
  `cairo-rs` cho vẽ tùy biến, `chrono` cho định dạng thời gian hiển thị.
- Được dùng bởi `BabyDraDE` cho toàn bộ shell, bởi `BabyDraLogin` cho
  greeter, và bởi một số công cụ GTK của `BabyDraWM`.

## 6. Kiểm thử

Phần có thể kiểm thử không cần hiển thị tập trung ở hình học popover
(clamp/flip/fit rect), ghép cặp icon và layout dock/edge gesture. Các test
widget cần môi trường GTK. Chạy `cargo test -p ui-kit`.
