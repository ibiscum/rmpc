use ratatui::prelude::Alignment;

pub mod browser;
pub mod button;
pub mod header;
pub mod input;
pub mod progress_bar;
pub mod scan_status;
pub mod scrolling_line;
pub mod tabs;
pub mod virtualized_table;
pub mod volume;

fn get_line_offset(line_width: u16, text_area_width: u16, alignment: Alignment) -> u16 {
    match alignment {
        Alignment::Center => (text_area_width / 2).saturating_sub(line_width / 2),
        Alignment::Right => text_area_width.saturating_sub(line_width),
        Alignment::Left => 0,
    }
}

#[cfg(test)]
mod tests {
    use ratatui::prelude::Alignment;

    use super::get_line_offset;

    #[test]
    fn left_alignment_always_starts_at_zero() {
        assert_eq!(get_line_offset(0, 10, Alignment::Left), 0);
        assert_eq!(get_line_offset(5, 10, Alignment::Left), 0);
        assert_eq!(get_line_offset(20, 10, Alignment::Left), 0);
    }

    #[test]
    fn right_alignment_saturates_when_line_is_wider_than_area() {
        assert_eq!(get_line_offset(4, 10, Alignment::Right), 6);
        assert_eq!(get_line_offset(10, 10, Alignment::Right), 0);
        assert_eq!(get_line_offset(20, 10, Alignment::Right), 0);
    }

    #[test]
    fn center_alignment_uses_half_width_difference_with_saturation() {
        assert_eq!(get_line_offset(4, 10, Alignment::Center), 3);
        assert_eq!(get_line_offset(5, 10, Alignment::Center), 3);
        assert_eq!(get_line_offset(11, 10, Alignment::Center), 0);
    }
}
