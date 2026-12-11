# Built-in shell icons — Microsoft Fluent System Icons

103 of the 104 monochrome shell glyphs in `assets/dark` and `assets/light`
were converted from [microsoft/fluentui-system-icons](https://github.com/microsoft/fluentui-system-icons)
(MIT). The remaining stem, `logo`, keeps the original BabyDraDE artwork.

Conversion: upstream 24x24 SVG glyphs (20_regular for `terminal`, which has
no 24px variant) with the monochrome `#212121` fill recoloured to `#ffffff`
(dark) / `#1c1c1e` (light), normalised to `width="24" height="24"`, matching
the recolour step in `get_icon_colored`. Media glyphs (`play`, `pause`,
`next`, `previous`, `stop`) use the `filled` style so they stay legible at
14-18px. `wifi` and the strength levels `wifi-1`/`wifi-2`/`wifi-3` use upstream
`wifi_3` (1 arc), `wifi_2` (2 arcs) and `wifi_1` (3 arcs) — Fluent numbers
these by arc count in reverse strength order. Upstream `wifi_4` currently
ships only the centre dot in every size/style, so the 3-arc glyph backs both
`wifi-3` and the generic `wifi` stem. Volume levels are `speaker_0`
(`volume-low`), `speaker_1` (`volume-medium`) and `speaker_2` (`volume`). Icon stems keep their existing names, so `resolver/pairs.rs`
and `icon_aliases.json` needed no changes (one alias was added:
`user-desktop` -> `folder-desktop`).

| BabyDraDE stem | Fluent source |
|---|---|
| `activity` | `ic_fluent_pulse_24_regular` |
| `airplane` | `ic_fluent_airplane_24_regular` |
| `archive` | `ic_fluent_archive_24_regular` |
| `arrow` | `ic_fluent_arrow_up_right_24_regular` |
| `back` | `ic_fluent_arrow_left_24_regular` |
| `battery` | `ic_fluent_battery_3_24_regular` |
| `bell` | `ic_fluent_alert_24_regular` |
| `bell-off` | `ic_fluent_alert_off_24_regular` |
| `bluetooth` | `ic_fluent_bluetooth_24_regular` |
| `blur` | `ic_fluent_blur_24_regular` |
| `brightness` | `ic_fluent_brightness_high_24_regular` |
| `brightness-low` | `ic_fluent_brightness_low_24_regular` |
| `brightness-medium` | `ic_fluent_weather_sunny_24_regular` |
| `broom` | `ic_fluent_broom_24_regular` |
| `caffeine` | `ic_fluent_drink_coffee_24_regular` |
| `calendar` | `ic_fluent_calendar_24_regular` |
| `camera` | `ic_fluent_camera_24_regular` |
| `check` | `ic_fluent_checkmark_24_regular` |
| `clock` | `ic_fluent_clock_24_regular` |
| `close` | `ic_fluent_dismiss_24_regular` |
| `command` | `ic_fluent_key_command_24_regular` |
| `copy` | `ic_fluent_copy_24_regular` |
| `cut` | `ic_fluent_cut_24_regular` |
| `dark-mode` | `ic_fluent_dark_theme_24_regular` |
| `display` | `ic_fluent_desktop_24_regular` |
| `down` | `ic_fluent_arrow_down_24_regular` |
| `download` | `ic_fluent_arrow_download_24_regular` |
| `drive-harddisk` | `ic_fluent_hard_drive_24_regular` |
| `edit` | `ic_fluent_edit_24_regular` |
| `ellipse` | `ic_fluent_circle_24_regular` |
| `eraser` | `ic_fluent_eraser_24_regular` |
| `ethernet` | `ic_fluent_plug_connected_24_regular` |
| `expand` | `ic_fluent_full_screen_maximize_24_regular` |
| `external-link` | `ic_fluent_open_24_regular` |
| `eye` | `ic_fluent_eye_24_regular` |
| `eye-off` | `ic_fluent_eye_off_24_regular` |
| `folder` | `ic_fluent_folder_24_regular` |
| `folder-desktop` | `ic_fluent_desktop_24_regular` |
| `folder-documents` | `ic_fluent_document_24_regular` |
| `folder-download` | `ic_fluent_arrow_download_24_regular` |
| `folder-music` | `ic_fluent_music_note_2_24_regular` |
| `folder-new` | `ic_fluent_folder_add_24_regular` |
| `folder-pictures` | `ic_fluent_image_24_regular` |
| `folder-videos` | `ic_fluent_video_clip_24_regular` |
| `forward` | `ic_fluent_arrow_right_24_regular` |
| `gsconnect` | `ic_fluent_phone_link_setup_24_regular` |
| `heart` | `ic_fluent_heart_24_regular` |
| `info` | `ic_fluent_info_24_regular` |
| `keyboard` | `ic_fluent_keyboard_24_regular` |
| `line` | `ic_fluent_line_horizontal_1_24_regular` |
| `link` | `ic_fluent_link_24_regular` |
| `location` | `ic_fluent_location_24_regular` |
| `lock` | `ic_fluent_lock_closed_24_regular` |
| `logout` | `ic_fluent_sign_out_24_regular` |
| `mail` | `ic_fluent_mail_24_regular` |
| `microphone` | `ic_fluent_mic_24_regular` |
| `minus` | `ic_fluent_subtract_24_regular` |
| `music` | `ic_fluent_music_note_2_24_regular` |
| `next` | `ic_fluent_next_24_filled` |
| `night-light` | `ic_fluent_weather_moon_24_regular` |
| `paste` | `ic_fluent_clipboard_paste_24_regular` |
| `pause` | `ic_fluent_pause_24_filled` |
| `performance` | `ic_fluent_gauge_24_regular` |
| `play` | `ic_fluent_play_24_filled` |
| `plus` | `ic_fluent_add_24_regular` |
| `power` | `ic_fluent_power_24_regular` |
| `previous` | `ic_fluent_previous_24_filled` |
| `privacy` | `ic_fluent_lock_shield_24_regular` |
| `rect` | `ic_fluent_rectangle_landscape_24_regular` |
| `refresh` | `ic_fluent_arrow_sync_24_regular` |
| `rename` | `ic_fluent_rename_24_regular` |
| `restart` | `ic_fluent_arrow_clockwise_24_regular` |
| `search` | `ic_fluent_search_24_regular` |
| `server` | `ic_fluent_server_24_regular` |
| `settings` | `ic_fluent_settings_24_regular` |
| `shield` | `ic_fluent_shield_24_regular` |
| `sidebar` | `ic_fluent_panel_left_24_regular` |
| `sleep` | `ic_fluent_sleep_24_regular` |
| `star` | `ic_fluent_star_24_regular` |
| `stop` | `ic_fluent_stop_24_filled` |
| `terminal` | `ic_fluent_window_console_20_regular` |
| `text` | `ic_fluent_document_text_24_regular` |
| `trash` | `ic_fluent_delete_24_regular` |
| `unlock` | `ic_fluent_lock_open_24_regular` |
| `up` | `ic_fluent_arrow_up_24_regular` |
| `user` | `ic_fluent_person_24_regular` |
| `user-home` | `ic_fluent_home_24_regular` |
| `user-trash` | `ic_fluent_delete_24_regular` |
| `view-grid` | `ic_fluent_apps_24_regular` |
| `view-list` | `ic_fluent_list_24_regular` |
| `volume` | `ic_fluent_speaker_2_24_regular` |
| `volume-low` | `ic_fluent_speaker_0_24_regular` |
| `volume-medium` | `ic_fluent_speaker_1_24_regular` |
| `volume-mute` | `ic_fluent_speaker_mute_24_regular` |
| `webcam` | `ic_fluent_video_24_regular` |
| `wifi` | `ic_fluent_wifi_1_24_regular` |
| `wifi-1` | `ic_fluent_wifi_3_24_regular` |
| `wifi-2` | `ic_fluent_wifi_2_24_regular` |
| `wifi-3` | `ic_fluent_wifi_1_24_regular` |
| `wifi-off` | `ic_fluent_wifi_off_24_regular` |
| `zoom-fit` | `ic_fluent_zoom_fit_24_regular` |
| `zoom-in` | `ic_fluent_zoom_in_24_regular` |
| `zoom-out` | `ic_fluent_zoom_out_24_regular` |

## License

MIT License

Copyright (c) 2020 Microsoft Corporation

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, OR TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
