use std::io::Write;

use anyhow::{Result, bail};
use base64::Engine;
use ratatui::layout::Rect;

use super::Backend;
use crate::{
    config::{
        Size,
        album_art::{HorizontalAlign, VerticalAlign},
    },
    ctx::Ctx,
    shared::{
        image::{create_aligned_area, get_gif_frames, jpg_encode, resize_image},
        tmux::{self, tmux_write},
    },
    try_skip,
    ui::image::clear_area,
};

#[derive(derive_more::Debug)]
pub struct EncodedData {
    #[debug(skip)]
    content: String,
    aligned_area: Rect,
    size: usize,
    img_width_px: u32,
    img_height_px: u32,
}

#[derive(Debug)]
pub struct Iterm2;

impl Backend for Iterm2 {
    type EncodedData = EncodedData;

    fn hide(
        &mut self,
        w: &mut impl Write,
        size: Rect,
        bg_color: Option<crossterm::style::Color>,
    ) -> Result<()> {
        clear_area(w, bg_color, size)
    }

    fn display(&mut self, w: &mut impl Write, data: Self::EncodedData, _ctx: &Ctx) -> Result<()> {
        try_skip!(display(w, data), "Failed to display iterm2 image");
        Ok(())
    }

    fn create_data(
        image_data: &[u8],
        area: Rect,
        max_size: Size,
        halign: HorizontalAlign,
        valign: VerticalAlign,
    ) -> Result<Self::EncodedData> {
        let start = std::time::Instant::now();

        let (len, width_px, height_px, data, aligned_area) = if let Some(gif_data) =
            get_gif_frames(image_data)?
        {
            log::debug!("encoding animated gif");

            // Take smaller of the two dimensions to make the gif stretch over
            // available area and not overflow
            let (width, height) = gif_data.dimensions;
            let aligned_area = create_aligned_area(area, (width, height), max_size, halign, valign);
            log::debug!(aligned_area:?, dims:? = gif_data.dimensions; "encoded");

            let size = aligned_area.size_px.width.min(aligned_area.size_px.height).into();

            (
                image_data.len(),
                size,
                size,
                base64::engine::general_purpose::STANDARD.encode(image_data),
                aligned_area,
            )
        } else {
            let (image, aligned_area) =
                match resize_image(image_data, area, max_size, halign, valign) {
                    Ok(v) => v,
                    Err(err) => {
                        bail!("Failed to resize image, err: {err}");
                    }
                };
            let Ok(jpg) = jpg_encode(&image) else { bail!("Failed to encode image as jpg") };
            (
                jpg.len(),
                image.width(),
                image.height(),
                base64::engine::general_purpose::STANDARD.encode(&jpg),
                aligned_area,
            )
        };

        log::debug!(compressed_bytes = data.len(), image_bytes = len, elapsed:? = start.elapsed(); "encoded data");
        Ok(EncodedData {
            content: data,
            size: len,
            img_width_px: width_px,
            img_height_px: height_px,
            aligned_area: aligned_area.area,
        })
    }
}

fn display(w: &mut impl Write, data: EncodedData) -> Result<()> {
    let EncodedData { content, size, aligned_area, img_width_px, img_height_px } = data;

    // Adjust for tmux pane position if inside tmux
    let (x, y) = if tmux::is_inside_tmux() {
        resolve_position_with_tmux(aligned_area, tmux::pane_position())
    } else {
        base_position(aligned_area)
    };

    // TODO: https://iterm2.com/documentation-images.html
    // A new way of sending files was introduced in iTerm2 version 3.5 which
    // works in tmux integration mode by splitting the giant control
    // sequence into a number of smaller ones: First, send:
    // ESC ] 1337 ; MultipartFile = [optional arguments] ^G
    // Then, send one or more of:
    // ESC ] 1337 ; FilePart = base64 encoded file contents ^G
    // What size chunks should you use? Older versions of tmux have a limit of
    // 256 bytes for the entire sequence. In newer versions of tmux, the
    // limit is 1,048,576 bytes. iTerm2 also imposes a limit of 1,048,576
    // bytes. Finally, send: ESC ] 1337 ; FileEnd ^G
    tmux_write!(w, "{}", build_escape_sequence(x, y, size, img_width_px, img_height_px, &content),)?;

    w.flush()?;

    Ok(())
}

#[inline]
fn base_position(aligned_area: Rect) -> (u16, u16) {
    (aligned_area.x + 1, aligned_area.y + 1)
}

#[inline]
fn resolve_position_with_tmux(
    aligned_area: Rect,
    pane_position: std::result::Result<(u16, u16), anyhow::Error>,
) -> (u16, u16) {
    let (base_x, base_y) = base_position(aligned_area);
    match pane_position {
        Ok((px, py)) => (base_x + px, base_y + py),
        Err(err) => {
            log::error!(
                "Failed to get tmux pane position, falling back to unadjusted position, err: {err}"
            );
            (base_x, base_y)
        }
    }
}

#[inline]
fn build_escape_sequence(
    x: u16,
    y: u16,
    size: usize,
    img_width_px: u32,
    img_height_px: u32,
    content: &str,
) -> String {
    format!(
        "\x1B7\x1b[{y};{x}H\x1b]1337;File=inline=1;size={size};width={img_width_px}px;height={img_height_px}px;preserveAspectRatio=1;doNotMoveCursor=1:{content}\x1B\x5C\x1b\n\x1B8"
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::io::Cursor;

    use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
    use ratatui::layout::Rect;

    use super::{Iterm2, base_position, build_escape_sequence, resolve_position_with_tmux};
    use crate::{
        config::{
            Size,
            album_art::{HorizontalAlign, VerticalAlign},
        },
        ui::image::Backend,
    };

    #[test]
    fn create_data_encodes_non_gif_image() {
        let mut png = Vec::new();
        DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 255])))
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();

        let data = <Iterm2 as Backend>::create_data(
            &png,
            Rect::new(0, 0, 2, 2),
            Size { width: 2, height: 2 },
            HorizontalAlign::Center,
            VerticalAlign::Center,
        )
        .unwrap();

        assert!(data.size > 0);
        assert!(data.img_width_px > 0);
        assert!(data.img_height_px > 0);
        assert_ne!(data.content, "");
    }

    #[test]
    fn create_data_returns_error_for_invalid_image_bytes() {
        let err = <Iterm2 as Backend>::create_data(
            b"not-an-image",
            Rect::new(0, 0, 2, 2),
            Size { width: 2, height: 2 },
            HorizontalAlign::Center,
            VerticalAlign::Center,
        )
        .unwrap_err();

        assert!(err.to_string().contains("Failed to resize image"));
    }

    #[test]
    fn build_escape_sequence_contains_expected_iterm_fields() {
        let seq = build_escape_sequence(3, 5, 42, 100, 80, "abc");

        assert!(seq.contains("\x1B7"));
        assert!(seq.contains("\x1B8"));
        assert!(seq.contains("\x1b[5;3H"));
        assert!(seq.contains("1337;File=inline=1;size=42;width=100px;height=80px"));
        assert!(seq.contains("doNotMoveCursor=1:abc"));
    }

    #[test]
    fn resolve_position_with_tmux_uses_fallback_on_error() {
        let aligned = Rect::new(2, 3, 1, 1);
        let fallback = resolve_position_with_tmux(aligned, Err(anyhow::anyhow!("no pane")));
        assert_eq!(fallback, base_position(aligned));

        let adjusted = resolve_position_with_tmux(aligned, Ok((10, 20)));
        assert_eq!(adjusted, (13, 24));
    }

    #[test]
    fn hide_writes_clear_sequence() {
        let mut backend = Iterm2;
        let mut out = Vec::new();
        backend.hide(&mut out, Rect::new(0, 0, 2, 1), None).unwrap();
        assert_ne!(out, [] as [u8; 0]);
    }
}
