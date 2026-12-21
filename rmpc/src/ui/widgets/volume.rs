use ratatui::{
    prelude::Alignment,
    style::Style,
    widgets::{Block, Widget},
};

use super::get_line_offset;

const CHARS: &[&str] = &["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];

#[derive(Debug)]
pub struct Volume<'a> {
    value: u8,
    block: Option<Block<'a>>,
    alignment: Alignment,
    style: Style,
}

impl Default for Volume<'_> {
    fn default() -> Self {
        Self { value: 0, block: None, alignment: Alignment::Left, style: Style::default() }
    }
}

#[allow(dead_code)]
impl<'a> Volume<'a> {
    pub fn value(mut self, value: u8) -> Self {
        self.value = value;
        self
    }

    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }
}

impl Volume<'_> {
    fn bars_count(value: u32) -> usize {
        let value = value.min(100);
        ((value * CHARS.len() as u32) / 100) as usize
    }

    pub fn get_str(value: u32) -> String {
        let i = Self::bars_count(value);
        format!("Volume: {:<7} {:>3}%", CHARS[0..i].join(""), value)
    }
}

impl Widget for Volume<'_> {
    fn render(mut self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let area = match self.block.take() {
            Some(b) => {
                let inner_area = b.inner(area);
                b.render(area, buf);
                inner_area
            }
            None => area,
        };

        if area.height < 1 || area.width < 1 {
            return;
        }

        let i = Self::bars_count(self.value.into());
        let line = format!("Volume: {:<7} {:>3}%", CHARS[0..i].join(""), self.value);
        let left_offset = get_line_offset(line.chars().count() as u16, area.width, self.alignment);
        buf.set_string(
            area.left() + left_offset,
            area.top(),
            line,
            self.style,
        );
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{
        prelude::{Buffer, Rect},
        widgets::Widget,
    };

    use super::Volume;

    fn row_to_string(buf: &Buffer, y: u16) -> String {
        (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
    }

    #[test]
    fn get_str_uses_full_meter_at_hundred_and_clamps_bars_above() {
        assert_eq!(Volume::get_str(0), "Volume:           0%");
        assert_eq!(Volume::get_str(13), "Volume: ▁        13%");
        assert_eq!(Volume::get_str(100), "Volume: ▁▂▃▄▅▆▇█ 100%");
        assert_eq!(Volume::get_str(255), "Volume: ▁▂▃▄▅▆▇█ 255%");
    }

    #[test]
    fn render_handles_large_values_without_panicking() {
        let area = Rect::new(0, 0, 32, 1);
        let mut buf = Buffer::empty(area);
        Volume::default().value(255).render(area, &mut buf);
        let rendered = row_to_string(&buf, 0);
        assert!(rendered.starts_with("Volume: ▁▂▃▄▅▆▇█ 255%"));
    }

    #[test]
    fn render_is_noop_for_zero_sized_areas() {
        let mut zero_height_buf = Buffer::empty(Rect::new(0, 0, 8, 0));
        Volume::default().value(50).render(Rect::new(0, 0, 8, 0), &mut zero_height_buf);

        let mut zero_width_buf = Buffer::empty(Rect::new(0, 0, 0, 1));
        Volume::default().value(50).render(Rect::new(0, 0, 0, 1), &mut zero_width_buf);
    }
}
