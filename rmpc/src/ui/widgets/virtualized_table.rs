use itertools::Itertools;
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    widgets::{Row, StatefulWidget, Table, TableState},
};

use crate::ui::dirstack::DirState;

/// A simple wrapper around ratatui's Table widget which virtualizes the rows
/// iterator to only materialize the rows necessary for rendering. This is why
/// this table only takes Iterator and not `IntoIterator`.
#[derive(Debug)]
pub struct VirtualizedTable<'a, 'song, T, F>
where
    F: Fn(usize, &'song T) -> Row<'a>,
{
    items: &'song [T],
    column_widths: Vec<Constraint>,
    map_fn: Option<F>,
}

impl<'a, 'song, T, F> VirtualizedTable<'a, 'song, T, F>
where
    F: Fn(usize, &'song T) -> Row<'a>,
{
    pub fn new(items: &'song [T]) -> Self {
        Self { items, column_widths: Vec::new(), map_fn: None }
    }

    pub fn map_fn(mut self, f: F) -> Self {
        self.map_fn = Some(f);
        self
    }

    pub fn column_widths<W>(mut self, widths: W) -> Self
    where
        W: IntoIterator,
        W::Item: Into<Constraint>,
    {
        self.column_widths = widths.into_iter().map(Into::into).collect_vec();
        self
    }
}

impl<'a, 'song, T, F> StatefulWidget for VirtualizedTable<'a, 'song, T, F>
where
    F: Fn(usize, &'song T) -> Row<'a>,
{
    type State = DirState<TableState>;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State)
    where
        Self: Sized,
    {
        let Some(viewport_len) = state.viewport_len() else {
            return;
        };
        let Some(map_fn) = self.map_fn.as_ref() else {
            return;
        };

        // Save original state and remove offset because ratatui's table will
        // think that we are rendering from item 0 to viewport_len, the
        // rest will be ignored
        let original_offset = state.offset();
        let original_selected = state.inner.selected();
        *state.inner.offset_mut() = 0;
        let selected_in_viewport = original_selected
            .and_then(|v| v.checked_sub(original_offset))
            .filter(|&v| v < viewport_len);
        state.select(selected_in_viewport, 0);

        let actual_rows = self
            .items
            .iter()
            .skip(original_offset)
            .take(viewport_len)
            .enumerate()
            .map(|(idx, item)| map_fn(idx + original_offset, item));
        let table = Table::new(actual_rows, self.column_widths);

        StatefulWidget::render(table, area, buf, state.as_render_state_ref());

        // Restore the original state
        *state.inner.offset_mut() = original_offset;
        state.select(original_selected, 0);
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use ratatui::{
        prelude::{Buffer, Constraint, Rect},
        widgets::{Row, StatefulWidget, TableState},
    };

    use super::VirtualizedTable;
    use crate::ui::dirstack::DirState;

    #[test]
    fn render_virtualizes_slice_and_restores_state() {
        let items = [10, 11, 12, 13, 14];
        let seen: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(Vec::new()));
        let seen_for_map = seen.clone();
        let table = VirtualizedTable::new(&items)
            .column_widths([Constraint::Length(3)])
            .map_fn(move |idx, _| {
                seen_for_map.borrow_mut().push(idx);
                Row::new(vec![idx.to_string()])
            });

        let mut state: DirState<TableState> = DirState::default();
        state.set_content_and_viewport_len(items.len(), 2);
        state.set_offset(2);
        state.select(Some(3), 0);

        let area = Rect::new(0, 0, 10, 2);
        let mut buf = Buffer::empty(area);
        StatefulWidget::render(table, area, &mut buf, &mut state);

        assert_eq!(*seen.borrow(), vec![2, 3]);
        assert_eq!(state.offset(), 2);
        assert_eq!(state.get_selected(), Some(3));
    }

    #[test]
    fn render_with_selected_before_offset_restores_state() {
        let items = [10, 11, 12, 13, 14];
        let seen: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(Vec::new()));
        let seen_for_map = seen.clone();
        let table = VirtualizedTable::new(&items)
            .column_widths([Constraint::Length(3)])
            .map_fn(move |idx, _| {
                seen_for_map.borrow_mut().push(idx);
                Row::new(vec![idx.to_string()])
            });

        let mut state: DirState<TableState> = DirState::default();
        state.set_content_and_viewport_len(items.len(), 2);
        state.select(Some(0), 0);
        state.set_offset(2);

        let area = Rect::new(0, 0, 10, 2);
        let mut buf = Buffer::empty(area);
        StatefulWidget::render(table, area, &mut buf, &mut state);

        assert_eq!(*seen.borrow(), vec![2, 3]);
        assert_eq!(state.get_selected(), Some(0));
    }

    #[test]
    fn render_is_noop_without_viewport_len() {
        let items = [1, 2, 3];
        let area = Rect::new(0, 0, 10, 2);
        let mut buf = Buffer::empty(area);

        let mut state_without_viewport: DirState<TableState> = DirState::default();
        state_without_viewport.select(Some(2), 0);
        let table_with_map_fn = VirtualizedTable::new(&items)
            .column_widths([Constraint::Length(3)])
            .map_fn(|idx, _| Row::new(vec![idx.to_string()]));
        StatefulWidget::render(table_with_map_fn, area, &mut buf, &mut state_without_viewport);
        assert_eq!(state_without_viewport.get_selected(), Some(2));
        assert_eq!(state_without_viewport.offset(), 0);
    }
}
