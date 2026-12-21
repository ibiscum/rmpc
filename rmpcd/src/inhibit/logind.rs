use zbus::{Connection, OwnedFd};

use super::backend::{APP_NAME, Backend, REASON};

#[zbus::proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait LoginManager {
    fn inhibit(&self, what: &str, who: &str, why: &str, mode: &str) -> zbus::Result<OwnedFd>;
}

#[derive(Default)]
struct LogindState {
    fd: Option<OwnedFd>,
}

impl LogindState {
    fn is_inhibited(&self) -> bool {
        self.fd.is_some()
    }

    fn set_inhibit_fd(&mut self, fd: OwnedFd) {
        self.fd = Some(fd);
    }

    fn clear_inhibit_fd(&mut self) {
        self.fd = None;
    }
}

pub(super) struct Logind {
    proxy: LoginManagerProxy<'static>,
    state: LogindState,
}

impl Logind {
    pub(super) async fn new() -> zbus::Result<Self> {
        let conn = Connection::system().await?;
        Ok(Self { proxy: LoginManagerProxy::new(&conn).await?, state: LogindState::default() })
    }
}

impl Backend for Logind {
    const NAME: &'static str = "org.freedesktop.login1";

    fn is_inhibited(&self) -> bool {
        self.state.is_inhibited()
    }

    async fn inhibit(&mut self) -> zbus::Result<()> {
        self.state.set_inhibit_fd(self.proxy.inhibit("idle", APP_NAME, REASON, "block").await?);
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn un_inhibit(&mut self) -> zbus::Result<()> {
        // logind inhibition is tied to the lifetime of the returned file descriptor.
        // Dropping it releases inhibition without a separate DBus "uninhibit" call.
        self.state.clear_inhibit_fd();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::File, os::fd::OwnedFd as StdOwnedFd};

    use super::LogindState;

    #[test]
    fn state_is_not_inhibited_by_default() {
        let state = LogindState::default();
        assert!(!state.is_inhibited());
    }

    #[test]
    fn state_becomes_inhibited_when_fd_is_set() {
        let mut state = LogindState::default();
        let fd: StdOwnedFd = File::open("/dev/null").expect("opening /dev/null should work").into();

        state.set_inhibit_fd(fd.into());

        assert!(state.is_inhibited());
    }

    #[test]
    fn state_clear_releases_inhibited_flag() {
        let mut state = LogindState::default();
        let fd: StdOwnedFd = File::open("/dev/null").expect("opening /dev/null should work").into();
        state.set_inhibit_fd(fd.into());

        state.clear_inhibit_fd();

        assert!(!state.is_inhibited());
    }
}
