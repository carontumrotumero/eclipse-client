use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHasher, SaltString};
use argon2::Argon2;

fn main() {
    let password = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("uso: cargo run --bin hash_password -- <contrasena>");
        std::process::exit(1);
    });

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("fallo al generar el hash")
        .to_string();

    println!("{hash}");
}
