use std::{ops::Not, sync::Arc};

#[cfg(debug_assertions)]
use crate::config::keys::LogsActions;
use crate::{
    config::keys::{CommonAction, GlobalAction, QueueActions},
    shared::keys::actions::Actions,
};

#[derive(Debug)]
pub struct ActionEvent {
    pub actions: Arc<Vec<Actions>>,
    already_handled: bool,
}

impl From<Arc<Vec<Actions>>> for ActionEvent {
    fn from(value: Arc<Vec<Actions>>) -> Self {
        Self { actions: value, already_handled: false }
    }
}

impl ActionEvent {
    /// Marks this event as not handled so another claim attempt can be made.
    pub fn abandon(&mut self) {
        self.already_handled = false;
    }

    pub fn claim_global(&mut self) -> Option<&GlobalAction> {
        let result = self
            .already_handled
            .not()
            .then(|| self.actions.iter().find_map(|act| act.as_global()))
            .flatten();
        if result.is_some() {
            self.already_handled = true;
        }
        result
    }

    pub fn claim_common(&mut self) -> Option<&CommonAction> {
        let result = self
            .already_handled
            .not()
            .then(|| self.actions.iter().find_map(|act| act.as_common()))
            .flatten();
        if result.is_some() {
            self.already_handled = true;
        }
        result
    }

    pub fn claim_queue(&mut self) -> Option<&QueueActions> {
        let result = self
            .already_handled
            .not()
            .then(|| self.actions.iter().find_map(|act| act.as_queue()))
            .flatten();
        if result.is_some() {
            self.already_handled = true;
        }
        result
    }

    #[cfg(debug_assertions)]
    pub fn claim_logs(&mut self) -> Option<&LogsActions> {
        let result = self
            .already_handled
            .not()
            .then(|| self.actions.iter().find_map(|act| act.as_logs()))
            .flatten();
        if result.is_some() {
            self.already_handled = true;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{
        config::keys::{CommonAction, GlobalAction, QueueActions},
        shared::keys::actions::Actions,
    };

    use super::ActionEvent;

    #[test]
    fn claim_sets_handled_and_blocks_further_claims_until_abandon() {
        let actions = Arc::new(vec![Actions::from(GlobalAction::Quit)]);
        let mut event = ActionEvent::from(actions);

        assert!(matches!(event.claim_global(), Some(GlobalAction::Quit)));
        assert!(event.claim_common().is_none());
        assert!(event.claim_queue().is_none());

        event.abandon();
        assert!(matches!(event.claim_global(), Some(GlobalAction::Quit)));
    }

    #[test]
    fn no_match_does_not_mark_as_handled() {
        let actions = Arc::new(vec![Actions::from(CommonAction::Down)]);
        let mut event = ActionEvent::from(actions);

        assert!(event.claim_global().is_none());
        assert!(matches!(event.claim_common(), Some(CommonAction::Down)));
    }

    #[test]
    fn returns_first_matching_action_in_order() {
        let actions = Arc::new(vec![
            Actions::from(CommonAction::Down),
            Actions::from(CommonAction::Up),
        ]);
        let mut event = ActionEvent::from(actions);

        assert!(matches!(event.claim_common(), Some(CommonAction::Down)));
    }

    #[test]
    fn cross_category_claim_is_blocked_after_first_success() {
        let actions = Arc::new(vec![
            Actions::from(CommonAction::Down),
            Actions::from(QueueActions::Play),
        ]);
        let mut event = ActionEvent::from(actions);

        assert!(matches!(event.claim_common(), Some(CommonAction::Down)));
        assert!(event.claim_queue().is_none());
    }
}
