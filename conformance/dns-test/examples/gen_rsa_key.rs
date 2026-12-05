use std::{env, fs};

use rcgen::{KeyPair, PKCS_RSA_SHA256, RsaKeySize};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args()
        .nth(1)
        .ok_or("usage: gen_rsa_key <output.pk8>")?;
    let key = KeyPair::generate_rsa_for(&PKCS_RSA_SHA256, RsaKeySize::_2048)?;
    fs::write(path, key.serialize_der())?;
    Ok(())
}
