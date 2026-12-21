use std::io::Write;

use anyhow::Result;
use crossterm::{
    cursor::{RestorePosition, SavePosition},
    queue,
    style::{Colors, ResetColor, SetColors},
};
use ratatui::layout::Rect;

use crate::{
    config::{
        Size,
        album_art::{HorizontalAlign, VerticalAlign},
    },
    ctx::Ctx,
    shared::macros::csi_move,
};

pub mod block;
pub mod facade;
pub mod iterm2;
pub mod kitty;
pub mod sixel;
pub mod ueberzug;

#[allow(unused)]
pub trait Backend {
    type EncodedData;
    fn hide(
        &mut self,
        w: &mut impl Write,
        size: Rect,
        bg_color: Option<crossterm::style::Color>,
    ) -> Result<()>;
    fn cleanup(self: Box<Self>, rect: Rect) -> Result<()> {
        Ok(())
    }
    fn display(&mut self, w: &mut impl Write, data: Self::EncodedData, ctx: &Ctx) -> Result<()>;
    fn create_data(
        image_data: &[u8],
        area: Rect,
        max_size: Size,
        halign: HorizontalAlign,
        valign: VerticalAlign,
    ) -> Result<Self::EncodedData>;
}

pub fn clear_area(
    w: &mut impl Write,
    bg_color: Option<crossterm::style::Color>,
    area: Rect,
) -> Result<()> {
    let colors = Colors { background: bg_color, foreground: None };
    queue!(w, SetColors(colors))?;
    queue!(w, SavePosition)?;
    let capacity: usize = 2usize * area.width as usize * area.height as usize;
    let mut buf = Vec::with_capacity(capacity);
    for y in area.top()..area.bottom() {
        csi_move!(buf, area.x, y)?;
        for _ in 0..area.width {
            write!(buf, " ")?;
        }
    }

    w.write_all(&buf)?;
    queue!(w, RestorePosition)?;
    queue!(w, ResetColor)?;
    w.flush()?;

    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crossterm::{
        cursor::{RestorePosition, SavePosition},
        queue,
        style::{Color, Colors, ResetColor, SetColors},
    };
    use ratatui::layout::Rect;

    use super::clear_area;

    #[test]
    fn clear_area_writes_restore_and_reset_in_single_flush_path() {
        let mut out = Vec::new();
        clear_area(&mut out, Some(Color::Black), Rect::new(0, 0, 2, 1)).unwrap();

        let mut save = Vec::new();
        queue!(&mut save, SavePosition).unwrap();
        let mut restore = Vec::new();
        queue!(&mut restore, RestorePosition).unwrap();
        let mut set_colors = Vec::new();
        queue!(
            &mut set_colors,
            SetColors(Colors { background: Some(Color::Black), foreground: None })
        )
        .unwrap();
        let mut reset = Vec::new();
        queue!(&mut reset, ResetColor).unwrap();

        assert!(out.windows(set_colors.len()).any(|w| w == set_colors));
        assert!(out.windows(save.len()).any(|w| w == save));
        assert!(out.windows(restore.len()).any(|w| w == restore));
        assert!(out.windows(reset.len()).any(|w| w == reset));
    }

    #[test]
    fn clear_area_handles_zero_sized_area() {
        let mut out = Vec::new();
        clear_area(&mut out, None, Rect::new(0, 0, 0, 0)).unwrap();
        assert_ne!(out, [] as [u8; 0]);
    }
}
