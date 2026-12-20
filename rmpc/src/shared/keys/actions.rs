#[cfg(debug_assertions)]
use crate::config::keys::LogsActions;
use crate::config::keys::{CommonAction, GlobalAction, QueueActions};

#[derive(Debug, Clone)]
pub enum Actions {
    Global(GlobalAction),
    Common(CommonAction),
    Queue(QueueActions),
    #[cfg(debug_assertions)]
    Logs(LogsActions),
}

impl From<GlobalAction> for Actions {
    fn from(value: GlobalAction) -> Self {
        Actions::Global(value)
    }
}

impl From<CommonAction> for Actions {
    fn from(value: CommonAction) -> Self {
        Actions::Common(value)
    }
}

impl From<QueueActions> for Actions {
    fn from(value: QueueActions) -> Self {
        Actions::Queue(value)
    }
}

#[cfg(debug_assertions)]
impl From<LogsActions> for Actions {
    fn from(value: LogsActions) -> Self {
        Actions::Logs(value)
    }
}

impl Actions {
    pub fn as_global(&self) -> Option<&GlobalAction> {
        if let Actions::Global(action) = self { Some(action) } else { None }
    }

    pub fn as_common(&self) -> Option<&CommonAction> {
        if let Actions::Common(action) = self { Some(action) } else { None }
    }

    pub fn as_queue(&self) -> Option<&QueueActions> {
        if let Actions::Queue(action) = self { Some(action) } else { None }
    }

    #[cfg(debug_assertions)]
    pub fn as_logs(&self) -> Option<&LogsActions> {
        if let Actions::Logs(action) = self { Some(action) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::keys::{CommonAction, GlobalAction, QueueActions};

    use super::Actions;

    #[test]
    fn from_global_action_creates_global_variant() {
        let action = Actions::from(GlobalAction::Quit);
        assert!(matches!(action, Actions::Global(GlobalAction::Quit)));
    }

    #[test]
    fn from_common_action_creates_common_variant() {
        let action = Actions::from(CommonAction::Down);
        assert!(matches!(action, Actions::Common(CommonAction::Down)));
    }

    #[test]
    fn from_queue_action_creates_queue_variant() {
        let action = Actions::from(QueueActions::Play);
        assert!(matches!(action, Actions::Queue(QueueActions::Play)));
    }

    #[test]
    fn accessors_return_some_only_for_matching_variant() {
        let global = Actions::from(GlobalAction::Quit);
        assert!(global.as_global().is_some());
        assert!(global.as_common().is_none());
        assert!(global.as_queue().is_none());

        let common = Actions::from(CommonAction::Down);
        assert!(common.as_global().is_none());
        assert!(common.as_common().is_some());
        assert!(common.as_queue().is_none());

        let queue = Actions::from(QueueActions::Play);
        assert!(queue.as_global().is_none());
        assert!(queue.as_common().is_none());
        assert!(queue.as_queue().is_some());
    }

    #[cfg(debug_assertions)]
    #[test]
    fn logs_variant_roundtrips_with_accessor() {
        use crate::config::keys::LogsActions;

        let action = Actions::from(LogsActions::Clear);
        assert!(matches!(action, Actions::Logs(LogsActions::Clear)));
        assert!(action.as_logs().is_some());
    }
}
