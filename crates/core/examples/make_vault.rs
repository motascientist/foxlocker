//! Creates an empty vault for tests: `make_vault <path> <passphrase>`.
fn main() {
    let mut args = std::env::args().skip(1);
    let (path, pass) = (args.next().expect("path"), args.next().expect("passphrase"));
    let (vault, _) = foxlocker_core::Vault::create(&pass).expect("create");
    vault.save(std::path::Path::new(&path)).expect("save");
}
