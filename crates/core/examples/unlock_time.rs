//! How long does opening a vault take on this machine? Wraps a throwaway key
//! at each work factor and times the unlock. `cargo run --release -p foxlocker-core --example unlock_time`
use std::time::Instant;

use age::secrecy::SecretString;

fn main() {
    let pass = "six words nobody will ever guess";
    for log_n in [17u8, 18, 19, 20] {
        let mut recipient = age::scrypt::Recipient::new(SecretString::from(pass.to_owned()));
        recipient.set_work_factor(log_n);
        let wrapped = age::encrypt(&recipient, b"throwaway").expect("encrypt");
        let mut identity = age::scrypt::Identity::new(SecretString::from(pass.to_owned()));
        identity.set_max_work_factor(22);
        let started = Instant::now();
        age::decrypt(&identity, &wrapped).expect("decrypt");
        println!("2^{log_n}: {:.2} s", started.elapsed().as_secs_f64());
    }
    let started = Instant::now();
    let (vault, _) = foxlocker_core::Vault::create(pass).expect("create");
    let made = started.elapsed().as_secs_f64();
    let started = Instant::now();
    vault.unlock(pass).expect("unlock");
    println!("new vault: created in {made:.2} s, unlocked in {:.2} s", started.elapsed().as_secs_f64());
}
