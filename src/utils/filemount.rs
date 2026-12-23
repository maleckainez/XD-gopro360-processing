use std::{env, fs, io, path::PathBuf};

pub fn resolve_mountpoint() -> io::Result<String> {
    if let Ok(custom) = env::var("SMB_TARGET") {
        if !custom.is_empty() {
            return Ok(custom);
        }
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
) -> io::Result<()>{
    
}
