pub struct ZoneRow;

impl Render for ZoneRow {
    fn render(&self) {}
}

pub fn build_zone_row() -> ZoneRow {
    ZoneRow
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn zone_row_ui_png_preview() {}

    fn zone_row_ui_mp4_preview() {}
}
