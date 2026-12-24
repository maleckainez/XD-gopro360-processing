use crate::utils::SmbConfig;
mod utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let conf = SmbConfig::from_env();
    Ok(utils::mount_fileshare(&conf?)?)
}
