use tracing::warn;

use self::{
    backend::{Backend, set_backend},
    logind::Logind,
    screensaver::ScreenSaver,
};

mod backend;
mod logind;
mod screensaver;

pub struct IdleInhibitor {
    screensaver: Option<ScreenSaver>,
    logind: Option<Logind>,
}

impl IdleInhibitor {
    pub fn disabled() -> Self {
        Self { screensaver: None, logind: None }
    }

    pub async fn new() -> Self {
        let (screensaver, logind) = tokio::join!(ScreenSaver::new(), Logind::new());
        let inhibitor = Self {
            screensaver: screensaver.inspect_err(log_unavailable::<ScreenSaver>).ok(),
            logind: logind.inspect_err(log_unavailable::<Logind>).ok(),
        };

        if !inhibitor.is_enabled() {
            warn!("No idle inhibition backend available, idle inhibition is disabled");
        }

        inhibitor
    }

    fn is_enabled(&self) -> bool {
        self.screensaver.is_some() || self.logind.is_some()
    }

    pub async fn set(&mut self, playing: bool) {
        if !self.is_enabled() {
            return;
        }

        let any_inhibited = set_backends(self.screensaver.as_mut(), self.logind.as_mut(), playing).await;

        if playing && !any_inhibited {
            warn!("Failed to inhibit idle, no backend accepted the request");
        }
    }
}

async fn set_backends<S: Backend, L: Backend>(
    screensaver: Option<&mut S>,
    logind: Option<&mut L>,
    playing: bool,
) -> bool {
    let mut any_inhibited = false;
    if let Some(backend) = screensaver {
        any_inhibited |= set_backend(backend, playing).await;
    }
    if let Some(backend) = logind {
        any_inhibited |= set_backend(backend, playing).await;
    }
    any_inhibited
}

fn log_unavailable<B: Backend>(err: &zbus::Error) {
    warn!(err = ?err, backend = B::NAME, "Idle inhibition backend unavailable");
}

#[cfg(test)]
mod tests {
    use super::{Backend, IdleInhibitor, set_backends};

    struct MockBackend {
        inhibited: bool,
        fail_inhibit: bool,
        fail_un_inhibit: bool,
    }

    impl MockBackend {
        fn new(inhibited: bool) -> Self {
            Self { inhibited, fail_inhibit: false, fail_un_inhibit: false }
        }
    }

    impl Backend for MockBackend {
        const NAME: &'static str = "mock";

        fn is_inhibited(&self) -> bool {
            self.inhibited
        }

        async fn inhibit(&mut self) -> zbus::Result<()> {
            if self.fail_inhibit {
                return Err(zbus::Error::NameTaken);
            }
            self.inhibited = true;
            Ok(())
        }

        async fn un_inhibit(&mut self) -> zbus::Result<()> {
            if self.fail_un_inhibit {
                return Err(zbus::Error::NameTaken);
            }
            self.inhibited = false;
            Ok(())
        }
    }

    #[tokio::test]
    async fn disabled_inhibitor_set_is_noop() {
        let mut inhibitor = IdleInhibitor::disabled();
        inhibitor.set(true).await;
        inhibitor.set(false).await;
    }

    #[tokio::test]
    async fn set_backends_returns_false_when_no_backends_are_available() {
        let any_inhibited = set_backends::<MockBackend, MockBackend>(None, None, true).await;
        assert_eq!(any_inhibited, false);
    }

    #[tokio::test]
    async fn set_backends_aggregates_inhibited_state_across_backends() {
        let mut first = MockBackend::new(false);
        let mut second = MockBackend::new(false);

        let any_inhibited = set_backends(Some(&mut first), Some(&mut second), true).await;

        assert_eq!(any_inhibited, true);
        assert_eq!(first.is_inhibited(), true);
        assert_eq!(second.is_inhibited(), true);
    }

    #[tokio::test]
    async fn set_backends_returns_false_when_inhibit_fails_everywhere() {
        let mut first = MockBackend::new(false);
        first.fail_inhibit = true;
        let mut second = MockBackend::new(false);
        second.fail_inhibit = true;

        let any_inhibited = set_backends(Some(&mut first), Some(&mut second), true).await;

        assert_eq!(any_inhibited, false);
        assert_eq!(first.is_inhibited(), false);
        assert_eq!(second.is_inhibited(), false);
    }
}
