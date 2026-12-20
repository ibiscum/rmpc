use std::{collections::HashMap, sync::Arc};

use itertools::Itertools;

use crate::{
    config::keys::{CommonAction, Key, KeyConfig},
    shared::keys::actions::Actions,
    ui::input::InputModeDiscriminants,
};

#[derive(Debug, Default)]
pub(super) struct KeyTreeNode {
    children: HashMap<Key, KeyTreeNode>,
    actions: Arc<Vec<Actions>>,
}

fn is_insert_mode_action(action: &CommonAction) -> bool {
    matches!(action, CommonAction::Close | CommonAction::Confirm)
}

impl KeyTreeNode {
    pub fn build_trie(cfg: &KeyConfig, mode: InputModeDiscriminants) -> Self {
        let mut root = KeyTreeNode::default();

        if matches!(mode, InputModeDiscriminants::Normal) {
            for seq in &cfg.global {
                root.insert(&seq.0.0, Actions::Global(seq.1.clone()));
            }
        }

        for seq in cfg.navigation.iter().filter(|(_, act)| {
            matches!(mode, InputModeDiscriminants::Normal) || is_insert_mode_action(act)
        }) {
            root.insert(&seq.0.0, Actions::Common(seq.1.clone()));
        }

        if matches!(mode, InputModeDiscriminants::Normal) {
            for seq in &cfg.queue {
                root.insert(&seq.0.0, Actions::Queue(seq.1.clone()));
            }
        }

        if matches!(mode, InputModeDiscriminants::Normal) {
            #[cfg(debug_assertions)]
            for seq in &cfg.logs {
                root.insert(&seq.0.0, Actions::Logs(*seq.1));
            }
        }

        root
    }

    pub fn get(&self, key: &Key) -> Option<&KeyTreeNode> {
        self.children.get(key)
    }

    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }

    pub fn action(&self) -> &Arc<Vec<Actions>> {
        &self.actions
    }

    fn insert(&mut self, keys: &[Key], action: Actions) {
        let mut node = self;
        for key in keys {
            node = node.children.entry(*key).or_default();
        }

        if !node.actions.is_empty() {
            log::warn!(
                actions:? = node.actions,
                action:?,
                seq = keys.iter().map(|k| k.to_string()).join("").as_str();
                "Multiple existing actions for key sequence"
            );
        }

        // Insert action to the final node in sequence.
        if let Some(actions) = Arc::get_mut(&mut node.actions) {
            actions.push(action);
        } else {
            // This should never happen since the trie is built from scratch on
            // initialization.
            log::warn!(
                seq = keys.iter().map(|k| k.to_string()).join("").as_str();
                "Failed to insert action for key sequence",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crossterm::event::{KeyCode, KeyModifiers};

    use super::*;
    use crate::config::keys::{CommonAction, GlobalAction, KeyConfig, QueueActions};

    fn k(ch: char) -> Key {
        Key { key: KeyCode::Char(ch), modifiers: KeyModifiers::NONE }
    }

    fn empty_config() -> KeyConfig {
        KeyConfig {
            global: HashMap::new(),
            navigation: HashMap::new(),
            albums: HashMap::new(),
            artists: HashMap::new(),
            directories: HashMap::new(),
            search: HashMap::new(),
            #[cfg(debug_assertions)]
            logs: HashMap::new(),
            queue: HashMap::new(),
        }
    }

    #[test]
    fn normal_mode_includes_global_and_queue_and_navigation() {
        let mut cfg = empty_config();
        cfg.global.insert(vec![k('g')].into(), GlobalAction::Quit);
        cfg.queue.insert(vec![k('q')].into(), QueueActions::Play);
        cfg.navigation.insert(vec![k('n')].into(), CommonAction::Down);

        let trie = KeyTreeNode::build_trie(&cfg, InputModeDiscriminants::Normal);

        let g_node = trie.get(&k('g')).expect("global key should be present");
        assert!(matches!(g_node.action().as_slice(), [Actions::Global(GlobalAction::Quit)]));

        let q_node = trie.get(&k('q')).expect("queue key should be present");
        assert!(matches!(q_node.action().as_slice(), [Actions::Queue(QueueActions::Play)]));

        let n_node = trie.get(&k('n')).expect("navigation key should be present");
        assert!(matches!(n_node.action().as_slice(), [Actions::Common(CommonAction::Down)]));
    }

    #[test]
    fn insert_mode_includes_only_insert_mode_navigation_actions() {
        let mut cfg = empty_config();
        cfg.global.insert(vec![k('g')].into(), GlobalAction::Quit);
        cfg.queue.insert(vec![k('q')].into(), QueueActions::Play);
        cfg.navigation.insert(vec![k('c')].into(), CommonAction::Close);
        cfg.navigation.insert(vec![k('f')].into(), CommonAction::Confirm);
        cfg.navigation.insert(vec![k('d')].into(), CommonAction::Down);

        let trie = KeyTreeNode::build_trie(&cfg, InputModeDiscriminants::Insert);

        assert!(trie.get(&k('g')).is_none(), "global actions should not be in insert trie");
        assert!(trie.get(&k('q')).is_none(), "queue actions should not be in insert trie");

        let c_node = trie.get(&k('c')).expect("close should be present in insert trie");
        assert!(matches!(c_node.action().as_slice(), [Actions::Common(CommonAction::Close)]));

        let f_node = trie.get(&k('f')).expect("confirm should be present in insert trie");
        assert!(matches!(f_node.action().as_slice(), [Actions::Common(CommonAction::Confirm)]));

        assert!(trie.get(&k('d')).is_none(), "non-insert navigation action should be excluded");
    }

    #[test]
    fn overlapping_sequences_accumulate_actions_on_same_node() {
        let mut cfg = empty_config();
        cfg.global.insert(vec![k('x')].into(), GlobalAction::Quit);
        cfg.queue.insert(vec![k('x')].into(), QueueActions::Play);

        let trie = KeyTreeNode::build_trie(&cfg, InputModeDiscriminants::Normal);
        let node = trie.get(&k('x')).expect("overlapping key should be present");
        let actions = node.action();

        assert_eq!(actions.len(), 2);
        assert!(actions.iter().any(|a| matches!(a, Actions::Global(GlobalAction::Quit))));
        assert!(actions.iter().any(|a| matches!(a, Actions::Queue(QueueActions::Play))));
    }

    #[test]
    fn root_and_leaf_empty_contract_holds() {
        let mut cfg = empty_config();
        cfg.navigation.insert(vec![k('a'), k('b')].into(), CommonAction::Down);

        let trie = KeyTreeNode::build_trie(&cfg, InputModeDiscriminants::Normal);
        assert!(!trie.is_empty(), "root should have children");

        let a = trie.get(&k('a')).expect("first node should exist");
        assert!(!a.is_empty(), "intermediate node should have children");
        assert!(a.action().is_empty(), "intermediate node should not have action");

        let b = a.get(&k('b')).expect("leaf node should exist");
        assert!(b.is_empty(), "leaf should have no children");
        assert!(matches!(b.action().as_slice(), [Actions::Common(CommonAction::Down)]));
    }
}
