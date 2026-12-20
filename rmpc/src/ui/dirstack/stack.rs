use std::collections::HashMap;

use super::{DirStackItem, dir::Dir, state::DirState};
use crate::ui::dirstack::{ScrollingState, path::Path};

#[derive(Debug)]
pub struct DirStack<T, S>
where
    T: std::fmt::Debug + DirStackItem + Clone + Send,
    S: ScrollingState + std::fmt::Debug + Default,
{
    path: Path,
    dirs: HashMap<Path, Dir<T, S>>,
    empty: Dir<T, S>,
}

impl<T, S> Default for DirStack<T, S>
where
    T: std::fmt::Debug + DirStackItem + Clone + Send,
    S: ScrollingState + std::fmt::Debug + Default,
{
    fn default() -> Self {
        DirStack::new(Vec::default())
    }
}

#[allow(dead_code)]
impl<T, S> DirStack<T, S>
where
    T: std::fmt::Debug + DirStackItem + Clone + Send,
    S: ScrollingState + std::fmt::Debug + Default,
{
    pub fn new(root: Vec<T>) -> Self {
        let mut result =
            Self { dirs: HashMap::new(), path: Path::new(), empty: Dir::new(Vec::new()) };

        result.dirs.insert(result.path.clone(), Dir::new(root));
        result
    }

    pub fn len(&self) -> usize {
        self.dirs.len()
    }

    pub fn get(&self, path: &Path) -> Option<&Dir<T, S>> {
        self.dirs.get(path)
    }

    pub fn get_ensure(&mut self, path: Path) -> &mut Dir<T, S> {
        self.dirs.entry(path).or_default()
    }

    pub fn contained_paths(&self) -> impl Iterator<Item = &Path> {
        self.dirs.keys()
    }

    pub fn entries(&self) -> impl Iterator<Item = (&Path, &Dir<T, S>)> {
        self.dirs.iter()
    }

    pub fn current(&self) -> &Dir<T, S> {
        self.dirs.get(&self.path).unwrap_or(&self.empty)
    }

    pub fn current_mut(&mut self) -> &mut Dir<T, S> {
        self.dirs.get_mut(&self.path).unwrap_or(&mut self.empty)
    }

    pub fn previous(&self) -> Option<&Dir<T, S>> {
        // If path is empty, meaning we are at root, there is no previous
        // directory...
        if self.path.is_empty() {
            None
        } else {
            let mut path = self.path.clone();
            path.pop();
            self.dirs.get(&path)
        }
    }

    pub fn previous_mut(&mut self) -> Option<&mut Dir<T, S>> {
        // If path is empty, meaning we are at root, there is no previous
        // directory...
        if self.path.is_empty() {
            None
        } else {
            let mut path = self.path.clone();
            path.pop();
            self.dirs.get_mut(&path)
        }
    }

    pub fn next(&self) -> Option<&Dir<T, S>> {
        self.next_path().and_then(|path| self.dirs.get(&path))
    }

    pub fn next_mut(&mut self) -> Option<&mut Dir<T, S>> {
        self.next_path().and_then(|path| self.dirs.get_mut(&path))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn next_path(&self) -> Option<Path> {
        self.current().selected().map(DirStackItem::as_path).map(|current| self.path.join(current))
    }

    // Returns items of the directory that is pointed to by the currently
    // selected item if any
    pub fn next_dir_items(&self) -> Option<&Vec<T>> {
        self.next_path().and_then(|path| self.dirs.get(&path).map(|d| &d.items))
    }

    pub fn insert(&mut self, path: Path, items: Vec<T>) {
        let mut new_state = DirState::default();
        if !items.is_empty() {
            new_state.select(Some(0), 0);
        }
        new_state.set_content_len(Some(items.len()));

        self.dirs.insert(path, Dir::new_with_state(items, new_state));
    }

    pub fn insert_or_append(&mut self, path: Path, items: Vec<T>) {
        if let Some(existing) = self.dirs.get_mut(&path) {
            let was_empty = existing.items.is_empty();
            existing.items.extend(items);
            existing.state.set_content_len(Some(existing.items.len()));
            if was_empty && !existing.items.is_empty() {
                existing.state.select(Some(0), 0);
            }
        } else {
            let mut new_state = DirState::default();
            if !items.is_empty() {
                new_state.select(Some(0), 0);
            }
            new_state.set_content_len(Some(items.len()));

            self.dirs.insert(path, Dir::new_with_state(items, new_state));
        }
    }

    pub fn enter(&mut self) {
        if let Some(next_path) = self.next_path() {
            self.path = next_path;
            // Ensure that the new path exists even if empty - it might get
            // filled asynchronously
            if !self.dirs.contains_key(&self.path) {
                self.dirs.insert(self.path.clone(), Dir::default());
            }
        } else {
            log::error!(stack:? = self; "Cannot enter because next path is not available");
        }
    }

    pub fn leave(&mut self) -> bool {
        if self.path.is_empty() {
            false
        } else {
            self.path.pop();
            true
        }
    }

    /// Moves the cursor to `path`, whose last segment is the item to select.
    /// Every level on the way must already be loaded.
    pub fn select_path(&mut self, path: &Path, scrolloff: usize) -> bool {
        let Some(indices) = self.indices_of(path) else {
            return false;
        };

        let viewport_len = self.current().state.viewport_len();
        while self.leave() {}
        for (depth, idx) in indices.into_iter().enumerate() {
            if depth > 0 {
                self.enter();
            }
            let current = self.current_mut();
            current.state.set_content_len(Some(current.items.len()));
            current.state.set_viewport_len(viewport_len);
            current.select_idx(idx, scrolloff);
        }
        true
    }

    fn indices_of(&self, path: &Path) -> Option<Vec<usize>> {
        let (item, dirs) = path.as_slice().split_last()?;
        let mut level = Path::new();
        let mut indices = Vec::with_capacity(path.len());
        for dir in dirs {
            let items = &self.get(&level)?.items;
            indices.push(items.iter().position(|it| !it.is_file() && it.as_path() == dir)?);
            level.push(dir);
        }
        indices.push(self.get(&level)?.items.iter().position(|it| it.as_path() == item)?);
        Some(indices)
    }
}

#[cfg(test)]
mod tests {
    mod new {
        use ratatui::widgets::ListState;

        use crate::ui::dirstack::DirStack;

        #[test]
        fn creates_with_correct_current() {
            let input = vec!["test".to_owned()];

            let result: DirStack<String, ListState> = DirStack::new(input.clone());

            assert_eq!(result.current().items, input);
        }

        #[test]
        fn selects_none_when_input_is_empty() {
            let input = Vec::new();

            let result: DirStack<String, ListState> = DirStack::new(input.clone());

            assert_eq!(result.current().selected(), None);
        }

        #[test]
        fn selects_first_when_input_is_not_empty() {
            let input = vec!["test".to_owned(), "test2".to_owned(), "test3".to_owned()];

            let result: DirStack<String, ListState> = DirStack::new(input.clone());

            assert_eq!(result.current().selected(), Some("test".to_owned()).as_ref());
        }
    }

    mod next_path {
        use ratatui::widgets::ListState;

        use crate::ui::dirstack::{DirStack, Path};

        #[test]
        fn returns_none_when_nothing_is_selected() {
            let input = vec!["test".to_owned(), "test2".to_owned(), "test3".to_owned()];
            let mut subject: DirStack<String, ListState> = DirStack::new(input.clone());
            subject.current_mut().state.select(None, 0);

            let result = subject.next_path();

            assert_eq!(result, None);
        }

        #[test]
        fn returns_correct_path() {
            let level1 = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
            let mut subject: DirStack<String, ListState> = DirStack::new(level1.clone());
            subject.current_mut().state.select(Some(1), 0);
            subject.enter();
            let level2 = vec!["d".to_owned(), "e".to_owned(), "f".to_owned()];
            subject.insert("b".into(), level2);
            subject.current_mut().state.select(Some(2), 0);

            let result = subject.next_path();

            assert_eq!(result, Some(Path::from(["b", "f"])));
        }
    }

    mod leave {
        use ratatui::widgets::ListState;

        use crate::ui::dirstack::{DirStack, Path};

        #[test]
        fn enter_and_leave_alters_path_correctly() {
            let mut subject: DirStack<String, ListState> = DirStack::new(vec!["first".to_owned()]);
            subject.insert("first".into(), vec!["second".to_owned()]);
            subject.insert(["first", "second"].into(), vec!["third".to_owned()]);
            subject.insert(["first", "second", "third"].into(), vec!["fourth".to_owned()]);

            assert_eq!(subject.path(), &Path::new());

            subject.current_mut().select_idx(0, 0);
            subject.enter();
            assert_eq!(subject.path(), &Path::from(["first"]));

            subject.current_mut().select_idx(0, 0);
            subject.enter();
            assert_eq!(subject.path(), &Path::from(["first", "second"]));

            subject.current_mut().select_idx(0, 0);
            subject.enter();
            assert_eq!(subject.path(), &Path::from(["first", "second", "third"]));

            subject.leave();
            assert_eq!(subject.path(), &Path::from(["first", "second"]));
        }

        #[test]
        fn returns_false_on_root() {
            let mut val: DirStack<String, ListState> = DirStack::new(Vec::new());
            assert!(!val.leave());
        }
    }

    mod select_path {
        use ratatui::widgets::ListState;
        use rmpc_mpd::commands::Song;

        use crate::ui::{
            dir_or_song::DirOrSong,
            dirstack::{DirStack, DirStackItem, Path},
        };

        fn dir(name: &str) -> DirOrSong {
            DirOrSong::name_only(name.to_owned())
        }

        fn song(file: &str) -> DirOrSong {
            DirOrSong::Song(Song { file: file.to_owned(), ..Default::default() })
        }

        fn stack() -> DirStack<DirOrSong, ListState> {
            let mut stack = DirStack::new(vec![dir("a"), dir("b")]);
            stack.insert(["b"].into(), vec![dir("c"), dir("d")]);
            stack.insert(["b", "d"].into(), vec![song("b/d/1"), song("b/d/2")]);
            stack
        }

        fn selected(stack: &DirStack<DirOrSong, ListState>) -> Option<&str> {
            stack.current().selected().map(DirStackItem::as_path)
        }

        #[test]
        fn selects_every_level_on_the_way() {
            let mut stack = stack();

            assert!(stack.select_path(&["b", "d", "b/d/2"].into(), 0));

            assert_eq!(stack.path(), &Path::from(["b", "d"]));
            assert_eq!(selected(&stack), Some("b/d/2"));
            assert_eq!(stack.previous().and_then(|dir| dir.selected_idx()), Some(1));
            assert_eq!(stack.get(&Path::new()).and_then(|dir| dir.selected_idx()), Some(1));
        }

        #[test]
        fn leaves_position_untouched_on_a_miss() {
            let mut stack = stack();
            stack.current_mut().select_idx(1, 0);
            stack.enter();

            assert!(!stack.select_path(&["b", "d", "b/d/3"].into(), 0));
            assert!(!stack.select_path(&["b", "x", "b/x/1"].into(), 0));

            assert_eq!(stack.path(), &Path::from(["b"]));
            assert_eq!(selected(&stack), Some("c"));
        }

        #[test]
        fn enters_only_dirs() {
            let mut stack: DirStack<DirOrSong, ListState> =
                DirStack::new(vec![song("x"), dir("x")]);
            stack.insert(["x"].into(), vec![song("x/1")]);

            assert!(stack.select_path(&["x", "x/1"].into(), 0));

            assert_eq!(stack.previous().and_then(|dir| dir.selected_idx()), Some(1));
        }

        #[test]
        fn carries_the_viewport_to_every_level() {
            let mut stack = stack();
            stack.current_mut().state.set_viewport_len(Some(7));

            assert!(stack.select_path(&["b", "d", "b/d/2"].into(), 0));

            assert_eq!(stack.current().state.viewport_len(), Some(7));
        }
    }

    mod insert_or_append {
        use ratatui::widgets::ListState;

        use crate::ui::dirstack::{DirStack, Path};

        #[test]
        fn selects_first_when_appending_to_existing_empty_dir() {
            let mut stack: DirStack<String, ListState> = DirStack::new(Vec::new());
            stack.insert(Path::from(["a"]), Vec::new());

            stack.insert_or_append(Path::from(["a"]), vec!["x".to_owned(), "y".to_owned()]);

            let dir = stack.get(&Path::from(["a"])).expect("dir should exist");
            assert_eq!(dir.selected_idx(), Some(0));
            assert_eq!(dir.items, vec!["x".to_owned(), "y".to_owned()]);
        }

        #[test]
        fn keeps_selection_when_appending_to_existing_non_empty_dir() {
            let mut stack: DirStack<String, ListState> = DirStack::new(Vec::new());
            stack.insert(Path::from(["a"]), vec!["x".to_owned()]);
            stack
                .get_ensure(Path::from(["a"]))
                .state
                .select(Some(0), 0);

            stack.insert_or_append(Path::from(["a"]), vec!["y".to_owned(), "z".to_owned()]);

            let dir = stack.get(&Path::from(["a"])).expect("dir should exist");
            assert_eq!(dir.selected_idx(), Some(0));
            assert_eq!(dir.items, vec!["x".to_owned(), "y".to_owned(), "z".to_owned()]);
        }

        #[test]
        fn creates_missing_path_with_first_selected() {
            let mut stack: DirStack<String, ListState> = DirStack::new(Vec::new());

            stack.insert_or_append(Path::from(["a"]), vec!["x".to_owned()]);

            let dir = stack.get(&Path::from(["a"])).expect("dir should exist");
            assert_eq!(dir.selected_idx(), Some(0));
            assert_eq!(dir.items, vec!["x".to_owned()]);
        }
    }

    mod helper_methods {
        use std::collections::BTreeSet;

        use ratatui::widgets::ListState;

        use crate::ui::dirstack::{DirStack, Path};

        #[test]
        fn get_ensure_creates_missing_dir() {
            let mut stack: DirStack<String, ListState> = DirStack::new(Vec::new());
            stack.get_ensure(Path::from(["a"]));

            assert!(stack.get(&Path::from(["a"])).is_some());
        }

        #[test]
        fn contained_paths_and_entries_include_inserted_paths() {
            let mut stack: DirStack<String, ListState> = DirStack::new(vec!["root".to_owned()]);
            stack.insert(Path::from(["a"]), vec!["x".to_owned()]);

            let paths = stack.contained_paths().cloned().collect::<BTreeSet<_>>();
            assert!(paths.contains(&Path::new()));
            assert!(paths.contains(&Path::from(["a"])));

            let entry_paths = stack.entries().map(|(p, _)| p.clone()).collect::<BTreeSet<_>>();
            assert_eq!(entry_paths, paths);
        }

        #[test]
        fn next_and_next_mut_and_next_dir_items_follow_selected_path() {
            let mut stack: DirStack<String, ListState> =
                DirStack::new(vec!["a".to_owned(), "b".to_owned()]);
            stack.insert(Path::from(["b"]), vec!["b1".to_owned(), "b2".to_owned()]);
            stack.current_mut().select_idx(1, 0);

            assert_eq!(stack.next().expect("next should exist").items, vec!["b1", "b2"]);
            assert_eq!(stack.next_dir_items().expect("next dir items should exist").len(), 2);

            stack
                .next_mut()
                .expect("next mutable dir should exist")
                .items
                .push("b3".to_owned());
            assert_eq!(stack.next().expect("next should exist").items.len(), 3);
        }

        #[test]
        fn previous_mut_updates_parent_after_enter() {
            let mut stack: DirStack<String, ListState> = DirStack::new(vec!["a".to_owned()]);
            stack.insert(Path::from(["a"]), vec!["x".to_owned()]);
            stack.current_mut().select_idx(0, 0);
            stack.enter();

            stack
                .previous_mut()
                .expect("previous should exist")
                .items
                .push("b".to_owned());

            assert_eq!(stack.get(&Path::new()).expect("root should exist").items, vec!["a", "b"]);
        }
    }
}
