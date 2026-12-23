use std::{env};
mod utils;

fn main() -> Result<(), Box<(dyn std::error::Error)>> {
    dotenvy::dotenv().ok();

    let target = utils::resolve_mountpoint()
        .expect("Nie udało się ustalić lub utworzyć punktu montowania");
    println!("{}", target);
    let host = env::var("SMB_HOST")?;
    let share = env::var("SMB_SHARE")?;
    let user = env::var("SMB_USER")?;
    let password = env::var("SMB_PASS")?;
    let result = utils::mount_fileshare(&host, &share, &user, &password, &target);
    println!("{result:?}");
    Ok(())
}
