use std::time::Duration;

use bon::Builder;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::Style,
    text::{Line, StyledGrapheme},
    widgets::{Paragraph, Widget},
};
use unicode_width::UnicodeWidthStr;

#[derive(Builder)]
pub struct ScrollingLine<'a> {
    scroll_speed: u64,
    align: Alignment,
    line: Line<'a>,
    progress: Duration,
}

impl Widget for ScrollingLine<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        let line_len = self.line.width() as u64;
        let max_len = area.width as u64;

        if line_len <= max_len || self.scroll_speed == 0 {
            Paragraph::new(self.line).alignment(self.align).render(area, buf);
            return;
        }

        let mut x = 0u64;

        // +3 for the spaces and pipes
        let line_len = line_len + 3;
        let elapsed_ms = self.progress.as_millis() as u64;
        let cols_to_offset = ((elapsed_ms * self.scroll_speed) / 1000) % line_len;

        let mut acc = 0;

        // When scrolling is active, rendering starts at the left edge and the
        // moving window determines visible content.
        for StyledGrapheme { symbol, style } in self
            .line
            .styled_graphemes(Style::default())
            .chain(std::iter::once(StyledGrapheme::new(" ", Style::default())))
            .chain(std::iter::once(StyledGrapheme::new("|", Style::default())))
            .chain(std::iter::once(StyledGrapheme::new(" ", Style::default())))
            .chain(self.line.styled_graphemes(Style::default()))
            .skip_while(|StyledGrapheme { symbol, .. }| {
                let result = acc < cols_to_offset as usize;
                acc += symbol.width();
                result
            })
        {
            let width = symbol.width() as u64;
            if width == 0 {
                continue;
            }
            if x + width > max_len {
                break;
            }

            buf[(area.left() + x as u16, area.top())].set_symbol(symbol).set_style(style);
            x += width;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ratatui::{
        buffer::Buffer,
        layout::{Alignment, Rect},
        text::Line,
        widgets::Widget,
    };

    use super::ScrollingLine;

    fn row_as_string(buf: &Buffer, y: u16, width: u16) -> String {
        let mut out = String::new();
        for x in 0..width {
            out.push_str(buf[(x, y)].symbol());
        }
        out
    }

    #[test]
    fn render_handles_zero_sized_areas() {
        let wg = ScrollingLine::builder()
            .scroll_speed(1)
            .align(Alignment::Left)
            .line(Line::from("abc"))
            .progress(Duration::from_millis(0))
            .build();
        let wg2 = ScrollingLine::builder()
            .scroll_speed(1)
            .align(Alignment::Left)
            .line(Line::from("abc"))
            .progress(Duration::from_millis(0))
            .build();

        wg.render(Rect::new(0, 0, 0, 1), &mut Buffer::empty(Rect::new(0, 0, 1, 1)));
        wg2.render(Rect::new(0, 0, 1, 0), &mut Buffer::empty(Rect::new(0, 0, 1, 1)));
    }

    #[test]
    fn non_scrolling_path_respects_alignment() {
        let wg = ScrollingLine::builder()
            .scroll_speed(1)
            .align(Alignment::Right)
            .line(Line::from("abc"))
            .progress(Duration::from_millis(0))
            .build();
        let area = Rect::new(0, 0, 5, 1);
        let mut buf = Buffer::empty(area);

        wg.render(area, &mut buf);

        assert_eq!(row_as_string(&buf, 0, area.width), "  abc");
    }

    #[test]
    fn scrolling_path_advances_with_progress() {
        let area = Rect::new(0, 0, 3, 1);

        let at_start = ScrollingLine::builder()
            .scroll_speed(1)
            .align(Alignment::Left)
            .line(Line::from("ABCDE"))
            .progress(Duration::from_millis(0))
            .build();
        let mut start_buf = Buffer::empty(area);
        at_start.render(area, &mut start_buf);

        let advanced = ScrollingLine::builder()
            .scroll_speed(1)
            .align(Alignment::Left)
            .line(Line::from("ABCDE"))
            .progress(Duration::from_millis(1_000))
            .build();
        let mut advanced_buf = Buffer::empty(area);
        advanced.render(area, &mut advanced_buf);

        assert_eq!(row_as_string(&start_buf, 0, area.width), "ABC");
        assert_eq!(row_as_string(&advanced_buf, 0, area.width), "BCD");
    }

    #[test]
    fn scrolling_wrap_includes_separator_segment() {
        let wg = ScrollingLine::builder()
            .scroll_speed(1)
            .align(Alignment::Left)
            .line(Line::from("ABCD"))
            .progress(Duration::from_millis(4_000))
            .build();
        let area = Rect::new(0, 0, 3, 1);
        let mut buf = Buffer::empty(area);

        wg.render(area, &mut buf);

        assert_eq!(row_as_string(&buf, 0, area.width), " | ");
    }
}
