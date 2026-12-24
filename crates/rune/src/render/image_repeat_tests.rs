use super::*;

#[test]
fn gpu_tinted_repeat_matches_mirror_for_symmetric_mask_at_fractional_periods() {
    use crate::{Color, PixelsWrap};
    let _lock = image_lock();
    #[cfg(all(target_os = "macos", feature = "metal-wgsl-compiler"))]
    crate::gpu::register_wgsl_compiler();
    let Some(gpu) = Gpu::test_headless() else { return };
    let mut rgba = vec![0; 48 * 48 * 4];
    for y in 22..26 {
        for x in 22..26 {
            let a = (255. * (2.5 - (x as f32 - 23.5).hypot(y as f32 - 23.5)).clamp(0., 1.)) as u8;
            rgba[(y * 48 + x) * 4..][..4].copy_from_slice(&[255, 255, 255, a]);
        }
    }
    let px = Pixels::from_rgba(48, 48, rgba);
    type State = (Pixels, PixelsWrap, f32, [f32; 2]);
    fn view(s: &State, _: &mut Cx<State>) -> El {
        el().size(160., 128.).pixels_wrap(&s.0, [s.3[0], s.3[1], s.2, s.2], s.1)
            .pixels_tint(Color::srgb(0x607382).alpha(0.6))
    }
    for (srgb, format) in [(true, rune_gpu::TextureFormat::Bgra8Unorm),
                           (false, crate::render::OFFSCREEN_FORMAT_LINEAR)] {
        let render = |wrap, pitch, phase| {
            let mut rt = Runtime::new((px.clone(), wrap, pitch, phase), view, (160., 128.), Env::new(true, 2.));
            rt.set_srgb_blend(srgb);
            rt.frame(0.);
            let mut renderer = renderer_for(&gpu, format);
            renderer.set_srgb_blend(srgb);
            renderer.prepare(&gpu.device, &gpu.queue, &mut rt.text.atlas, &rt.instances, (320, 256));
            renderer.upload_images(&gpu.device, &gpu.queue, &mut rt.images);
            let target = Offscreen::with_format(&gpu.device, 320, 256, format);
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            renderer.draw(&mut enc, &target.view, [0., 0., 0., 1.]);
            target.copy(&mut enc);
            renderer.submit(&gpu.queue, enc);
            target.read(&gpu.device)
        };
        for pitch in [16.97, 19.3, 24., 29.625, 33.93] {
            for phase in [[0., 0.], [-23.875, 11.125], [13.25, -6.375]] {
                let repeated = render(PixelsWrap::Repeat, pitch, phase);
                let mirror = render(PixelsWrap::Mirror, pitch, phase);
                assert!(mirror.chunks_exact(4).any(|p| p[..3] != [0; 3]));
                let max_delta = repeated.iter().zip(&mirror).map(|(a, b)| a.abs_diff(*b)).max();
                assert_eq!(max_delta, Some(0), "srgb={srgb} pitch={pitch} {phase:?}");
            }
        }
    }
}
