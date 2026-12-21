use zbus::Connection;

use super::backend::{APP_NAME, Backend, REASON};

#[zbus::proxy(
    interface = "org.freedesktop.ScreenSaver",
    default_service = "org.freedesktop.ScreenSaver",
    default_path = "/org/freedesktop/ScreenSaver"
)]
trait ScreenSaverInterface {
    fn inhibit(&self, application_name: &str, reason_for_inhibit: &str) -> zbus::Result<u32>;
    fn un_inhibit(&self, cookie: u32) -> zbus::Result<()>;
}

#[derive(Default)]
struct ScreenSaverState {
    cookie: Option<u32>,
}

impl ScreenSaverState {
    fn is_inhibited(&self) -> bool {
        self.cookie.is_some()
    }

    fn cookie(&self) -> Option<u32> {
        self.cookie
    }

    fn set_cookie(&mut self, cookie: u32) {
        self.cookie = Some(cookie);
    }

    fn clear_cookie(&mut self) {
        self.cookie = None;
    }
}

pub(super) struct ScreenSaver {
    proxy: ScreenSaverInterfaceProxy<'static>,
    state: ScreenSaverState,
}

impl ScreenSaver {
    pub(super) async fn new() -> zbus::Result<Self> {
        let conn = Connection::session().await?;
        Ok(Self { proxy: ScreenSaverInterfaceProxy::new(&conn).await?, state: ScreenSaverState::default() })
    }
}

impl Backend for ScreenSaver {
    const NAME: &'static str = "org.freedesktop.ScreenSaver";

    fn is_inhibited(&self) -> bool {
        self.state.is_inhibited()
    }

    async fn inhibit(&mut self) -> zbus::Result<()> {
        self.state.set_cookie(self.proxy.inhibit(APP_NAME, REASON).await?);
        Ok(())
    }

    async fn un_inhibit(&mut self) -> zbus::Result<()> {
        if let Some(cookie) = self.state.cookie() {
            self.proxy.un_inhibit(cookie).await?;
            self.state.clear_cookie();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::ScreenSaverState;

    #[test]
    fn state_is_not_inhibited_by_default() {
        let state = ScreenSaverState::default();
        assert_eq!(state.is_inhibited(), false);
        assert_eq!(state.cookie(), None);
    }

    #[test]
    fn state_tracks_cookie_when_set() {
        let mut state = ScreenSaverState::default();
        state.set_cookie(42);

        assert_eq!(state.is_inhibited(), true);
        assert_eq!(state.cookie(), Some(42));
    }

    #[test]
    fn state_remains_inhibited_until_cookie_is_cleared() {
        let mut state = ScreenSaverState::default();
        state.set_cookie(42);

        assert_eq!(state.is_inhibited(), true);
        assert_eq!(state.cookie(), Some(42));

        state.clear_cookie();
        assert_eq!(state.is_inhibited(), false);
        assert_eq!(state.cookie(), None);
    }
}
