use std::process::{Command, ExitStatus};
use std::{env, fs, io, path::PathBuf};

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

pub fn mount_fileshare(
    host: &str,
    share: &str,
    user: &str,
    password: &str,
    target: &str,
) -> io::Result<()> {
    if cfg!(target_os = "windows") {
        mount_windows(host, share, user, password, target)
    } else if cfg!(target_os = "macos") {
        mount_macos(host, share, user, password, target)
    } else {
        mount_linux(host, share, user, password, target)
    }
}

fn mount_macos(
    host: &str,
    share: &str,
    user: &str,
    password: &str,
    target: &str,
) -> io::Result<()> {
    let remote: &str = &format!("//{user}:{password}@{host}/{share}").to_string();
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

fn mount_windows(
    host: &str,
    share: &str,
    user: &str,
    password: &str,
    target: &str,
) -> io::Result<()> {
    let remote = format!(r"\\{host}\{share}");
    let user_arg = format!("/user:{user}");
    let status = Command::new("net")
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
        println!("Successfully mounted in {}", target);
    } else {
        eprint!("Failed mounting fileshare, Error code {:?}", status.code());
    }
    Ok(())
}
fn mount_linux(
    host: &str,
    share: &str,
    user: &str,
    password: &str,
    target: &str,
) -> io::Result<()> {
    let remote = format!("//{host}/{share}");
    let arguments = format!("username={user},password={password},vers=3.0");
    let status: ExitStatus = Command::new("sudo")
        .args(["mount", "-t", "cifs", "-o", &arguments, &remote, target])
        .status()?;
    if status.success() {
        println!("Successfully mounted in {}", target);
    } else {
        eprint!("Failed mounting fileshare, Error code {:?}", status.code());
    }
    Ok(())
}
