use std::path::{Path, PathBuf};

use crate::{
    env::ENV,
    paths::utils::{env_var_expand, tilde_expand},
};

#[cfg(debug_assertions)]
const CONFIG_NAME: &str = "config.debug.ron";
#[cfg(not(debug_assertions))]
const CONFIG_NAME: &str = "config.ron";
const CRATE_NAME: &str = "rmpc";

pub fn home_dir() -> Option<PathBuf> {
    ENV.var_os("HOME").filter(|home| !home.is_empty()).map(PathBuf::from)
}

#[cfg(all(test, feature = "test-impl"))]
mod tests {
    use std::{
        path::{Path, PathBuf},
        time::{SystemTime, UNIX_EPOCH},
    };

    use crate::{env::ENV, paths::*};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time should move forward")
            .as_nanos();
        std::env::temp_dir().join(format!("rmpc-shared-{label}-{}-{nanos}", std::process::id()))
    }

    #[test]
    fn top_level_dirs_respect_env_and_fallbacks() {
        let _lock = ENV.lock();
        ENV.clear();

        let root = unique_temp_dir("dirs");
        let cfg = root.join("cfg");
        let data = root.join("data");
        let cache = root.join("cache");
        let runtime = root.join("runtime");
        let home = root.join("home");

        ENV.set("XDG_CONFIG_HOME", cfg.to_string_lossy().to_string());
        ENV.set("XDG_DATA_HOME", data.to_string_lossy().to_string());
        ENV.set("XDG_CACHE_HOME", cache.to_string_lossy().to_string());
        ENV.set("XDG_RUNTIME_DIR", runtime.to_string_lossy().to_string());
        ENV.set("HOME", home.to_string_lossy().to_string());

        assert_eq!(home_dir(), Some(home.clone()));
        assert_eq!(config_dir(), Some(cfg.clone()));
        assert_eq!(data_dir(), Some(data.clone()));
        assert_eq!(cache_dir(), Some(cache.clone()));
        assert_eq!(runtime_dir(), Some(runtime.clone()));
        assert_eq!(rmpc_config_dir(), Some(cfg.join("rmpc")));
        assert_eq!(rmpcd_config_dir(), Some(cfg.join("rmpcd")));
        assert_eq!(rmpcd_data_dir(), Some(data.join("rmpcd")));
        assert_eq!(rmpcd_cache_dir(), Some(cache.join("rmpcd")));
    }

    #[test]
    fn config_paths_prefers_cli_arg_and_otherwise_uses_standard_locations() {
        let _lock = ENV.lock();
        ENV.clear();

        let cli = PathBuf::from("/tmp/custom.ron");
        assert_eq!(config_paths(Some(&cli)), vec![cli]);

        let root = unique_temp_dir("config-paths");
        let cfg = root.join("cfg");
        let home = root.join("home");
        ENV.set("XDG_CONFIG_HOME", cfg.to_string_lossy().to_string());
        ENV.set("HOME", home.to_string_lossy().to_string());

        let paths = config_paths(None);
        assert_eq!(paths[0], cfg.join("rmpc").join(CONFIG_NAME));
        assert_eq!(paths[1], home.join(CRATE_NAME).join(CONFIG_NAME));
    }

    #[test]
    fn xdg_relative_paths_fallback_and_runtime_rejects_non_absolute() {
        let _lock = ENV.lock();
        ENV.clear();

        ENV.set("HOME", "/home/some_user");
        ENV.set("XDG_CONFIG_HOME", "relative-config");
        ENV.set("XDG_DATA_HOME", "relative-data");
        ENV.set("XDG_CACHE_HOME", "relative-cache");
        ENV.set("XDG_RUNTIME_DIR", "relative-runtime");

        assert_eq!(config_dir(), Some(PathBuf::from("/home/some_user/.config")));
        assert_eq!(data_dir(), Some(PathBuf::from("/home/some_user/.local/share")));
        assert_eq!(cache_dir(), Some(PathBuf::from("/home/some_user/.cache")));
        assert_eq!(runtime_dir(), None);
    }

    #[test]
    fn empty_home_yields_no_home_fallback_paths() {
        let _lock = ENV.lock();
        ENV.clear();
        ENV.set("HOME", "");
        ENV.remove("XDG_CONFIG_HOME");

        assert_eq!(home_dir(), None);
        assert_eq!(config_paths(None).len(), 0);
    }

    #[test]
    fn standard_config_dir_check_uses_canonicalized_parent() {
        let _lock = ENV.lock();
        ENV.clear();

        let root = unique_temp_dir("standard-cfg");
        let cfg = root.join("cfg");
        let standard_dir = cfg.join("rmpc");
        let candidate_parent = standard_dir.join("nested");
        let outside_parent = root.join("outside");
        std::fs::create_dir_all(&candidate_parent).expect("candidate dir should be created");
        std::fs::create_dir_all(&outside_parent).expect("outside dir should be created");
        ENV.set("XDG_CONFIG_HOME", cfg.to_string_lossy().to_string());
        ENV.set("HOME", root.join("home").to_string_lossy().to_string());

        assert!(is_in_standard_config_dir(&candidate_parent.join("config.ron")));
        assert!(!is_in_standard_config_dir(&outside_parent.join("config.ron")));
    }

    #[test]
    fn theme_paths_are_ordered_and_include_expanded_name() {
        let _lock = ENV.lock();
        ENV.clear();
        ENV.set("HOME", "/home/some_user");

        let config_path = Path::new("/tmp/rmpc/config.ron");
        let paths = theme_paths(None, config_path, "~/theme");

        assert_eq!(paths[0], PathBuf::from("/tmp/rmpc/themes/~/theme.ron"));
        assert_eq!(paths[1], PathBuf::from("/tmp/rmpc/themes/~/theme"));
        assert_eq!(paths[2], PathBuf::from("/tmp/rmpc/~/theme.ron"));
        assert_eq!(paths[3], PathBuf::from("/tmp/rmpc/~/theme"));
        assert_eq!(paths[4], PathBuf::from("/home/some_user/theme"));
    }

    #[test]
    #[should_panic(expected = "Expected config path to have parent directory")]
    fn theme_paths_panics_when_config_path_has_no_parent() {
        let _ = theme_paths(None, Path::new(""), "theme");
    }
}

pub fn config_dir() -> Option<PathBuf> {
    ENV.var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home_dir().map(|home| home.join(".config")))
}

pub fn data_dir() -> Option<PathBuf> {
    ENV.var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home_dir().map(|home| home.join(".local").join("share")))
}

pub fn cache_dir() -> Option<PathBuf> {
    ENV.var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home_dir().map(|home| home.join(".cache")))
}

pub fn runtime_dir() -> Option<PathBuf> {
    ENV.var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute())
}

pub fn rmpc_config_dir() -> Option<PathBuf> {
    config_dir().map(|config_dir| config_dir.join("rmpc"))
}

pub fn rmpcd_config_dir() -> Option<PathBuf> {
    config_dir().map(|config_dir| config_dir.join("rmpcd"))
}

pub fn rmpcd_data_dir() -> Option<PathBuf> {
    data_dir().map(|data_dir| data_dir.join("rmpcd"))
}

pub fn rmpcd_cache_dir() -> Option<PathBuf> {
    cache_dir().map(|cache_dir| cache_dir.join("rmpcd"))
}

pub fn config_paths(cli_arg_config_path: Option<&Path>) -> Vec<PathBuf> {
    if let Some(path) = cli_arg_config_path {
        return vec![path.to_path_buf()];
    }

    let mut result = Vec::new();
    match rmpc_config_dir() {
        Some(config_dir) => result.push(config_dir.join(CONFIG_NAME)),
        None => log::warn!("Could not determine configuration directory"),
    }

    if let Some(home) = home_dir() {
        result.push(home.join(CRATE_NAME).join(CONFIG_NAME));
    }

    result
}

pub fn is_in_standard_config_dir(path: &Path) -> bool {
    let Some(canonical_cfg_dir) = path.parent().and_then(|dir| std::fs::canonicalize(dir).ok())
    else {
        return false;
    };

    config_paths(None).iter().filter_map(|path| path.parent().map(Path::to_path_buf)).any(
        |standard_dir| {
            std::fs::canonicalize(standard_dir)
                .is_ok_and(|standard_dir| canonical_cfg_dir.starts_with(standard_dir))
        },
    )
}

/// # Panics
/// Panics if `config_path` has no parent directory.
pub fn theme_paths(
    cli_arg_theme: Option<&Path>,
    config_path: &Path,
    theme_name: &str,
) -> Vec<PathBuf> {
    if let Some(path) = cli_arg_theme {
        return vec![path.to_path_buf()];
    }

    let config_dir = config_path.parent().unwrap_or_else(|| {
        panic!("Expected config path to have parent directory. Path: '{}'", config_path.display())
    });

    vec![
        config_dir.join("themes").join(format!("{theme_name}.ron")),
        config_dir.join("themes").join(theme_name),
        config_dir.join(format!("{theme_name}.ron")),
        config_dir.join(theme_name),
        PathBuf::from(tilde_expand(&env_var_expand(theme_name)).into_owned()),
    ]
}

pub mod utils {
    use std::{
        borrow::Cow,
        path::{MAIN_SEPARATOR, MAIN_SEPARATOR_STR, Path, PathBuf},
    };

    use anyhow::{Result, anyhow};

    use crate::env::ENV;

    /// Expands `$VAR` and `~` segments and validates that the resulting path is absolute.
    ///
    /// Returns:
    /// - `Ok(Some(path))` when expansion succeeds and `path` is absolute,
    /// - `Err(...)` when the input is not valid UTF-8 or expansion yields a non-absolute path.
    ///
    /// The `Option` in the return type is preserved for API compatibility with existing callers.
    /// Current behavior always returns `Some(...)` on success.
    pub fn absolute_env_var_expand_path(inp: &Path) -> Result<Option<PathBuf>> {
        let path_str = inp.to_str().ok_or_else(|| anyhow!("Invalid path: '{}'", inp.display()))?;
        let expanded = env_var_expand(path_str);
        let expanded_path = tilde_expand_path(&PathBuf::from(expanded));
        if expanded_path.is_absolute() {
            return Ok(Some(expanded_path));
        }
        Err(anyhow!("Path is not absolute: {}", expanded_path.display()))
    }

    pub fn tilde_expand_path(inp: &Path) -> PathBuf {
        let Ok(home) = ENV.var("HOME") else {
            return inp.to_owned();
        };
        let home = home.strip_suffix(MAIN_SEPARATOR).unwrap_or(home.as_ref());

        if let Ok(inp) = inp.strip_prefix("~") {
            if inp.as_os_str().is_empty() {
                return home.into();
            }

            return PathBuf::from(home.to_owned()).join(inp);
        }

        inp.to_path_buf()
    }

    pub fn tilde_expand(inp: &str) -> Cow<'_, str> {
        let Ok(home) = ENV.var("HOME") else {
            return Cow::Borrowed(inp);
        };
        let home = home.strip_suffix(MAIN_SEPARATOR).unwrap_or(home.as_ref());

        if let Some(inp) = inp.strip_prefix('~') {
            if inp.is_empty() {
                return Cow::Owned(home.to_owned());
            }

            if inp.starts_with(MAIN_SEPARATOR) {
                return Cow::Owned(format!("{home}{inp}"));
            }
        }

        Cow::Borrowed(inp)
    }

    pub fn env_var_expand(inp: &str) -> String {
        let parts: Vec<&str> = inp.split(MAIN_SEPARATOR).collect();

        let expanded_parts: Vec<String> = parts
            .iter()
            .map(|part| {
                if let Some(var_key) = part.strip_prefix('$') {
                    ENV.var(var_key).unwrap_or_else(|_| (*part).to_string())
                } else {
                    (*part).to_string()
                }
            })
            .collect();

        return expanded_parts.join(MAIN_SEPARATOR_STR);
    }

    #[cfg(test)]
    #[cfg(feature = "test-impl")]
    #[allow(clippy::unwrap_used)]
    mod tests {
        use std::path::{Path, PathBuf};

        use test_case::test_case;

        use super::{tilde_expand, *};

        #[test_case("~", "/home/some_user")]
        #[test_case("~enene", "~enene")]
        #[test_case("~nope/", "~nope/")]
        #[test_case("~/yes", "/home/some_user/yes")]
        #[test_case("no/~/no", "no/~/no")]
        #[test_case("basic/path", "basic/path")]
        fn home_dir_present(input: &str, expected: &str) {
            let _lock = ENV.lock();

            ENV.clear();
            ENV.set("HOME".to_string(), "/home/some_user".to_string());
            assert_eq!(tilde_expand(input), expected);
        }

        #[test_case("~", "~")]
        #[test_case("~enene", "~enene")]
        #[test_case("~nope/", "~nope/")]
        #[test_case("~/yes", "~/yes")]
        #[test_case("no/~/no", "no/~/no")]
        #[test_case("basic/path", "basic/path")]
        fn home_dir_not_present(input: &str, expected: &str) {
            let _lock = ENV.lock();

            ENV.clear();
            ENV.remove("HOME");
            assert_eq!(tilde_expand(input), expected);
        }

        #[test_case("~", "/home/some_user")]
        #[test_case("~enene", "~enene")]
        #[test_case("~nope/", "~nope/")]
        #[test_case("~/yes", "/home/some_user/yes")]
        #[test_case("no/~/no", "no/~/no")]
        #[test_case("basic/path", "basic/path")]
        fn home_dir_present_path(input: &str, expected: &str) {
            let _lock = ENV.lock();

            ENV.clear();
            ENV.set("HOME".to_string(), "/home/some_user".to_string());

            let got = tilde_expand_path(&PathBuf::from(input));
            assert_eq!(got, PathBuf::from(expected));
        }

        #[test_case("~", "~")]
        #[test_case("~enene", "~enene")]
        #[test_case("~nope/", "~nope/")]
        #[test_case("~/yes", "~/yes")]
        #[test_case("no/~/no", "no/~/no")]
        #[test_case("basic/path", "basic/path")]
        fn home_dir_not_present_path(input: &str, expected: &str) {
            let _lock = ENV.lock();

            ENV.clear();
            ENV.remove("HOME");

            let got = tilde_expand_path(&PathBuf::from(input));
            assert_eq!(got, PathBuf::from(expected));
        }

        #[test_case("$HOME", "/home/some_user")]
        #[test_case("$HOME/yes", "/home/some_user/yes")]
        #[test_case("start/$VALUE/end", "start/path/end")]
        #[test_case("$EMPTY/path", "/path")]
        #[test_case("start/$EMPTY/end", "start//end")]
        #[test_case("$NOT_SET", "$NOT_SET")]
        #[test_case("no/$NOT_SET/path", "no/$NOT_SET/path")]
        #[test_case("basic/path", "basic/path")]
        // NOTE: the current implementation expands only segments that are
        // exactly `$VAR`. This differs from shell-style expansion, but is
        // intentional for path-segment based expansion.
        // #[test_case("no$HOME$VALUE", "no/home/some_userpath")]
        fn env_var_expansion(input: &str, expected: &str) {
            let _lock = ENV.lock();

            ENV.clear();
            ENV.set("HOME".to_string(), "/home/some_user".to_string());
            ENV.set("VALUE".to_string(), "path".to_string());
            ENV.set("EMPTY".to_string(), String::new());
            assert_eq!(env_var_expand(input), expected);
        }

        #[test_case("$HOME", "/home/some_user")]
        #[test_case("$HOME/yes", "/home/some_user/yes")]
        #[test_case("/start/$VALUE/end", "/start/path/end")]
        #[test_case("$EMPTY/path", "/path")]
        #[test_case("/start/$EMPTY/end", "/start//end")]
        #[test_case("/$NOT_SET", "/$NOT_SET")]
        #[test_case("/basic/path", "/basic/path")]
        fn env_var_expansion_path(input: &str, expected: &str) {
            let _lock = ENV.lock();

            ENV.clear();
            ENV.set("HOME".to_string(), "/home/some_user".to_string());
            ENV.set("VALUE".to_string(), "path".to_string());
            ENV.set("EMPTY".to_string(), String::new());
            let got = absolute_env_var_expand_path(PathBuf::from(input).as_path()).ok().unwrap();
            assert_eq!(got, Some(PathBuf::from(expected)));
        }

        #[test]
        fn absolute_env_var_expand_path_rejects_non_absolute_path() {
            let _lock = ENV.lock();
            ENV.clear();
            ENV.set("VALUE", "path");

            let err = absolute_env_var_expand_path(Path::new("start/$VALUE/end")).unwrap_err();
            assert_eq!(err.to_string(), "Path is not absolute: start/path/end");
        }

        #[test]
        fn absolute_env_var_expand_path_expands_tilde_after_env_expansion() {
            let _lock = ENV.lock();
            ENV.clear();
            ENV.set("HOME", "/home/some_user");

            let got = absolute_env_var_expand_path(Path::new("~/yes")).ok().unwrap();
            assert_eq!(got, Some(PathBuf::from("/home/some_user/yes")));
        }
    }
}
