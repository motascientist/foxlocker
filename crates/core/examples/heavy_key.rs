//! Test helper: wraps this profile's copy of the key again at a given scrypt
//! cost, the way keys made before the cost was fixed could turn out.
//! Usage (with FOX_HOME set): heavy_key <vault file> <passphrase> <log2 cost>
use std::path::Path;

use foxlocker_core::{config, Vault};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let vault = Vault::load(Path::new(&args[1])).expect("load");
    let key = vault.unlock(&args[2]).expect("unlock");
    let wrapped = vault.rewrapped_at(&key, &args[2], args[3].parse().expect("cost")).expect("wrap");
    config::save_device_key(&vault.recipient, &wrapped).expect("save");
}
