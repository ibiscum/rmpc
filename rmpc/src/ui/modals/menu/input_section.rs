use std::borrow::Cow;

use anyhow::Result;
use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    widgets::Widget,
};

use super::Section;
use crate::{
    ctx::Ctx,
    ui::{input::BufferId, widgets::input::Input},
};

#[derive(derive_more::Debug)]
pub struct InputSection<'a> {
    pub label: Cow<'a, str>,
    pub area: Rect,
    pub is_current: bool,
    #[debug(skip)]
    pub action: Option<Box<dyn FnOnce(&Ctx, String) + Send + Sync + 'static>>,
    pub buffer_id: BufferId,
}

impl<'a> InputSection<'a> {
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            area: Rect::default(),
            label: label.into(),
            action: None,
            is_current: false,
            buffer_id: BufferId::new(),
        }
    }

    pub fn add_action(
        &mut self,
        action: impl FnOnce(&Ctx, String) + Send + Sync + 'static,
    ) -> &mut Self {
        self.action = Some(Box::new(action));
        self
    }

    pub fn action(mut self, action: impl FnOnce(&Ctx, String) + Send + Sync + 'static) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    pub fn add_initial_value(&mut self, value: impl Into<String>, ctx: &Ctx) -> &mut Self {
        ctx.input.create_buffer(self.buffer_id, Some(&value.into()));
        self
    }
}

impl Section for InputSection<'_> {
    fn down(&mut self) -> bool {
        self.is_current = !self.is_current;
        self.is_current
    }

    fn up(&mut self) -> bool {
        self.is_current = !self.is_current;
        self.is_current
    }

    fn selected(&self) -> Option<usize> {
        if self.is_current { Some(0) } else { None }
    }

    fn select(&mut self, idx: usize) {
        self.is_current = idx == 0;
    }

    fn unfocus(&mut self, ctx: &Ctx) {
        if ctx.input.is_active(self.buffer_id) {
            ctx.input.normal_mode();
        }
    }

    fn unselect(&mut self, ctx: &Ctx) {
        if ctx.input.is_active(self.buffer_id) {
            ctx.input.normal_mode();
        }
        self.is_current = false;
    }

    fn confirm(&mut self, ctx: &Ctx) -> Result<bool> {
        if ctx.input.is_active(self.buffer_id) {
            if let Some(cb) = self.action.take() {
                let value = ctx.input.value(self.buffer_id);
                (cb)(ctx, value);
            }
            Ok(true)
        } else {
            ctx.input.insert_mode(self.buffer_id);
            Ok(false)
        }
    }

    fn on_close(&mut self, ctx: &Ctx) -> Result<()> {
        ctx.input.destroy_buffer(self.buffer_id);
        Ok(())
    }

    fn len(&self) -> usize {
        1
    }

    fn preferred_height(&self) -> u16 {
        1
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer, filter: Option<&str>, ctx: &Ctx) {
        self.area = area;

        let input = Input::builder()
            .ctx(ctx)
            .buffer_id(self.buffer_id)
            .spacing(1)
            .borderless(true)
            .label(self.label.as_ref())
            .label_style(if self.is_current && !ctx.input.is_active(self.buffer_id) {
                ctx.config.as_text_style().patch(ctx.config.theme.current_item_style)
            } else if let Some(f) = filter
                && self.label.to_lowercase().contains(f)
            {
                ctx.config.as_text_style().patch(ctx.config.theme.highlighted_item_style)
            } else {
                ctx.config.as_text_style()
            })
            .input_style(ctx.config.as_text_style())
            .build();

        input.render(area, buf);
    }

    fn left_click(&mut self, pos: Position, ctx: &Ctx) {
        if ctx.input.is_active(self.buffer_id) || !self.area.contains(pos) {
            return;
        }

        self.is_current = true;
    }

    fn double_click(&mut self, pos: Position, ctx: &Ctx) -> Result<bool> {
        if ctx.input.is_active(self.buffer_id) || !self.area.contains(pos) {
            return Ok(false);
        }

        self.is_current = true;
        ctx.input.insert_mode(self.buffer_id);

        Ok(false)
    }

    fn item_labels_iter(&self) -> Box<dyn Iterator<Item = &str> + '_> {
        Box::new(std::iter::once(self.label.as_ref()))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::{Arc, Mutex};

    use ratatui::layout::{Position, Rect};
    use rstest::rstest;

    use super::{InputSection, Section};
    use crate::{ctx::Ctx, tests::fixtures::ctx};

    #[rstest]
    fn confirm_enters_insert_mode_when_inactive(ctx: Ctx) {
        let mut section = InputSection::new("Label");

        let should_close = section.confirm(&ctx).unwrap();

        assert!(!should_close);
        assert!(ctx.input.is_active(section.buffer_id));
    }

    #[rstest]
    fn confirm_calls_action_once_when_active(ctx: Ctx) {
        let mut section = InputSection::new("Label");
        section.add_initial_value("value", &ctx);
        ctx.input.insert_mode(section.buffer_id);

        let calls: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let calls_cloned = calls.clone();
        section.add_action(move |_, value| {
            calls_cloned.lock().unwrap().push(value);
        });

        let first = section.confirm(&ctx).unwrap();
        let second = section.confirm(&ctx).unwrap();

        assert!(first);
        assert!(second);
        assert_eq!(*calls.lock().unwrap(), vec!["value".to_string()]);
    }

    #[rstest]
    fn add_initial_value_populates_input_buffer(ctx: Ctx) {
        let mut section = InputSection::new("Label");

        section.add_initial_value("seed", &ctx);

        assert_eq!(ctx.input.value(section.buffer_id), "seed");
    }

    #[rstest]
    fn unselect_clears_current_and_exits_insert_mode_for_its_buffer(ctx: Ctx) {
        let mut section = InputSection::new("Label");
        section.is_current = true;
        ctx.input.insert_mode(section.buffer_id);

        section.unselect(&ctx);

        assert!(!section.is_current);
        assert!(ctx.input.is_normal_mode());
    }

    #[rstest]
    fn left_click_selects_only_when_inside_and_not_active(ctx: Ctx) {
        let mut section = InputSection::new("Label");
        section.area = Rect::new(0, 0, 10, 2);

        section.left_click(Position::new(1, 1), &ctx);
        assert!(section.is_current);

        section.is_current = false;
        ctx.input.insert_mode(section.buffer_id);
        section.left_click(Position::new(1, 1), &ctx);
        assert!(!section.is_current);

        ctx.input.normal_mode();
        section.left_click(Position::new(20, 20), &ctx);
        assert!(!section.is_current);
    }

    #[rstest]
    fn double_click_enters_insert_mode_only_when_inside_and_inactive(ctx: Ctx) {
        let mut section = InputSection::new("Label");
        section.area = Rect::new(0, 0, 10, 2);

        assert!(!section.double_click(Position::new(1, 1), &ctx).unwrap());
        assert!(ctx.input.is_active(section.buffer_id));
        assert!(section.is_current);

        assert!(!section.double_click(Position::new(1, 1), &ctx).unwrap());
        assert!(!section.double_click(Position::new(20, 20), &ctx).unwrap());
    }

    #[rstest]
    fn on_close_destroys_buffer_and_restores_normal_mode_if_active(ctx: Ctx) {
        let mut section = InputSection::new("Label");
        section.add_initial_value("temp", &ctx);
        ctx.input.insert_mode(section.buffer_id);

        section.on_close(&ctx).unwrap();

        assert!(ctx.input.is_normal_mode());
    }
}
