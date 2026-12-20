// SPDX-FileCopyrightText: 2022 The ReGreet Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Helper for system utilities like users and sessions

#[path = "sysutil/accounts_service.rs"]
mod accounts_service;

use std::collections::{HashMap, HashSet};
use std::env;
use std::error::Error;
use std::path::Path;

use freedesktop_entry_parser::Entry;
use glob::glob;
use shlex::Shlex;
use zbus::Connection;

use self::accounts_service::AccountsServiceProxy;
use self::accounts_service::UserProxy;
use tracing::{debug, info, warn};

/// XDG data directory variable name (parent directory for X11/Wayland sessions)
const XDG_DIR_ENV_VAR: &str = "XDG_DATA_DIRS";

#[derive(Clone, Copy)]
pub enum SessionType {
    X11,
    Wayland,
    Unknown,
}

#[derive(Clone)]
pub struct SessionInfo {
    pub command: Vec<String>,
    pub sess_type: SessionType,
}

// Convenient aliases for used maps
type UserMap = HashMap<String, String>;
type ShellMap = HashMap<String, String>;
type SessionMap = HashMap<String, SessionInfo>;

/// Stores info of all regular users and sessions
pub struct SysUtil {
    /// Maps a user's full name to their system username
    users: UserMap,
    /// Maps a system username to their shell
    shells: ShellMap,
    /// Maps a session's full name to its command
    sessions: SessionMap,
}

impl SysUtil {
    pub async fn new(
        x11_prefix: &[String],
        session_dirs: &str,
    ) -> Result<Self, Box<dyn Error>> {
        let (users, shells) = match Self::load_users().await {
            Ok(users) => users,
            Err(err) => {
                warn!("Could not enumerate users via AccountsService: {err}; manual login remains available");
                (UserMap::new(), ShellMap::new())
            }
        };
        Ok(Self {
            users,
            shells,
            sessions: Self::init_sessions(x11_prefix, session_dirs).await?,
        })
    }

    pub async fn load_users() -> Result<(UserMap, ShellMap), Box<dyn Error>> {
        let dbus_system_conn = Connection::system().await?;
        let accounts_proxy = AccountsServiceProxy::new(&dbus_system_conn).await?;

        let mut user_proxies = Vec::new();
        for user_path in accounts_proxy.list_cached_users().await? {
            let user_proxy = UserProxy::builder(&dbus_system_conn)
                .path(user_path)?
                .build()
                .await?;

            user_proxies.push(user_proxy);
        }

        let mut usernames = HashMap::new();

        for user_proxy in &user_proxies {
            let mut real_name = user_proxy.real_name().await?;
            let user_name = user_proxy.user_name().await?;

            // If real name is not set, just use the username instead
            if real_name.is_empty() {
                real_name.clone_from(&user_name);
            }

            usernames.insert(real_name, user_name);
        }

        let mut shells = HashMap::new();

        for user_proxy in &user_proxies {
            let user_name = user_proxy.user_name().await?;
            let shell = user_proxy.shell().await?;

            shells.insert(user_name, shell);
        }

        Ok((usernames, shells))
    }

    /// Get available X11 and Wayland sessions.
    ///
    /// These are defined as either X11 or Wayland session desktop files stored in specific
    /// directories.
    pub async fn init_sessions(
        x11_prefix: &[String],
        default_dirs: &str,
    ) -> Result<SessionMap, Box<dyn Error>> {

        // Use the XDG spec if available, else use the one that's compiled.
        // The XDG env var can change after compilation in some distros like NixOS.
        let session_dirs = if let Ok(sess_parent_dirs) = env::var(XDG_DIR_ENV_VAR) {
            debug!("Found XDG env var {XDG_DIR_ENV_VAR}: {sess_parent_dirs}");
            match sess_parent_dirs
                .split(':')
                .map(|parent_dir| format!("{parent_dir}/xsessions:{parent_dir}/wayland-sessions"))
                .reduce(|a, b| a + ":" + &b)
            {
                None => default_dirs.to_string(),
                Some(dirs) => dirs,
            }
        } else {
            default_dirs.to_string()
        };

        Self::scan_sessions(&session_dirs, x11_prefix).await
    }

    async fn scan_sessions(
        session_dirs: &str,
        x11_prefix: &[String],
    ) -> Result<SessionMap, Box<dyn Error>> {
        let mut found_session_names = HashSet::new();
        let mut sessions = HashMap::new();
        for sess_dir in session_dirs.split(':') {
            let sess_dir_path = Path::new(sess_dir);
            let sess_parent_dir = if let Some(sess_parent_dir) = sess_dir_path.parent() {
                sess_parent_dir
            } else {
                warn!("Session directory does not have a parent: {sess_dir}");
                continue;
            };

            let is_x11 = if let Some(name) = sess_dir_path.file_name() {
                name == "xsessions"
            } else {
                false
            };
            let cmd_prefix = if is_x11 {
                Some(x11_prefix)
            } else {
                None
            };

            debug!("Checking session directory: {sess_dir}");
            // Iterate over all '.desktop' files.
            let pattern = format!("{}/*.desktop", glob::Pattern::escape(sess_dir));
            let paths = match glob(&pattern) {
                Ok(paths) => paths,
                Err(err) => {
                    warn!("Invalid session file glob: {err}");
                    continue;
                }
            };
            for glob_path in paths {
                let path = match glob_path {
                    Ok(path) => path,
                    Err(err) => {
                        warn!("Error when globbing: {err}");
                        continue;
                    }
                };
                info!("Now scanning session file: {}", path.display());

                let fname_and_type = match path.strip_prefix(sess_parent_dir) {
                    Ok(fname_and_type) => fname_and_type.to_owned(),
                    Err(err) => {
                        warn!("Error with file name: {err}");
                        continue;
                    }
                };

                if found_session_names.contains(&fname_and_type) {
                    debug!(
                        "{fname_and_type:?} was already found elsewhere, skipping {}",
                        path.display()
                    );
                    continue;
                };

                let bytes = match tokio::fs::read(&path).await {
                    Ok(bytes) => bytes,
                    Err(err) => {
                        warn!("Could not read session file {}: {err}", path.display());
                        continue;
                    }
                };
                let entry = match Entry::parse(bytes) {
                    Ok(entry) => entry,
                    Err(err) => {
                        warn!("Could not parse session file {}: {err}", path.display());
                        continue;
                    }
                };
                let section = if let Some(section) = entry.section("Desktop Entry") {
                    section
                } else {
                    warn!("Session file {} is not a desktop entry", path.display());
                    continue;
                };

                let hidden = section
                    .attr("Hidden")
                    .first()
                    .is_some_and(|s| s.parse().unwrap_or(false));
                let no_display = section
                    .attr("NoDisplay")
                    .first()
                    .is_some_and(|s| s.parse().unwrap_or(false));

                if hidden | no_display {
                    found_session_names.insert(fname_and_type);
                    continue;
                };

                // Parse the desktop file to get the session command.
                let cmd = if let Some(cmd_str) = section.attr("Exec").first() {
                    let mut cmd = if let Some(prefix) = cmd_prefix {
                        prefix.to_vec()
                    } else {
                        Vec::new()
                    };
                    let prefix_len = cmd.len();
                    cmd.extend(Shlex::new(cmd_str.as_str()));
                    if cmd.len() > prefix_len {
                        cmd
                    } else {
                        warn!(
                            "Couldn't split command of '{}' into arguments: {}",
                            path.display(),
                            cmd_str.as_str()
                        );
                        // Skip the desktop file, since a missing command means that we can't
                        // use it.
                        continue;
                    }
                } else {
                    warn!("No command found for session: {}", path.display());
                    // Skip the desktop file, since a missing command means that we can't use it.
                    continue;
                };

                // Get the full name of this session.
                let name = if let Some(name) = section.attr("Name").first() {
                    debug!(
                        "Found name '{}' for session '{}' with command '{:?}'",
                        name.as_str(),
                        path.display(),
                        cmd
                    );
                    name.as_str()
                } else if let Some(stem) = path.file_stem() {
                    // Get the stem of the filename of this desktop file.
                    // This is used as backup, in case the file name doesn't exist.
                    if let Some(stem) = stem.to_str() {
                        debug!(
                            "Using file stem '{stem}', since no name was found for session: {}",
                            path.display()
                        );
                        stem
                    } else {
                        warn!("Non-UTF-8 file stem in session file: {}", path.display());
                        // No way to display this session name, so just skip it.
                        continue;
                    }
                } else {
                    warn!("No file stem found for session: {}", path.display());
                    // No file stem implies no file name, which shouldn't happen.
                    // Since there's no full name nor file stem, just skip this anomalous
                    // session.
                    continue;
                };
                found_session_names.insert(fname_and_type);
                sessions.insert(
                    name.to_string(),
                    SessionInfo {
                        command: cmd,
                        sess_type: if is_x11 {
                            SessionType::X11
                        } else {
                            SessionType::Wayland
                        },
                    },
                );
            }
        }

        Ok(sessions)
    }

    /// Get the mapping of a user's full name to their system username.
    ///
    /// If the full name is not available, their system username is used.
    pub fn get_users(&self) -> &UserMap {
        &self.users
    }

    /// Get the mapping of a system username to their shell.
    pub fn get_shells(&self) -> &ShellMap {
        &self.shells
    }

    /// Get the mapping of a session's full name to its command.
    ///
    /// If the full name is not available, the filename stem is used.
    pub fn get_sessions(&self) -> &SessionMap {
        &self.sessions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_visible_sessions_and_ignores_hidden_and_broken_entries() {
        let base = std::env::temp_dir().join(format!("regreet-discovery-{}-{:?}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let dir = base.join("wayland-sessions");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("plasma.desktop"), "[Desktop Entry]\nName=Plasma\nExec=/usr/bin/startplasma-wayland\n").unwrap();
        std::fs::write(dir.join("hidden.desktop"), "[Desktop Entry]\nName=Hidden\nExec=/bin/false\nHidden=true\n").unwrap();
        std::fs::write(dir.join("nodisplay.desktop"), "[Desktop Entry]\nName=NoDisplay\nExec=/bin/false\nNoDisplay=true\n").unwrap();
        std::fs::write(dir.join("invalid.desktop"), "[Desktop Entry]\nName=Invalid\n").unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let result = runtime.block_on(SysUtil::scan_sessions(dir.to_str().unwrap(), &[])).unwrap();
        std::fs::remove_dir_all(&base).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result["Plasma"].command, vec!["/usr/bin/startplasma-wayland"]);
    }
}
