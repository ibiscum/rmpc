use std::{collections::VecDeque, io::Write, ops::AddAssign, time::Instant};

use anyhow::{Result, bail};
use color_quant::NeuQuant;
use image::Rgba;
use ratatui::layout::Rect;

use super::{Backend, clear_area};
use crate::{
    config::{
        Size,
        album_art::{HorizontalAlign, VerticalAlign},
    },
    ctx::Ctx,
    shared::{image::resize_image, terminal::TERMINAL, tmux::tmux_write_bytes},
    tmux,
};

#[derive(Debug)]
pub struct Sixel;

#[derive(derive_more::Debug)]
pub struct Data {
    #[debug(skip)]
    content: VecDeque<u8>,
    area: Rect,
}

impl Backend for Sixel {
    type EncodedData = Data;

    fn hide(
        &mut self,
        w: &mut impl Write,
        size: Rect,
        bg_color: Option<crossterm::style::Color>,
    ) -> anyhow::Result<()> {
        clear_area(w, bg_color, size)
    }

    fn display(
        &mut self,
        w: &mut impl Write,
        mut data: Self::EncodedData,
        _ctx: &Ctx,
    ) -> Result<()> {
        let tmux = tmux::is_inside_tmux();
        let limit = *tmux::INPUT_BUFFER_LIMIT;
        if tmux_input_limit_exceeded(tmux, data.content.len(), limit) {
            bail!(
                "Image is {} bytes which is larger than your tmux's 'input-buffer-size'. Increase it and restart rmpc to display this image.",
                data.content.len()
            )
        }

        log::debug!(bytes = data.content.len(); "transmitting data");

        // Adjust for tmux pane position if inside tmux
        let (x, y) = adjusted_position(data.area, tmux, TERMINAL.sixel(), tmux::pane_position());

        for b in format!("\x1b7\x1b[{y};{x}H").as_bytes().iter().rev() {
            data.content.push_front(*b);
        }

        for b in "\x1b8".as_bytes() {
            data.content.push_back(*b);
        }

        tmux_write_bytes!(w, data.content.make_contiguous());
        w.flush()?;

        Ok(())
    }

    fn create_data(
        image_data: &[u8],
        area: Rect,
        max_size: Size,
        halign: HorizontalAlign,
        valign: VerticalAlign,
    ) -> Result<Self::EncodedData> {
        let start = Instant::now();

        let (image, resized_area) = match resize_image(image_data, area, max_size, halign, valign) {
            Ok(v) => v,
            Err(err) => {
                bail!("Failed to resize image, err: {err}");
            }
        };

        let width = image.width();
        let height = image.height();

        let mut buf = Vec::new();

        write!(buf, "\x1bP0;1;7q\"1;1;{};{}", image.width(), image.height())?;

        let image = image.to_rgba8();
        let quantized = NeuQuant::new(10, 256, image.as_raw());
        for (i, [r, g, b]) in quantized.color_map_rgb().u16_triples().enumerate() {
            write!(buf, "#{i};2;{r};{g};{b}")?;
        }

        for y in 0..height {
            let character: u8 = 63 + 2u8.pow(y % 6);
            let mut repeat = 0;
            let mut last_color = None;

            for x in 0..width {
                let Rgba(current_pixel) = image.get_pixel(x, y);
                let color = quantized.index_of(current_pixel);

                if last_color.is_none_or(|c| c == color) {
                    repeat.add_assign(1);
                    last_color = Some(color);
                    continue;
                }

                put_color(&mut buf, character, last_color.unwrap_or_default(), repeat)?;

                last_color = Some(color);
                repeat = 1;
            }

            put_color(&mut buf, character, last_color.unwrap_or_default(), repeat)?;

            buf.push(if y % 6 == 5 { b'-' } else { b'$' });
        }

        write!(buf, "\x1b\\")?;

        log::debug!(bytes = buf.len(), image_bytes = image.len(), elapsed:? = start.elapsed(); "encoded data");
        Ok(Data { content: VecDeque::from(buf), area: resized_area.area })
    }
}

fn put_color<W: Write>(
    buf: &mut W,
    byte: u8,
    color: usize,
    repeat: u16,
) -> Result<(), std::io::Error> {
    write!(buf, "#{}!{repeat}{}", color, byte as char)
}

struct U16Triples {
    data: Vec<u8>,
    current: usize,
}

trait IntoU16Triples {
    fn u16_triples(self) -> U16Triples;
}

impl IntoU16Triples for Vec<u8> {
    fn u16_triples(self) -> U16Triples {
        U16Triples { data: self, current: 0 }
    }
}

impl Iterator for U16Triples {
    type Item = [u16; 3];

    fn next(&mut self) -> Option<Self::Item> {
        if self.data.len() - self.current < 3 {
            return None;
        }
        let a = u16::from(self.data[self.current]);
        self.current += 1;
        let b = u16::from(self.data[self.current]);
        self.current += 1;
        let c = u16::from(self.data[self.current]);
        self.current += 1;

        Some([a * 100 / 255, b * 100 / 255, c * 100 / 255])
    }
}

#[inline]
fn tmux_input_limit_exceeded(is_tmux: bool, data_len: usize, limit: usize) -> bool {
    is_tmux && data_len > limit
}

#[inline]
fn adjusted_position(
    area: Rect,
    is_tmux: bool,
    terminal_sixel_passthrough: bool,
    pane_position: std::result::Result<(u16, u16), anyhow::Error>,
) -> (u16, u16) {
    let base = (area.x + 1, area.y + 1);
    if !is_tmux || terminal_sixel_passthrough {
        return base;
    }

    match pane_position {
        Ok((px, py)) => (base.0 + px, base.1 + py),
        Err(err) => {
            log::error!(
                "Failed to get tmux pane position, falling back to unadjusted position, err: {err}"
            );
            base
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::io::Cursor;

    use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
    use ratatui::layout::Rect;

    use super::{
        IntoU16Triples, Sixel, adjusted_position, put_color, tmux_input_limit_exceeded,
    };
    use crate::{
        config::{
            Size,
            album_art::{HorizontalAlign, VerticalAlign},
        },
        ui::image::Backend,
    };

    #[test]
    fn put_color_encodes_repeat_sequence() {
        let mut buf = Vec::new();
        put_color(&mut buf, b'?', 7, 3).unwrap();
        assert_eq!(String::from_utf8(buf).unwrap(), "#7!3?");
    }

    #[test]
    fn u16_triples_maps_rgb_to_percentages_and_stops_on_short_tail() {
        let triples = vec![255, 0, 127, 10].u16_triples().collect::<Vec<_>>();
        assert_eq!(triples, vec![[100, 0, 49]]);
    }

    #[test]
    fn tmux_input_limit_check_behaves_as_expected() {
        assert!(tmux_input_limit_exceeded(true, 101, 100));
        assert!(!tmux_input_limit_exceeded(true, 100, 100));
        assert!(!tmux_input_limit_exceeded(false, 101, 100));
    }

    #[test]
    fn adjusted_position_handles_tmux_and_fallback() {
        let area = Rect::new(2, 3, 1, 1);
        assert_eq!(adjusted_position(area, false, false, Ok((10, 20))), (3, 4));
        assert_eq!(adjusted_position(area, true, true, Ok((10, 20))), (3, 4));
        assert_eq!(adjusted_position(area, true, false, Ok((10, 20))), (13, 24));
        assert_eq!(
            adjusted_position(area, true, false, Err(anyhow::anyhow!("no pane"))),
            (3, 4)
        );
    }

    #[test]
    fn create_data_encodes_sixel_and_rejects_invalid_bytes() {
        let mut png = Vec::new();
        DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 255])))
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();

        let data = <Sixel as Backend>::create_data(
            &png,
            Rect::new(0, 0, 2, 2),
            Size { width: 2, height: 2 },
            HorizontalAlign::Center,
            VerticalAlign::Center,
        )
        .unwrap();
        let mut content = data.content.clone();
        let s = String::from_utf8_lossy(content.make_contiguous());
        assert!(s.contains("\x1bP0;1;7q"));
        assert!(s.contains("\x1b\\"));

        let err = <Sixel as Backend>::create_data(
            b"not-an-image",
            Rect::new(0, 0, 2, 2),
            Size { width: 2, height: 2 },
            HorizontalAlign::Center,
            VerticalAlign::Center,
        )
        .unwrap_err();
        assert!(err.to_string().contains("Failed to resize image"));
    }
}
