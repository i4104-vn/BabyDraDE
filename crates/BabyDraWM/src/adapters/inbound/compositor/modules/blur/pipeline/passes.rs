use super::super::config::BlurParams;
use super::{BlurCache, BlurPipeline};
use common::constants::MAX_BLUR_PASSES;
use glow::HasContext;

pub(crate) struct BlurPassTarget {
    pub(crate) texture: glow::Texture,
    pub(crate) framebuffer: glow::Framebuffer,
}

pub(crate) type GlRect = (i32, i32, i32, i32);

/// # Safety
/// Caller must ensure `gl` is current and owns `pipeline` and `cache` GL handles.
pub(crate) unsafe fn run_downsample(
    gl: &glow::Context,
    pipeline: &BlurPipeline,
    cache: &mut BlurCache,
    region_w: i32,
    region_h: i32,
    params: &BlurParams,
) {
    let passes = params.passes.clamp(1, MAX_BLUR_PASSES);
    let backdrop_scale = (1.0f32, 1.0f32);
    let target_scale = (
        region_w as f32 / pipeline.allocated_w as f32,
        region_h as f32 / pipeline.allocated_h as f32,
    );

    // SAFETY: Caller guarantees `gl` is current and `pipeline.vbo` has 2-float vertex data.
    unsafe {
        gl.disable(glow::BLEND);
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(pipeline.vbo));

        gl.use_program(Some(pipeline.downsample_prog.program));
        gl.active_texture(glow::TEXTURE0);
        gl.uniform_1_i32(Some(&pipeline.downsample_prog.u_texture), 0);
        gl.enable_vertex_attrib_array(pipeline.downsample_prog.a_position);
        gl.vertex_attrib_pointer_f32(
            pipeline.downsample_prog.a_position,
            2,
            glow::FLOAT,
            false,
            8,
            0,
        );

        let mut input_w = region_w;
        let mut input_h = region_h;
        let mut input_scale = backdrop_scale;

        for index in 0..passes {
            let divisor = 1_i32 << (index + 1);
            let target_width = (region_w / divisor).max(1);
            let target_height = (region_h / divisor).max(1);

            let is_final = passes == 1;

            let input_texture = if index == 0 {
                cache.backdrop
            } else {
                pipeline.pass_targets[index - 1].texture
            };
            let target_fbo = if is_final {
                cache.blurred_fbo
            } else {
                pipeline.pass_targets[index].framebuffer
            };

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(target_fbo));
            gl.viewport(0, 0, target_width, target_height);
            gl.bind_texture(glow::TEXTURE_2D, Some(input_texture));
            gl.uniform_2_f32(
                Some(&pipeline.downsample_prog.u_halfpixel),
                0.5 / input_w as f32,
                0.5 / input_h as f32,
            );
            gl.uniform_1_f32(
                Some(&pipeline.downsample_prog.u_offset),
                params.radius * (1.0 + index as f32 * 0.5),
            );
            gl.uniform_2_f32(
                Some(&pipeline.downsample_prog.u_scale_uv),
                input_scale.0,
                input_scale.1,
            );
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);

            input_w = (pipeline.allocated_w / (1_i32 << (index + 1))).max(1);
            input_h = (pipeline.allocated_h / (1_i32 << (index + 1))).max(1);
            input_scale = target_scale;
        }
        gl.disable_vertex_attrib_array(pipeline.downsample_prog.a_position);
    }
}

/// # Safety
/// Caller must ensure `gl` is current and owns `pipeline` and `cache` GL handles.
pub(crate) unsafe fn run_upsample(
    gl: &glow::Context,
    pipeline: &BlurPipeline,
    cache: &mut BlurCache,
    region_w: i32,
    region_h: i32,
    params: &BlurParams,
) {
    let passes = params.passes.clamp(1, MAX_BLUR_PASSES);
    let target_scale = (
        region_w as f32 / pipeline.allocated_w as f32,
        region_h as f32 / pipeline.allocated_h as f32,
    );

    // SAFETY: Caller guarantees `gl` is current and `pipeline.vbo` has 2-float vertex data.
    unsafe {
        gl.use_program(Some(pipeline.upsample_prog.program));
        gl.uniform_1_i32(Some(&pipeline.upsample_prog.u_texture), 0);
        for index in (0..passes.saturating_sub(1)).rev() {
            let is_final = index == 0;

            let (source, target_fbo) = if is_final {
                (pipeline.pass_targets[index + 1].texture, cache.blurred_fbo)
            } else {
                (
                    pipeline.pass_targets[index + 1].texture,
                    pipeline.pass_targets[index].framebuffer,
                )
            };

            let divisor = 1_i32 << (index + 1);
            let target_width = (region_w / divisor).max(1);
            let target_height = (region_h / divisor).max(1);
            let input_divisor = 1_i32 << (index + 2);
            let input_width = (pipeline.allocated_w / input_divisor).max(1);
            let input_height = (pipeline.allocated_h / input_divisor).max(1);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(target_fbo));
            gl.viewport(0, 0, target_width, target_height);
            gl.bind_texture(glow::TEXTURE_2D, Some(source));
            gl.uniform_2_f32(
                Some(&pipeline.upsample_prog.u_halfpixel),
                0.5 / input_width as f32,
                0.5 / input_height as f32,
            );
            gl.uniform_1_f32(
                Some(&pipeline.upsample_prog.u_offset),
                params.radius * (1.0 + index as f32 * 0.5),
            );
            gl.uniform_2_f32(
                Some(&pipeline.upsample_prog.u_scale_uv),
                target_scale.0,
                target_scale.1,
            );

            gl.enable_vertex_attrib_array(pipeline.upsample_prog.a_position);
            gl.vertex_attrib_pointer_f32(
                pipeline.upsample_prog.a_position,
                2,
                glow::FLOAT,
                false,
                8,
                0,
            );
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            gl.disable_vertex_attrib_array(pipeline.upsample_prog.a_position);
        }
    }
}
