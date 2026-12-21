use bon::bon;
use ratatui::{
    prelude::{Constraint, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
};

use crate::{ctx::Ctx, ui::input::BufferId};

#[derive(Debug)]
pub struct Input<'a> {
    ctx: &'a Ctx,
    buffer_id: Option<BufferId>,

    text: &'a str,
    placeholder: Option<&'a str>,
    label: &'a str,
    label_style: Style,
    input_style: Style,
    focused: bool,
    focused_style: Style,
    unfocused_style: Style,
    borderless: bool,
    spacing: u16,
}

#[bon]
impl<'a> Input<'a> {
    #[builder]
    pub fn new(
        ctx: &'a Ctx,
        buffer_id: BufferId,
        placeholder: Option<&'a str>,
        label: &'a str,
        #[builder(default)] label_style: Style,
        #[builder(default)] input_style: Style,
        #[builder(default)] focused: bool,
        #[builder(default)] focused_style: Style,
        #[builder(default)] unfocused_style: Style,
        #[builder(default)] borderless: bool,
        #[builder(default)] spacing: u16,
    ) -> Input<'a> {
        Input {
            ctx,
            buffer_id: Some(buffer_id),
            text: "",
            placeholder,
            label,
            label_style,
            input_style,
            focused,
            focused_style,
            unfocused_style,
            borderless,
            spacing,
        }
    }

    #[builder]
    pub fn new_static(
        ctx: &'a Ctx,
        text: &'a str,
        placeholder: Option<&'a str>,
        label: &'a str,
        #[builder(default)] label_style: Style,
        #[builder(default)] input_style: Style,
        #[builder(default)] focused: bool,
        #[builder(default)] focused_style: Style,
        #[builder(default)] unfocused_style: Style,
        #[builder(default)] borderless: bool,
        #[builder(default)] spacing: u16,
    ) -> Input<'a> {
        Input {
            ctx,
            buffer_id: None,
            text,
            placeholder,
            label,
            label_style,
            input_style,
            focused,
            focused_style,
            unfocused_style,
            borderless,
            spacing,
        }
    }
}

impl Widget for Input<'_> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let label_len = self.label.chars().count() as u16;
        let label_len = if label_len > 0 { label_len + 2 } else { 0 };
        let [text_area, input_area] =
            *Layout::horizontal([Constraint::Max(label_len), Constraint::Fill(1)])
                .spacing(self.spacing)
                .split(area)
        else {
            return;
        };

        let is_active = self.buffer_id.is_some_and(|id| self.ctx.input.is_active(id));
        let block_border_style = if self.focused || is_active {
            self.focused_style
        } else {
            self.unfocused_style
        };

        let label = Paragraph::new(self.label).wrap(Wrap { trim: false }).style(self.label_style);

        let mut text =
            self.buffer_id.map_or(vec![Span::styled(self.text, self.input_style)], |id| {
                self.ctx.input.as_spans(
                    id,
                    input_area.width.saturating_sub(if self.borderless { 0 } else { 2 }),
                    self.input_style,
                    self.ctx.input.is_active(id),
                )
            });

        if let Some(pl) = self.placeholder
            && (text.is_empty() || text.iter().all(|s| s.content.is_empty()))
        {
            text.clear();
            text.push(Span::styled(pl, self.input_style));
        }
        let mut input = Paragraph::new(Line::from(text)).style(self.input_style);

        if !self.borderless {
            input = input.block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_set(ratatui::symbols::border::ROUNDED)
                    .border_style(block_border_style),
            );
        }

        input.render(input_area, buf);
        label.render(
            text_area.inner(Margin { horizontal: 0, vertical: u16::from(!self.borderless) }),
            buf,
        );
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{
        buffer::Buffer,
        layout::Rect,
        style::{Color, Style},
        widgets::Widget,
    };
    use super::Input;
    use crate::{ctx::Ctx, tests::fixtures::ctx, ui::input::BufferId};

    fn row_as_string(buf: &Buffer, y: u16, width: u16) -> String {
        let mut out = String::new();
        for x in 0..width {
            out.push_str(buf[(x, y)].symbol());
        }
        out
    }

    #[rstest::rstest]
    fn static_input_renders_placeholder_when_text_is_empty(ctx: Ctx) {
        let area = Rect::new(0, 0, 20, 1);
        let mut buf = Buffer::empty(area);
        Input::new_static()
            .ctx(&ctx)
            .text("")
            .placeholder("ph")
            .label("")
            .borderless(true)
            .call()
            .render(area, &mut buf);

        assert!(row_as_string(&buf, 0, area.width).contains("ph"));
    }

    #[rstest::rstest]
    fn static_input_prefers_text_over_placeholder(ctx: Ctx) {
        let area = Rect::new(0, 0, 20, 1);
        let mut buf = Buffer::empty(area);
        Input::new_static()
            .ctx(&ctx)
            .text("txt")
            .placeholder("ph")
            .label("")
            .borderless(true)
            .call()
            .render(area, &mut buf);

        let rendered = row_as_string(&buf, 0, area.width);
        assert!(rendered.contains("txt"));
        assert!(!rendered.contains("ph"));
    }

    #[rstest::rstest]
    fn active_buffer_uses_focused_border_style(ctx: Ctx) {
        let id = BufferId::new();
        ctx.input.create_buffer(id, None);
        ctx.input.insert_mode(id);

        let area = Rect::new(0, 0, 20, 3);
        let mut buf = Buffer::empty(area);
        Input::builder()
            .ctx(&ctx)
            .buffer_id(id)
            .label("L")
            .focused(false)
            .focused_style(Style::default().fg(Color::Red))
            .unfocused_style(Style::default().fg(Color::Blue))
            .build()
            .render(area, &mut buf);

        assert_eq!(buf[(3, 0)].fg, Color::Red);
    }

    #[rstest::rstest]
    fn render_handles_zero_height_area(ctx: Ctx) {
        let id = BufferId::new();
        ctx.input.create_buffer(id, None);
        let area = Rect::new(0, 0, 20, 0);
        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 1));

        Input::builder().ctx(&ctx).buffer_id(id).label("L").build().render(area, &mut buf);
    }
}
