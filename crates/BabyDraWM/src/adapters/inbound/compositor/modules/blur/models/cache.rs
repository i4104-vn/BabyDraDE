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
    pub(crate) unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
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

    pub(crate) unsafe fn release(&mut self, gl: &glow::Context) {
        unsafe {
            gl.delete_texture(self.backdrop);
            gl.delete_texture(self.blurred);
            gl.delete_framebuffer(self.blurred_fbo);
        }
        self.bytes = 0;
        self.size = (0, 0);
        self.failed_size = None;
    }

    pub(crate) unsafe fn resize(&mut self, gl: &glow::Context, width: i32, height: i32) -> bool {
        let width = width.max(1);
        let height = height.max(1);
        if self.size == (width, height) {
            return true;
        }
        if self.failed_size == Some((width, height)) {
            return false;
        }

        let max_texture_size = unsafe { gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) }.max(0);
        if max_texture_size > 0 && (width > max_texture_size || height > max_texture_size) {
            self.size = (0, 0);
            self.bytes = 0;
            self.failed_size = Some((width, height));
            return false;
        }

        let result_width = (width / 2).max(1);
        let result_height = (height / 2).max(1);
        let complete = unsafe {
            let previous_framebuffer =
                std::num::NonZeroU32::new(gl.get_parameter_i32(glow::FRAMEBUFFER_BINDING) as u32)
                    .map(glow::NativeFramebuffer);

            gl.bind_texture(glow::TEXTURE_2D, Some(self.backdrop));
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

            gl.bind_texture(glow::TEXTURE_2D, Some(self.blurred));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA as i32,
                result_width,
                result_height,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
            setup_tex_params(gl);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.blurred_fbo));
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(self.blurred),
                0,
            );
            let complete =
                gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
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
