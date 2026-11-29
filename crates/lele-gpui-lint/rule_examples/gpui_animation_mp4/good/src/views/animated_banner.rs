use atomic_delegate_macros::atomic_delegates;

pub struct AnimatedBanner {
    duration: u32,
}

#[atomic_delegates]
impl RenderOnce for AnimatedBanner {
    fn render(self) {}
}

pub fn build_banner() -> AnimatedBanner {
    AnimatedBanner { duration: 1 }
}

#[cfg(test)]
mod tests {
    #[test]
    fn animated_banner_ui_png_preview() {}

    #[test]
    fn animated_banner_ui_mp4_preview() {}
}
