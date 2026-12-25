use std::process::{Command, ExitStatus};
use std::{env, io};
#[cfg(unix)]
use std::{fs, path::PathBuf};

pub struct SmbConfig {
    host: String,
    share: String,
    user: String,
    password: String,
    target: String,
}
impl SmbConfig {
    pub fn new(
        host: String,
        share: String,
        user: String,
        password: String,
        target: String,
    ) -> Self {
        Self {
            host,
            share,
            user,
            password,
            target,
        }
    }
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self::new(
            env::var("SMB_HOST")?,
            env::var("SMB_SHARE")?,
            env::var("SMB_USER")?,
            env::var("SMB_PASS")?,
            resolve_mountpoint()?,
        ))
    }
}
#[cfg_attr(windows, allow(clippy::unnecessary_wraps))]
pub fn resolve_mountpoint() -> io::Result<String> {
    if let Ok(custom) = env::var("SMB_TARGET")
        && !custom.is_empty()
    {
        return Ok(custom);
    }

    cfg_select! {
        windows => {
            let win_target = env::var("SMB_TARGET_WINDOWS").unwrap_or_default();
            if win_target.is_empty() {
                Ok("*".to_string())
            } else {
                Ok(win_target)
            }
            },
        unix => {
            let sharename = "nagrania";
            let path: PathBuf = cfg_select! {
                target_os = "macos" => {{
                    let mac_target = env::var("SMB_TARGET_MACOS").unwrap_or_default();
                    if mac_target.is_empty() {
                        let home = env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
                        PathBuf::from(home).join("mnt").join(sharename)
                    } else {
                        PathBuf::from(mac_target)
                    }
                }},
                target_os = "linux" => {{
                    let linux_target = env::var("SMB_TARGET_LINUX").unwrap_or_default();
                    if linux_target.is_empty() {
                        PathBuf::from("/mnt").join(sharename)
                    } else {
                        PathBuf::from(linux_target)
                    }
                }},
            };
            fs::create_dir_all(&path)?;
            Ok(path.to_string_lossy().into_owned())
        }
    }
}

pub fn mount_fileshare(conf: &SmbConfig) -> io::Result<()> {
    let SmbConfig {
        host,
        share,
        user,
        password,
        target,
    } = conf;

    let status: ExitStatus = cfg_select! {
        windows => {{
            let remote = format!(r"\\{host}\{share}");
            let user_arg = format!("/user:{user}");
            Command::new("net")
                .args([
                    "use",
                    target,
                    &remote,
                    &user_arg,
                    password,
                    "/persistent:no",
                ])
                .status()?
            }},
        target_os ="macos" => {{
            let remote = format!("//{user}:{password}@{host}/{share}");
            Command::new("mount_smbfs")
                .arg(remote)
                .arg(target)
                .status()?
            }},
        target_os = "linux" => {{
            let remote = format!("//{host}/{share}");
            let arguments = format!("username={user},password={password},vers=3.0");
            Command::new("sudo")
                .args(["mount", "-t", "cifs", "-o", &arguments, &remote, target])
                .status()?
            }}
    };
    if status.success() {
        println!("Successfully mounted in {target}");
        Ok(())
    } else {
        let err = format!("Failed mounting fileshare, Error code {:?}", status.code());
        Err(io::Error::other(err))
    }
}

#[cfg(test)]
mod tests;
