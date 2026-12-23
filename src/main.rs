mod utils;

fn main() {
    dotenvy::dotenv().ok();

    let mountpoint = utils::resolve_mountpoint()
        .expect("Nie udało się ustalić lub utworzyć punktu montowania");

    println!("{}", mountpoint);
}
