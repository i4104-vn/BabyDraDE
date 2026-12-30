use gtk4::gdk;
use gtk4::gdk_pixbuf::Pixbuf;
use gtk4::glib;
use gtk4::prelude::*;

pub(super) fn pixbuf_to_rgba(pixbuf: &Pixbuf) -> Option<(Vec<u8>, i32, i32)> {
    let rgba_pixbuf = if pixbuf.has_alpha() && pixbuf.n_channels() == 4 {
        pixbuf.clone()
    } else {
        pixbuf.add_alpha(false, 0, 0, 0).ok()?
    };
    let width = rgba_pixbuf.width();
    let height = rgba_pixbuf.height();
    let rowstride = rgba_pixbuf.rowstride() as usize;
    let tight_stride = (width as usize) * 4;
    let raw = rgba_pixbuf.read_pixel_bytes();
    let src = raw.as_ref();

    if rowstride == tight_stride {
        return Some((src.to_vec(), width, height));
    }

    let mut tight = Vec::with_capacity(tight_stride * height as usize);
    for y in 0..height as usize {
        let start = y * rowstride;
        let end = start + tight_stride;
        if end > src.len() {
            return None;
        }
        tight.extend_from_slice(&src[start..end]);
    }
    Some((tight, width, height))
}

pub(super) fn rgba_to_texture(rgba: Vec<u8>, width: i32, height: i32) -> gdk::Texture {
    let stride = (width as usize) * 4;
    let bytes = glib::Bytes::from_owned(rgba);
    gdk::MemoryTexture::new(width, height, gdk::MemoryFormat::R8g8b8a8, &bytes, stride).upcast()
}

pub(super) fn box_blur_rgba(buf: &mut [u8], width: usize, height: usize, radius: usize) {
    if width == 0 || height == 0 || radius == 0 || buf.len() < width * height * 4 {
        return;
    }

    let mut temp = vec![0u8; buf.len()];
    let window = (radius * 2 + 1) as u32;

    for y in 0..height {
        let row_offset = y * width * 4;
        let mut r_sum: u32 = 0;
        let mut g_sum: u32 = 0;
        let mut b_sum: u32 = 0;
        let mut a_sum: u32 = 0;

        for dx in -(radius as isize)..=(radius as isize) {
            let x = dx.clamp(0, width as isize - 1) as usize;
            let idx = row_offset + x * 4;
            r_sum += u32::from(buf[idx]);
            g_sum += u32::from(buf[idx + 1]);
            b_sum += u32::from(buf[idx + 2]);
            a_sum += u32::from(buf[idx + 3]);
        }

        for x in 0..width {
            let out = row_offset + x * 4;
            temp[out] = (r_sum / window) as u8;
            temp[out + 1] = (g_sum / window) as u8;
            temp[out + 2] = (b_sum / window) as u8;
            temp[out + 3] = (a_sum / window) as u8;

            let left_x = (x as isize - radius as isize).clamp(0, width as isize - 1) as usize;
            let right_x = (x as isize + radius as isize + 1).clamp(0, width as isize - 1) as usize;
            let left_idx = row_offset + left_x * 4;
            let right_idx = row_offset + right_x * 4;

            r_sum = r_sum + u32::from(buf[right_idx]) - u32::from(buf[left_idx]);
            g_sum = g_sum + u32::from(buf[right_idx + 1]) - u32::from(buf[left_idx + 1]);
            b_sum = b_sum + u32::from(buf[right_idx + 2]) - u32::from(buf[left_idx + 2]);
            a_sum = a_sum + u32::from(buf[right_idx + 3]) - u32::from(buf[left_idx + 3]);
        }
    }

    for x in 0..width {
        let mut r_sum: u32 = 0;
        let mut g_sum: u32 = 0;
        let mut b_sum: u32 = 0;
        let mut a_sum: u32 = 0;

        for dy in -(radius as isize)..=(radius as isize) {
            let y = dy.clamp(0, height as isize - 1) as usize;
            let idx = (y * width + x) * 4;
            r_sum += u32::from(temp[idx]);
            g_sum += u32::from(temp[idx + 1]);
            b_sum += u32::from(temp[idx + 2]);
            a_sum += u32::from(temp[idx + 3]);
        }

        for y in 0..height {
            let out = (y * width + x) * 4;
            buf[out] = (r_sum / window) as u8;
            buf[out + 1] = (g_sum / window) as u8;
            buf[out + 2] = (b_sum / window) as u8;
            buf[out + 3] = (a_sum / window) as u8;

            let top_y = (y as isize - radius as isize).clamp(0, height as isize - 1) as usize;
            let bot_y = (y as isize + radius as isize + 1).clamp(0, height as isize - 1) as usize;
            let top_idx = (top_y * width + x) * 4;
            let bot_idx = (bot_y * width + x) * 4;

            r_sum = r_sum + u32::from(temp[bot_idx]) - u32::from(temp[top_idx]);
            g_sum = g_sum + u32::from(temp[bot_idx + 1]) - u32::from(temp[top_idx + 1]);
            b_sum = b_sum + u32::from(temp[bot_idx + 2]) - u32::from(temp[top_idx + 2]);
            a_sum = a_sum + u32::from(temp[bot_idx + 3]) - u32::from(temp[top_idx + 3]);
        }
    }
}
