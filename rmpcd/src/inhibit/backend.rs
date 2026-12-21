use tracing::{debug, trace, warn};

pub(super) const APP_NAME: &str = "rmpcd";
pub(super) const REASON: &str = "Playing music";

pub(super) trait Backend {
    const NAME: &'static str;

    fn is_inhibited(&self) -> bool;

    async fn inhibit(&mut self) -> zbus::Result<()>;

    async fn un_inhibit(&mut self) -> zbus::Result<()>;
}

pub(super) async fn set_backend<B: Backend>(backend: &mut B, playing: bool) -> bool {
    match (playing, backend.is_inhibited()) {
        (true, false) => match backend.inhibit().await {
            Ok(()) => trace!(backend = B::NAME, "Idle inhibited"),
            Err(err) => debug!(err = ?err, backend = B::NAME, "Failed to inhibit idle"),
        },
        (false, true) => match backend.un_inhibit().await {
            Ok(()) => trace!(backend = B::NAME, "Idle inhibition released"),
            Err(err) => warn!(err = ?err, backend = B::NAME, "Failed to release idle inhibition"),
        },
        _ => {}
    }
    backend.is_inhibited()
}

#[cfg(test)]
mod tests {
    use super::{Backend, set_backend};

    struct MockBackend {
        inhibited: bool,
        inhibit_calls: usize,
        un_inhibit_calls: usize,
        fail_inhibit: bool,
        fail_un_inhibit: bool,
    }

    impl MockBackend {
        fn new(inhibited: bool) -> Self {
            Self {
                inhibited,
                inhibit_calls: 0,
                un_inhibit_calls: 0,
                fail_inhibit: false,
                fail_un_inhibit: false,
            }
        }
    }

    impl Backend for MockBackend {
        const NAME: &'static str = "mock";

        fn is_inhibited(&self) -> bool {
            self.inhibited
        }

        async fn inhibit(&mut self) -> zbus::Result<()> {
            self.inhibit_calls += 1;
            if self.fail_inhibit {
                return Err(zbus::Error::NameTaken);
            }
            self.inhibited = true;
            Ok(())
        }

        async fn un_inhibit(&mut self) -> zbus::Result<()> {
            self.un_inhibit_calls += 1;
            if self.fail_un_inhibit {
                return Err(zbus::Error::NameTaken);
            }
            self.inhibited = false;
            Ok(())
        }
    }

    #[tokio::test]
    async fn set_backend_enables_idle_inhibition_when_playback_starts() {
        let mut backend = MockBackend::new(false);

        let inhibited = set_backend(&mut backend, true).await;

        assert!(inhibited);
        assert_eq!(backend.inhibit_calls, 1);
        assert_eq!(backend.un_inhibit_calls, 0);
    }

    #[tokio::test]
    async fn set_backend_releases_idle_inhibition_when_playback_stops() {
        let mut backend = MockBackend::new(true);

        let inhibited = set_backend(&mut backend, false).await;

        assert!(!inhibited);
        assert_eq!(backend.inhibit_calls, 0);
        assert_eq!(backend.un_inhibit_calls, 1);
    }

    #[tokio::test]
    async fn set_backend_skips_calls_when_state_already_matches_playback() {
        let mut enabled = MockBackend::new(true);
        let mut disabled = MockBackend::new(false);

        let enabled_result = set_backend(&mut enabled, true).await;
        let disabled_result = set_backend(&mut disabled, false).await;

        assert!(enabled_result);
        assert!(!disabled_result);
        assert_eq!(enabled.inhibit_calls + enabled.un_inhibit_calls, 0);
        assert_eq!(disabled.inhibit_calls + disabled.un_inhibit_calls, 0);
    }

    #[tokio::test]
    async fn set_backend_preserves_uninhibited_state_when_inhibit_fails() {
        let mut backend = MockBackend::new(false);
        backend.fail_inhibit = true;

        let inhibited = set_backend(&mut backend, true).await;

        assert!(!inhibited);
        assert_eq!(backend.inhibit_calls, 1);
        assert_eq!(backend.un_inhibit_calls, 0);
    }

    #[tokio::test]
    async fn set_backend_preserves_inhibited_state_when_uninhibit_fails() {
        let mut backend = MockBackend::new(true);
        backend.fail_un_inhibit = true;

        let inhibited = set_backend(&mut backend, false).await;

        assert!(inhibited);
        assert_eq!(backend.inhibit_calls, 0);
        assert_eq!(backend.un_inhibit_calls, 1);
    }
}
