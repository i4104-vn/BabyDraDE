use super::super::config::BlurParams;
use super::passes::{run_downsample, run_upsample, GlRect};
use super::{BlurCache, BlurPipeline};
use glow::HasContext;

/// # Safety
/// Caller must ensure `gl` is current and `pipeline`/`cache` objects belong to it.
pub(crate) unsafe fn run_blur(
    gl: &glow::Context,
    pipeline: &BlurPipeline,
    region_w: i32,
    region_h: i32,
    params: &BlurParams,
    cache: &mut BlurCache,
) {
    // SAFETY: Caller guarantees `gl` is current and `pipeline`/`cache` belong to it.
    unsafe {
        run_downsample(gl, pipeline, cache, region_w, region_h, params);
        run_upsample(gl, pipeline, cache, region_w, region_h, params);
    }
}

/// # Safety
/// Caller must ensure `gl` is current and `pipeline`/`cache`/`saved_fbo` belong to it.
pub(crate) unsafe fn run_composite(
    gl: &glow::Context,
    pipeline: &BlurPipeline,
    saved_fbo: Option<glow::NativeFramebuffer>,
    region: GlRect,
    corner_radius: f32,
    params: &BlurParams,
    cache: &BlurCache,
) {
    let (x0, y0, region_w, region_h) = region;

    // SAFETY: Caller guarantees `gl` is current and all GL handles belong to `gl`.
    unsafe {
        gl.bind_framebuffer(glow::FRAMEBUFFER, saved_fbo);
        gl.viewport(x0, y0, region_w, region_h);

        gl.enable(glow::SCISSOR_TEST);
        gl.scissor(x0, y0, region_w, region_h);

        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);

        gl.use_program(Some(pipeline.composite_prog.program));
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(cache.blurred));
        gl.uniform_1_i32(Some(&pipeline.composite_prog.u_texture), 0);
        gl.uniform_2_f32(
            Some(&pipeline.composite_prog.u_rect_size),
            region_w as f32,
            region_h as f32,
        );
        gl.uniform_1_f32(Some(&pipeline.composite_prog.u_radius), corner_radius);
        gl.uniform_1_f32(Some(&pipeline.composite_prog.u_opacity), 1.0);
        gl.uniform_4_f32(
            Some(&pipeline.composite_prog.u_tint),
            params.tint[0],
            params.tint[1],
            params.tint[2],
            params.tint[3],
        );
        gl.uniform_1_f32(Some(&pipeline.composite_prog.u_noise), params.noise);
        gl.uniform_1_f32(
            Some(&pipeline.composite_prog.u_brightness),
            params.brightness,
        );
        gl.uniform_1_f32(Some(&pipeline.composite_prog.u_contrast), params.contrast);
        gl.uniform_2_f32(Some(&pipeline.composite_prog.u_scale_uv), 1.0, 1.0);

        gl.enable_vertex_attrib_array(pipeline.composite_prog.a_position);
        gl.vertex_attrib_pointer_f32(
            pipeline.composite_prog.a_position,
            2,
            glow::FLOAT,
            false,
            8,
            0,
        );
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        gl.disable_vertex_attrib_array(pipeline.composite_prog.a_position);
    }
}
