use std::io::Write;

use ansi_colours::ansi256_from_rgb;
use anyhow::Result;
use crossterm::{
    cursor::{MoveTo, RestorePosition, SavePosition},
    queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
};
use image::DynamicImage;
use ratatui::layout::Rect;

use super::Backend;
use crate::{
    config::{
        Size,
        album_art::{HorizontalAlign, VerticalAlign},
    },
    ctx::Ctx,
    shared::image::{AlignedArea, resize_image},
    ui::image::clear_area,
};

#[derive(Debug)]
pub struct Block;

#[derive(derive_more::Debug)]
pub struct Data {
    #[debug(skip)]
    image: DynamicImage,
    aligned_area: AlignedArea,
}

impl Backend for Block {
    type EncodedData = Data;

    fn hide(
        &mut self,
        w: &mut impl Write,
        size: Rect,
        bg_color: Option<crossterm::style::Color>,
    ) -> anyhow::Result<()> {
        clear_area(w, bg_color, size)
    }

    fn display(&mut self, w: &mut impl Write, data: Self::EncodedData, _ctx: &Ctx) -> Result<()> {
        display_block_image(w, data)
    }

    fn create_data(
        image_data: &[u8],
        area: Rect,
        max_size: Size,
        halign: HorizontalAlign,
        valign: VerticalAlign,
    ) -> Result<Self::EncodedData> {
        let (img, resized_area) = resize_image(image_data, area, max_size, halign, valign)?;
        Ok(Data { image: img, aligned_area: resized_area })
    }
}

fn display_block_image(w: &mut impl Write, data: Data) -> Result<()> {
    queue!(w, SavePosition)?;
    let img = data.image;
    let resized_area = data.aligned_area;
    let supports_truecolor = truecolor_available();

    let img_buffer = img.to_rgba8();
    let area = &resized_area.area;

    let (img_width, img_height) = img_buffer.dimensions();
    let cell_width = resized_area.cell_width_px;
    let cell_height = resized_area.cell_height_px / 2.0;

    for term_y in 0..area.height {
        queue!(w, MoveTo(area.x, area.y + term_y))?;

        for term_x in 0..area.width {
            let pixel_x = term_x as f64 * cell_width;

            let top_pixel_row = term_y as f64 * 2.0 * cell_height;
            let bottom_pixel_row = top_pixel_row + cell_height;

            let top_pixel = average_region_pixel(
                &img_buffer,
                pixel_x as u32,
                top_pixel_row as u32,
                cell_width as u32,
                cell_height as u32,
                img_width,
                img_height,
            );
            let bottom_pixel = average_region_pixel(
                &img_buffer,
                pixel_x as u32,
                bottom_pixel_row as u32,
                cell_width as u32,
                cell_height as u32,
                img_width,
                img_height,
            );

            let top_color = color_from_pixel(top_pixel, supports_truecolor);
            let bottom_color = color_from_pixel(bottom_pixel, supports_truecolor);

            queue!(
                w,
                SetForegroundColor(bottom_color),
                SetBackgroundColor(top_color),
                Print(LOWER_HALF_BLOCK)
            )?;
        }

        queue!(w, ResetColor)?;
    }

    queue!(w, RestorePosition)?;
    w.flush()?;

    Ok(())
}

const LOWER_HALF_BLOCK: &str = "\u{2584}";

#[inline]
fn average_region_pixel(
    img: &image::RgbaImage,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    width: u32,
    height: u32,
) -> image::Rgba<u8> {
    let x_end = x.saturating_add(w).min(width);
    let y_end = y.saturating_add(h).min(height);

    if x_end <= x || y_end <= y {
        return image::Rgba([0, 0, 0, 255]);
    }

    let mut sr: u64 = 0;
    let mut sg: u64 = 0;
    let mut sb: u64 = 0;
    let mut sa: u64 = 0;
    let mut count: u64 = 0;

    for yy in y..y_end {
        for xx in x..x_end {
            let pixel = get_pixel_safe(img, xx, yy, width, height);
            sr += pixel[0] as u64;
            sg += pixel[1] as u64;
            sb += pixel[2] as u64;
            sa += pixel[3] as u64;
            count += 1;
        }
    }

    #[allow(clippy::manual_checked_ops, reason = "Div used multiple times")]
    if count == 0 {
        image::Rgba([0, 0, 0, 255])
    } else {
        image::Rgba([
            (sr / count) as u8,
            (sg / count) as u8,
            (sb / count) as u8,
            (sa / count) as u8,
        ])
    }
}

#[inline]
fn get_pixel_safe(
    img: &image::RgbaImage,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> image::Rgba<u8> {
    if x < width && y < height { *img.get_pixel(x, y) } else { image::Rgba([0, 0, 0, 255]) }
}

#[inline]
fn truecolor_available() -> bool {
    truecolor_available_from_env(std::env::var("COLORTERM").ok().as_deref())
}

#[inline]
fn truecolor_available_from_env(colorterm: Option<&str>) -> bool {
    colorterm.is_some_and(supports_truecolor)
}

#[inline]
fn supports_truecolor(colorterm: &str) -> bool {
    let colorterm = colorterm.to_ascii_lowercase();
    colorterm.contains("truecolor") || colorterm.contains("24bit")
}

#[inline]
fn color_from_pixel(pixel: image::Rgba<u8>, truecolor: bool) -> Color {
    if truecolor {
        Color::Rgb { r: pixel[0], g: pixel[1], b: pixel[2] }
    } else {
        Color::AnsiValue(ansi256_from_rgb((pixel[0], pixel[1], pixel[2])))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::io::Write;

    use crossterm::{
        cursor::{RestorePosition, SavePosition},
        queue,
        style::Color,
    };
    use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
    use ratatui::layout::Rect;

    use super::{
        Block,
        Data,
        average_region_pixel,
        color_from_pixel,
        display_block_image,
        get_pixel_safe,
        truecolor_available_from_env,
        supports_truecolor,
        LOWER_HALF_BLOCK,
    };
    use crate::{
        config::{
            Size,
            album_art::{HorizontalAlign, VerticalAlign},
        },
        shared::image::AlignedArea,
        ui::image::Backend,
    };

    #[test]
    fn average_region_pixel_returns_black_for_empty_region() {
        let img = RgbaImage::from_pixel(1, 1, Rgba([255, 0, 0, 255]));
        let result = average_region_pixel(&img, 1, 1, 1, 1, 1, 1);
        assert_eq!(result, Rgba([0, 0, 0, 255]));
    }

    #[test]
    fn average_region_pixel_clips_to_image_bounds() {
        let img = RgbaImage::from_fn(2, 1, |x, _| {
            if x == 0 { Rgba([0, 0, 0, 255]) } else { Rgba([200, 100, 50, 255]) }
        });
        let result = average_region_pixel(&img, 1, 0, 2, 1, 2, 1);
        assert_eq!(result, Rgba([200, 100, 50, 255]));
    }

    #[test]
    fn get_pixel_safe_returns_fallback_out_of_bounds() {
        let img = RgbaImage::from_pixel(1, 1, Rgba([1, 2, 3, 4]));
        assert_eq!(get_pixel_safe(&img, 0, 0, 1, 1), Rgba([1, 2, 3, 4]));
        assert_eq!(get_pixel_safe(&img, 1, 0, 1, 1), Rgba([0, 0, 0, 255]));
    }

    #[test]
    fn supports_truecolor_detects_expected_tokens() {
        assert!(supports_truecolor("truecolor"));
        assert!(supports_truecolor("TRUECOLOR"));
        assert!(supports_truecolor("24bit"));
        assert!(supports_truecolor("24BIT"));
        assert!(!supports_truecolor("256color"));
    }

    #[test]
    fn truecolor_available_from_env_handles_missing_and_present_values() {
        assert!(truecolor_available_from_env(Some("truecolor")));
        assert!(truecolor_available_from_env(Some("24bit")));
        assert!(!truecolor_available_from_env(Some("xterm-256color")));
        assert!(!truecolor_available_from_env(None));
    }

    #[test]
    fn color_from_pixel_switches_between_rgb_and_ansi() {
        let pixel = Rgba([10, 20, 30, 255]);
        assert!(matches!(
            color_from_pixel(pixel, true),
            Color::Rgb { r: 10, g: 20, b: 30 }
        ));
        assert!(matches!(color_from_pixel(pixel, false), Color::AnsiValue(_)));
    }

    #[test]
    fn display_flushes_restore_cursor_sequence() {
        let mut output = Vec::new();
        let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 255])));
        let data = Data {
            image,
            aligned_area: AlignedArea {
                area: Rect::new(0, 0, 1, 1),
                size_px: Size { width: 1, height: 1 },
                cell_width_px: 1.0,
                cell_height_px: 2.0,
            },
        };

        display_block_image(&mut output, data).unwrap();
        output.flush().unwrap();

        let mut save_seq = Vec::new();
        queue!(&mut save_seq, SavePosition).unwrap();
        let mut restore_seq = Vec::new();
        queue!(&mut restore_seq, RestorePosition).unwrap();

        assert!(output.windows(save_seq.len()).any(|w| w == save_seq));
        assert!(output.windows(restore_seq.len()).any(|w| w == restore_seq));
    }

    #[test]
    fn display_handles_tiny_cell_sizes() {
        let mut output = Vec::new();
        let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(1, 1, Rgba([255, 0, 0, 255])));
        let data = Data {
            image,
            aligned_area: AlignedArea {
                area: Rect::new(0, 0, 1, 1),
                size_px: Size { width: 1, height: 1 },
                cell_width_px: 0.4,
                cell_height_px: 1.0,
            },
        };

        display_block_image(&mut output, data).unwrap();

        assert!(output.windows(LOWER_HALF_BLOCK.len()).any(|w| w == LOWER_HALF_BLOCK.as_bytes()));
    }

    #[test]
    fn backend_create_data_and_hide_are_usable() {
        let mut png = Vec::new();
        DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 255])))
            .write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();

        let data = <Block as Backend>::create_data(
            &png,
            Rect::new(0, 0, 2, 2),
            Size { width: 2, height: 2 },
            HorizontalAlign::Center,
            VerticalAlign::Center,
        )
        .unwrap();
        assert!(data.image.width() > 0);
        assert!(data.image.height() > 0);

        let mut backend = Block;
        let mut output = Vec::new();
        backend.hide(&mut output, Rect::new(0, 0, 2, 1), Some(Color::Black)).unwrap();
        assert_ne!(output, [] as [u8; 0]);
    }
}
