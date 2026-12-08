//! Manual check of the GitHub connection path:
//! `FOX_TEST_TOKEN=... connect_check <owner/name> <empty-dir>`
fn main() {
    let mut args = std::env::args().skip(1);
    let (repo, dest) = (args.next().expect("owner/name"), args.next().expect("destination"));
    let token = std::env::var("FOX_TEST_TOKEN").expect("FOX_TEST_TOKEN");
    let (owner, name) = foxlocker_core::sync::parse_repo(&repo).expect("owner/name");
    match foxlocker_core::sync::connect(&owner, &name, &token, std::path::Path::new(&dest)) {
        Ok(vault) => println!("connected; vault present: {}; sync enabled: {}", vault.exists(), foxlocker_core::sync::enabled(&vault)),
        Err(e) => println!("refused: {e}"),
    }
}
