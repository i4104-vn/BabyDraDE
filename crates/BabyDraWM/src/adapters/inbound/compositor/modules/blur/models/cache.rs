use super::super::shaders::setup_tex_params;
use glow::HasContext;
use smithay::utils::{Physical, Rectangle};

pub(crate) struct BlurCache {
    pub(crate) backdrop: glow::Texture,
    pub(crate) blurred: glow::Texture,
    pub(crate) blurred_fbo: glow::Framebuffer,
    pub(crate) size: (i32, i32),
    pub(crate) region: Rectangle<i32, Physical>,
    pub(crate) failed_size: Option<(i32, i32)>,
    pub(crate) last_used: u64,
    pub(crate) bytes: usize,
}

impl BlurCache {
    /// # Safety
    /// Caller must ensure `gl` is a current, valid OpenGL context.
    pub(crate) unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        // SAFETY: Caller guarantees `gl` is a current, valid OpenGL context.
        unsafe {
            let backdrop = gl
                .create_texture()
                .map_err(|err| format!("failed to create the blur backdrop texture: {err}"))?;
            let blurred = match gl.create_texture() {
                Ok(texture) => texture,
                Err(err) => {
                    gl.delete_texture(backdrop);
                    return Err(format!("failed to create the blur result texture: {err}"));
                }
            };
            let blurred_fbo = match gl.create_framebuffer() {
                Ok(framebuffer) => framebuffer,
                Err(err) => {
                    gl.delete_texture(backdrop);
                    gl.delete_texture(blurred);
                    return Err(format!(
                        "failed to create the blur result framebuffer: {err}"
                    ));
                }
            };

            Ok(Self {
                backdrop,
                blurred,
                blurred_fbo,
                size: (0, 0),
                region: Rectangle::from_size((0, 0).into()),
                failed_size: None,
                last_used: 0,
                bytes: 0,
            })
        }
    }

    /// # Safety
    /// Caller must ensure `gl` is current and the handles in `self` belong to it.
    pub(crate) unsafe fn release(&mut self, gl: &glow::Context) {
        // SAFETY: Caller guarantees `gl` is current and owns the texture and FBO handles.
        unsafe {
            gl.delete_texture(self.backdrop);
            gl.delete_texture(self.blurred);
            gl.delete_framebuffer(self.blurred_fbo);
        }
        self.bytes = 0;
        self.size = (0, 0);
        self.failed_size = None;
    }

    /// # Safety
    /// Caller must ensure `gl` is current and the handles in `self` belong to it.
    pub(crate) unsafe fn resize(&mut self, gl: &glow::Context, width: i32, height: i32) -> bool {
        let width = width.max(1);
        let height = height.max(1);
        if self.size == (width, height) {
            return true;
        }
        if self.failed_size == Some((width, height)) {
            return false;
        }

        // SAFETY: `gl` is current on this thread.
        let max_texture_size = unsafe { gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) }.max(0);
        if max_texture_size > 0 && (width > max_texture_size || height > max_texture_size) {
            self.size = (0, 0);
            self.bytes = 0;
            self.failed_size = Some((width, height));
            return false;
        }

        let (result_width, result_height) = pass_dimensions(width, height, 2);
        // SAFETY: `gl` is current and dimensions are clamped to `<= max_texture_size`.
        let complete = unsafe {
            let previous_framebuffer =
                std::num::NonZeroU32::new(gl.get_parameter_i32(glow::FRAMEBUFFER_BINDING) as u32)
                    .map(glow::NativeFramebuffer);

            alloc_rgba_texture(gl, self.backdrop, width, height);
            alloc_rgba_texture(gl, self.blurred, result_width, result_height);
            let complete = attach_texture_to_fbo(gl, self.blurred_fbo, self.blurred);
            gl.bind_framebuffer(glow::FRAMEBUFFER, previous_framebuffer);
            gl.bind_texture(glow::TEXTURE_2D, None);
            complete
        };

        self.size = (0, 0);
        self.bytes = width as usize * height as usize * 4
            + result_width as usize * result_height as usize * 4;
        if !complete {
            self.failed_size = Some((width, height));
            return false;
        }

        self.failed_size = None;
        self.size = (width, height);
        true
    }
}

/// # Safety
/// Caller must ensure `gl` is current and `texture` belongs to `gl`.
pub(crate) unsafe fn alloc_rgba_texture(
    gl: &glow::Context,
    texture: glow::Texture,
    width: i32,
    height: i32,
) {
    // SAFETY: Caller guarantees `gl` and `texture` are valid; `Slice(None)` allocates uninit data.
    unsafe {
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA as i32,
            width,
            height,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(None),
        );
        setup_tex_params(gl);
    }
}

/// # Safety
/// Caller must ensure `gl` is current and `framebuffer`/`texture` belong to `gl`.
pub(crate) unsafe fn attach_texture_to_fbo(
    gl: &glow::Context,
    framebuffer: glow::Framebuffer,
    texture: glow::Texture,
) -> bool {
    // SAFETY: Caller guarantees `gl` is current and both handles belong to `gl`.
    unsafe {
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(framebuffer));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(texture),
            0,
        );
        gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE
    }
}

pub(crate) fn pass_dimensions(width: i32, height: i32, divisor: i32) -> (i32, i32) {
    ((width / divisor).max(1), (height / divisor).max(1))
}
