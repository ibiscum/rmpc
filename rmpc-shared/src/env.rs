use std::{
    ffi::{OsStr, OsString},
    sync::LazyLock,
};

pub struct Env {
    #[cfg(feature = "test-impl")]
    vars: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, String>>>,
    #[cfg(feature = "test-impl")]
    lock: std::sync::Mutex<()>,
}

pub static ENV: LazyLock<Env> = LazyLock::new(|| Env {
    #[cfg(feature = "test-impl")]
    vars: std::sync::Arc::new(std::sync::Mutex::new(std::collections::HashMap::default())),
    #[cfg(feature = "test-impl")]
    lock: std::sync::Mutex::new(()),
});

#[cfg(not(feature = "test-impl"))]
impl Env {
    pub fn var<K: AsRef<OsStr>>(&self, key: K) -> Result<String, std::env::VarError> {
        std::env::var(key)
    }

    pub fn var_os<K: AsRef<OsStr>>(&self, key: K) -> Option<OsString> {
        std::env::var_os(key)
    }

    #[allow(clippy::needless_pass_by_value)]
    pub fn set(&self, _key: impl Into<String>, _value: impl Into<String>) {}

    pub fn clear(&self) {}

    pub fn remove(&self, _key: impl AsRef<str>) {}
}

#[allow(clippy::unwrap_used)]
#[cfg(feature = "test-impl")]
#[allow(clippy::missing_panics_doc)]
impl Env {
    pub fn var<K: AsRef<OsStr>>(&self, key: K) -> Result<String, std::env::VarError> {
        let Some(key) = key.as_ref().to_str() else {
            return Err(std::env::VarError::NotPresent);
        };

        self.vars.lock().unwrap().get(key).cloned().ok_or(std::env::VarError::NotPresent)
    }

    pub fn var_os<K: AsRef<OsStr>>(&self, key: K) -> Option<OsString> {
        key.as_ref()
            .to_str()
            .and_then(|v| self.vars.lock().unwrap().get(v).cloned())
            .map(|v| v.into())
    }

    pub fn set(&self, key: impl Into<String>, value: impl Into<String>) {
        self.vars.lock().unwrap().insert(key.into(), value.into());
    }

    pub fn clear(&self) {
        self.vars.lock().unwrap().clear();
    }

    pub fn remove(&self, key: impl AsRef<str>) {
        self.vars.lock().unwrap().remove(key.as_ref());
    }

    pub fn lock(&'_ self) -> std::sync::MutexGuard<'_, ()> {
        self.lock.lock().unwrap()
    }
}

#[cfg(all(test, feature = "test-impl"))]
mod tests {
    use super::ENV;

    #[test]
    fn var_and_var_os_reflect_present_and_missing_keys() {
        let _lock = ENV.lock();
        ENV.clear();
        ENV.set("KEY", "value");

        assert_eq!(ENV.var("KEY").ok().as_deref(), Some("value"));
        assert_eq!(ENV.var_os("KEY").as_deref(), Some(std::ffi::OsStr::new("value")));
        assert!(ENV.var("MISSING").is_err());
        assert!(ENV.var_os("MISSING").is_none());
    }

    #[test]
    fn remove_and_clear_delete_values() {
        let _lock = ENV.lock();
        ENV.clear();
        ENV.set("A", "1");
        ENV.set("B", "2");

        ENV.remove("A");
        assert!(ENV.var("A").is_err());
        assert_eq!(ENV.var("B").ok().as_deref(), Some("2"));

        ENV.clear();
        assert!(ENV.var("B").is_err());
    }

    #[test]
    fn lock_allows_serialized_mutation_scope() {
        let _guard = ENV.lock();
        ENV.clear();
        ENV.set("LOCKED", "ok");
        assert_eq!(ENV.var("LOCKED").ok().as_deref(), Some("ok"));
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_key_is_treated_as_not_present() {
        use std::{env::VarError, os::unix::ffi::OsStringExt};

        let _lock = ENV.lock();
        ENV.clear();

        let key = std::ffi::OsString::from_vec(vec![0xFF]);
        assert!(matches!(ENV.var(&key), Err(VarError::NotPresent)));
        assert!(ENV.var_os(&key).is_none());
    }
}
