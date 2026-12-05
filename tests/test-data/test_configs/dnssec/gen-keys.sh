#!/bin/bash

set -eu

# Install with cargo install kt
KT=kt

ECDSA_P256_PKCS8=ecdsa_p256.pk8
[ -f ${ECDSA_P256_PKCS8:?} ] || ${KT:?} generate p256 --out=${ECDSA_P256_PKCS8:?}

ECDSA_P384_PKCS8=ecdsa_p384.pk8
[ -f ${ECDSA_P384_PKCS8:?} ] || ${KT:?} generate p384 --out=${ECDSA_P384_PKCS8:?}

ED25519=ed25519.pk8
[ -f ${ED25519:?} ] || ${KT:?} generate ed25519 --out=${ED25519:?}

RSA_2048_PKCS8=rsa_2048.pk8
[ -f ${RSA_2048_PKCS8:?} ] || cargo run --manifest-path ../../../../conformance/Cargo.toml -p dns-test --example gen_rsa_key -- "$PWD/${RSA_2048_PKCS8:?}"
