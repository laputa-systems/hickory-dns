use std::{env, fs, path::Path};

use rcgen::{
    BasicConstraints, CertificateParams, CertifiedIssuer, DistinguishedName, DnType,
    ExtendedKeyUsagePurpose, IsCa, KeyPair, KeyUsagePurpose, PKCS_RSA_SHA256, RsaKeySize,
    SerialNumber, date_time_ymd,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let test_data = env::args()
        .nth(1)
        .ok_or("usage: gen_test_certs <tests/test-data>")?;
    let test_data = Path::new(&test_data);
    ca_and_server(test_data)?;
    self_signed(&test_data.join("test_configs/sec"))
}

fn ca_and_server(dir: &Path) -> Result<()> {
    let ca_key = KeyPair::generate_rsa_for(&PKCS_RSA_SHA256, RsaKeySize::_4096)?;
    let mut ca_params = CertificateParams::new(vec!["root.example.com".to_owned()])?;
    ca_params.distinguished_name = name("root.example.com");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params.not_before = date_time_ymd(2026, 12, 1);
    let ca = CertifiedIssuer::self_signed(ca_params, ca_key)?;

    let key = KeyPair::generate_rsa_for(&PKCS_RSA_SHA256, RsaKeySize::_4096)?;
    let mut params = CertificateParams::new(vec!["ns.example.com".to_owned()])?;
    params.distinguished_name = name("ns.example.com");
    params.key_usages = vec![
        KeyUsagePurpose::ContentCommitment,
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyEncipherment,
    ];
    let request = params.serialize_request(&key)?.pem()?;
    params.is_ca = IsCa::ExplicitNoCa;
    params.serial_number = Some(SerialNumber::from(0x8771_f7bd_ee98_2fa6_u64));
    params.not_before = date_time_ymd(2026, 12, 1);
    let cert = params.signed_by(&key, &ca)?;

    fs::write(dir.join("ca.key"), ca.key().serialize_pem())?;
    fs::write(dir.join("ca.pem"), ca.pem())?;
    fs::write(dir.join("ca.der"), ca.der())?;
    fs::write(dir.join("ca.pubkey"), ca.key().public_key_pem())?;
    fs::write(dir.join("cert.key"), key.serialize_pem())?;
    fs::write(dir.join("cert-key.pk8"), key.serialize_pem())?;
    fs::write(dir.join("cert.csr"), request)?;
    fs::write(dir.join("cert.pem"), cert.pem())?;
    Ok(())
}

fn self_signed(dir: &Path) -> Result<()> {
    let key = KeyPair::generate_rsa_for(&PKCS_RSA_SHA256, RsaKeySize::_2048)?;
    let mut params = CertificateParams::new(vec!["ns.example.com".to_owned()])?;
    params.distinguished_name = DistinguishedName::new();
    params
        .distinguished_name
        .push(DnType::OrganizationName, "Hickory DNS");
    params
        .distinguished_name
        .push(DnType::CommonName, "ns.example.com");
    params.is_ca = IsCa::ExplicitNoCa;
    params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyAgreement,
        KeyUsagePurpose::KeyCertSign,
    ];
    params.extended_key_usages = vec![
        ExtendedKeyUsagePurpose::ServerAuth,
        ExtendedKeyUsagePurpose::ClientAuth,
    ];
    params.not_before = date_time_ymd(2026, 12, 1);
    let cert = params.self_signed(&key)?;

    fs::write(dir.join("example.key"), key.serialize_der())?;
    fs::write(dir.join("example.key.pem"), key.serialize_pem())?;
    fs::write(dir.join("example.cert"), cert.der())?;
    fs::write(dir.join("example.cert.pem"), cert.pem())?;
    Ok(())
}

fn name(common_name: &str) -> DistinguishedName {
    let mut name = DistinguishedName::new();
    name.push(DnType::CountryName, "US");
    name.push(DnType::StateOrProvinceName, "California");
    name.push(DnType::LocalityName, "San Francisco");
    name.push(DnType::OrganizationName, "Hickory DNS");
    name.push(DnType::CommonName, common_name);
    name
}
