use super::*;
#[test]
fn latest_frame_mode_is_selected_only_when_supported() {
    use wgpu::PresentMode::*;
    assert_eq!(present_mode(&[Fifo, Immediate, Mailbox]), Mailbox);
    assert_eq!(present_mode(&[Fifo, Immediate]), Fifo);
    assert_eq!(present_mode(&[Fifo]), Fifo);
}

#[test]
fn translucent_frames_get_a_surface_that_blends() {
    use wgpu::CompositeAlphaMode::*;
    assert_eq!(
        composite_alpha_mode(&[Opaque, PreMultiplied]),
        PreMultiplied
    );
    assert_eq!(composite_alpha_mode(&[Opaque]), Opaque);
    // What wgpu's Metal backend offers.
    assert_eq!(
        composite_alpha_mode(&[Opaque, PostMultiplied]),
        if cfg!(target_os = "macos") {
            PostMultiplied
        } else {
            Opaque
        }
    );
}
