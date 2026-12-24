use std::env;
mod utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let target = utils::resolve_mountpoint()?;
    println!("{}", target);
    let (host, share, user, password) = (
        env::var("SMB_HOST")?,
        env::var("SMB_SHARE")?,
        env::var("SMB_USER")?,
        env::var("SMB_PASS")?,
    );
    Ok(utils::mount_fileshare(
        &host, &share, &user, &password, &target,
    )?)
}
