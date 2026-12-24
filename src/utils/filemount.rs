use std::process::{Command, ExitStatus};
use std::{env, fs, io, path::PathBuf};

pub struct SmbConfig {
    host: String,
    share: String,
    user: String,
    password: String,
    target: String,
}
impl SmbConfig {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            host: env::var("SMB_HOST")?,
            share: env::var("SMB_SHARE")?,
            user: env::var("SMB_USER")?,
            password: env::var("SMB_PASS")?,
            target: resolve_mountpoint()?,
        })
    }
}

pub fn resolve_mountpoint() -> io::Result<String> {
    if let Ok(custom) = env::var("SMB_TARGET")
        && !custom.is_empty()
    {
        return Ok(custom);
    }

    let sharename = "nagrania";

    if cfg!(target_os = "windows") {
        let win_target = env::var("SMB_TARGET_WINDOWS").unwrap_or_default();
        return if win_target.is_empty() {
            Ok("*".to_string())
        } else {
            Ok(win_target)
        };
    }

    let path: PathBuf = if cfg!(target_os = "macos") {
        let mac_target = env::var("SMB_TARGET_MACOS").unwrap_or_default();
        if mac_target.is_empty() {
            let home = env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
            PathBuf::from(home).join("mnt").join(sharename)
        } else {
            PathBuf::from(mac_target)
        }
    } else {
        let linux_target = env::var("SMB_TARGET_LINUX").unwrap_or_default();
        if linux_target.is_empty() {
            PathBuf::from("/mnt").join(sharename)
        } else {
            PathBuf::from(linux_target)
        }
    };

    fs::create_dir_all(&path)?;
    Ok(path.to_string_lossy().into_owned())
}

pub fn mount_fileshare(conf: &SmbConfig) -> io::Result<()> {
    if cfg!(target_os = "windows") {
        mount_windows(conf)
    } else if cfg!(target_os = "macos") {
        mount_macos(conf)
    } else {
        mount_linux(conf)
    }
}

fn mount_macos(conf: &SmbConfig) -> io::Result<()> {
    let SmbConfig {
        host,
        share,
        user,
        password,
        target,
    } = conf;
    let remote = &format!("//{user}:{password}@{host}/{share}");
    let status: ExitStatus = Command::new("mount_smbfs")
        .arg(remote)
        .arg(target)
        .status()?;
    if status.success() {
        println!("Successfully mounted in {target}");
        Ok(())
    } else {
        let err = format!("Failed mounting fileshare, Error code {:?}", status.code());
        Err(io::Error::other(err))
    }
}

fn mount_windows(conf: &SmbConfig) -> io::Result<()> {
    let SmbConfig {
        host,
        share,
        user,
        password,
        target,
    } = conf;
    let remote = format!(r"\\{host}\{share}");
    let user_arg = format!("/user:{user}");
    let status: ExitStatus = Command::new("net")
        .args([
            "use",
            target,
            &remote,
            &user_arg,
            password,
            "/persistent:no",
        ])
        .status()?;
    if status.success() {
        println!("Successfully mounted in {target}");
        Ok(())
    } else {
        let err = format!("Failed mounting fileshare, Error code {:?}", status.code());
        Err(io::Error::other(err))
    }
}
fn mount_linux(conf: &SmbConfig) -> io::Result<()> {
    let SmbConfig {
        host,
        share,
        user,
        password,
        target,
    } = conf;
    let remote = format!("//{host}/{share}");
    let arguments = format!("username={user},password={password},vers=3.0");
    let status: ExitStatus = Command::new("sudo")
        .args(["mount", "-t", "cifs", "-o", &arguments, &remote, target])
        .status()?;
    if status.success() {
        println!("Successfully mounted in {target}");
        Ok(())
    } else {
        let err = format!("Failed mounting fileshare, Error code {:?}", status.code());
        Err(io::Error::other(err))
    }
}
