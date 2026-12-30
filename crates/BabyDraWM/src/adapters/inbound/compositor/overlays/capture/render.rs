use super::save::save_and_launch_editor;
use services::screenshot::get_screenshot_path;
use services::theme::DesktopTheme;
use smithay::{
    backend::{
        allocator::Fourcc,
        egl::get_proc_address,
        renderer::{
            damage::OutputDamageTracker,
            element::RenderElement,
            gles::{ffi::Gles2, GlesRenderbuffer},
            glow::GlowRenderer,
            Bind, Offscreen,
        },
    },
    output::Output,
    utils::Size,
};
use std::path::PathBuf;

fn read_framebuffer_rgba(renderer: &mut GlowRenderer, width: i32, height: i32) -> Option<Vec<u8>> {
    // SAFETY: `renderer` owns a valid EGL context used on the compositor render thread.
    if let Err(e) = unsafe { renderer.egl_context().make_current() } {
        tracing::warn!("[screenshot] make_current failed: {:?}", e);
        return None;
    }
    // SAFETY: the EGL context is current on this thread, so symbol lookup resolves GL fns.
    let gl = Gles2::load_with(|symbol| unsafe { get_proc_address(symbol) });

    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    // SAFETY: EGL context is current and `rgba` has exact capacity `width * height * 4` bytes.
    unsafe {
        gl.ReadBuffer(smithay::backend::renderer::gles::ffi::COLOR_ATTACHMENT0);
        gl.ReadPixels(
            0,
            0,
            width,
            height,
            smithay::backend::renderer::gles::ffi::RGBA,
            smithay::backend::renderer::gles::ffi::UNSIGNED_BYTE,
            rgba.as_mut_ptr() as *mut _,
        );
    }
    tracing::debug!("[screenshot] ReadPixels done");
    Some(rgba)
}

pub(crate) fn capture_screen<E>(
    renderer: &mut GlowRenderer,
    elements: &[E],
    output: &Output,
) -> Option<PathBuf>
where
    E: RenderElement<GlowRenderer>,
{
    tracing::info!("[screenshot] capturing screen");

    let mode = output.current_mode()?;
    let transform = output.current_transform();

    let raw = mode.size;
    tracing::debug!(
        "[screenshot] raw mode size {:?}, transform {:?}",
        raw,
        transform
    );
    let buffer_size = Size::<i32, smithay::utils::Buffer>::from((raw.w, raw.h));

    let mut target: GlesRenderbuffer = match renderer.create_buffer(Fourcc::Argb8888, buffer_size) {
        Ok(target) => target,
        Err(e) => {
            tracing::warn!("[screenshot] create_buffer failed: {}", e);
            return None;
        }
    };
    let mut framebuffer = match renderer.bind(&mut target) {
        Ok(fb) => fb,
        Err(e) => {
            tracing::warn!("[screenshot] bind offscreen target failed: {}", e);
            return None;
        }
    };
    let clear_color = DesktopTheme::default().background_color;
    if let Err(e) = OutputDamageTracker::from_output(output).render_output(
        renderer,
        &mut framebuffer,
        0,
        elements,
        clear_color,
    ) {
        tracing::warn!("[screenshot] render_output failed: {}", e);
        return None;
    }

    let rgba = read_framebuffer_rgba(renderer, raw.w, raw.h)?;
    let (width, height) = (raw.w as usize, raw.h as usize);

    let save_path = get_screenshot_path();
    let worker_path = save_path.clone();
    let result = common::threading::spawn_named("babydra-screenshot-save", move || {
        save_and_launch_editor(&worker_path, rgba, width, height, transform);
    });

    if let Err(e) = result {
        tracing::warn!("[screenshot] cannot spawn save thread: {}", e);
        return None;
    }

    Some(save_path)
}
