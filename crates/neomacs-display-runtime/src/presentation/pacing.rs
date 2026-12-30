//! Keep obsolete frames out of the interactive presentation queue.
//! The frame coordinator still paces work; mailbox replaces pending images
//! instead of making the newest input wait behind them. FIFO is universal.
pub(crate) const MAXIMUM_FRAME_LATENCY: u32 = 1;

pub(crate) fn present_mode(supported: &[wgpu::PresentMode]) -> wgpu::PresentMode {
    if supported.contains(&wgpu::PresentMode::Mailbox) {
        wgpu::PresentMode::Mailbox
    } else {
        wgpu::PresentMode::Fifo
    }
}

/// The mode that lets a translucent frame show what is behind its window.
///
/// The renderer writes premultiplied pixels. wgpu's Metal surface offers only
/// `Opaque` and `PostMultiplied`, and the latter does nothing but clear
/// `CAMetalLayer.opaque`: Core Animation then composites the layer as
/// premultiplied. Elsewhere `PostMultiplied` means what it says and would be
/// wrong for these pixels.
pub(crate) fn composite_alpha_mode(
    supported: &[wgpu::CompositeAlphaMode],
) -> wgpu::CompositeAlphaMode {
    use wgpu::CompositeAlphaMode::{PostMultiplied, PreMultiplied};
    if supported.contains(&PreMultiplied) {
        PreMultiplied
    } else if cfg!(target_os = "macos") && supported.contains(&PostMultiplied) {
        PostMultiplied
    } else {
        supported[0]
    }
}

#[cfg(test)]
#[path = "tests/pacing_test.rs"]
mod tests;
