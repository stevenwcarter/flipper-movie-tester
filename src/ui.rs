use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::Color,
    widgets::{Block, BorderType, Widget},
};

use crate::app::App;

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Draw border block
        let block = Block::bordered()
            .title("flipper-movie-tester")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        // block.render(area, buf);

        let inner = block.inner(area);

        // If too small, nothing to render
        if inner.width == 0 || inner.height == 0 {
            return;
        }

        // Render the 128x64 framebuffer using half-blocks
        render_framebuffer(&self.image_data, inner, buf);
    }
}

/// Converts a 128x64 framebuffer (1024 bytes, 1 bit = 1 pixel)
/// into terminal half-block characters.
///
/// `data` must be exactly 1024 bytes long.
/// `area` is where the framebuffer will be drawn.
/// Crops automatically if terminal area is smaller.
fn render_framebuffer(data: &[u8], area: Rect, buf: &mut Buffer) {
    assert_eq!(data.len(), 1024);

    let fb_width = 128;
    let fb_height = 64;

    // One terminal row encodes *two* framebuffer rows
    let max_visible_rows = (area.height as usize).min(fb_height / 2);

    for term_row in 0..max_visible_rows {
        let top_y = term_row * 2;
        let bottom_y = top_y + 1;

        // Crop horizontally to terminal width
        let max_visible_cols = (area.width as usize).min(fb_width);

        for x in 0..max_visible_cols {
            let top = get_pixel(data, x, top_y);
            let bottom = get_pixel(data, x, bottom_y);

            let ch = half_block_char(top, bottom);

            let cell = buf.get_mut(area.x + x as u16, area.y + term_row as u16);
            cell.set_char(ch);
            cell.set_fg(Color::White);
            cell.set_bg(Color::Black);
        }
    }
}

/// Get 1-bit pixel from 128x64 framebuffer.
/// Returns true = white/on, false = black/off.
fn get_pixel(data: &[u8], x: usize, y: usize) -> bool {
    // Byte index: 128 pixels per row, 1 bit per pixel → 16 bytes per row
    let byte_index = y * 16 + (x >> 3);
    let bit = 7 - (x & 7);
    let byte = data[byte_index];
    ((byte >> bit) & 1) != 0
}

/// Converts top/bottom pixel into a half-block Unicode char.
fn half_block_char(top: bool, bottom: bool) -> char {
    match (top, bottom) {
        (true, true) => ' ',
        (false, false) => '█',
        (false, true) => '▀',
        (true, false) => '▄',
    }
}
