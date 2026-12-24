//! The same operations from `rind` and from `aws-lc`.

use aws_lc_rs::signature::KeyPair as _;

pub trait Library {
    fn name(&self) -> &'static str;
    /// None if the shared secret is all zero.
    fn x25519(&self, secret: &[u8; 32], point: &[u8]) -> Option<Vec<u8>>;
    fn sha(&self, bits: usize, data: &[u8]) -> Vec<u8>;
    fn hmac(&self, bits: usize, key: &[u8], data: &[u8]) -> Vec<u8>;
    /// The ciphertext and its tag.
    fn seal(&self, key: &[u8], iv: [u8; 12], aad: &[u8], data: &[u8]) -> Vec<u8>;
    fn public_key(&self, seed: &[u8; 32]) -> Vec<u8>;
    fn sign(&self, seed: &[u8; 32], message: &[u8]) -> Vec<u8>;
    fn verify(&self, public: &[u8], message: &[u8], signature: &[u8]) -> bool;
    fn provider(&self) -> rustls::crypto::CryptoProvider;
}

pub struct Rind;
pub struct AwsLc;

type RindKey = rind::ml_dsa::KeyPair<rind::ml_dsa::MlDsa65>;

impl Library for Rind {
    fn name(&self) -> &'static str {
        "rind"
    }

    fn x25519(&self, secret: &[u8; 32], point: &[u8]) -> Option<Vec<u8>> {
        let key = rind::agreement::PrivateKey::from_scalar(&rind::agreement::X25519, secret)
            .expect("any 32 bytes are a key");
        key.agree(point).ok().map(|it| it.as_ref().to_vec())
    }

    fn sha(&self, bits: usize, data: &[u8]) -> Vec<u8> {
        let algorithm = match bits {
            256 => &rind::digest::SHA256,
            384 => &rind::digest::SHA384,
            _ => &rind::digest::SHA512,
        };
        rind::digest::digest(algorithm, data).as_ref().to_vec()
    }

    fn hmac(&self, bits: usize, key: &[u8], data: &[u8]) -> Vec<u8> {
        let algorithm = if bits == 384 {
            &rind::hmac::HMAC_SHA384
        } else {
            &rind::hmac::HMAC_SHA512
        };
        rind::hmac::sign(&rind::hmac::Key::new(algorithm, key), data)
            .as_ref()
            .to_vec()
    }

    fn seal(&self, key: &[u8], iv: [u8; 12], aad: &[u8], data: &[u8]) -> Vec<u8> {
        let key = rind::aead::Key::new(&rind::aead::AES_256_GCM, key).expect("it has 32 bytes");
        let mut sealed = data.to_vec();
        key.seal_in_place_append_tag(
            rind::aead::Nonce::assume_unique_for_key(iv),
            aad,
            &mut sealed,
        )
        .expect("it is short");
        sealed
    }

    fn public_key(&self, seed: &[u8; 32]) -> Vec<u8> {
        RindKey::from_seed(seed)
            .expect("any seed is a key")
            .public_key()
            .as_ref()
            .to_vec()
    }

    fn sign(&self, seed: &[u8; 32], message: &[u8]) -> Vec<u8> {
        RindKey::from_seed(seed)
            .expect("any seed is a key")
            .sign(b"", message)
            .expect("it signs")
            .as_ref()
            .to_vec()
    }

    fn verify(&self, public: &[u8], message: &[u8], signature: &[u8]) -> bool {
        rind::ml_dsa::PublicKey::<rind::ml_dsa::MlDsa65>::new(public)
            .is_ok_and(|it| it.verify(b"", message, signature).is_ok())
    }

    fn provider(&self) -> rustls::crypto::CryptoProvider {
        rind_rustls::default_provider()
    }
}

impl AwsLc {
    fn key(seed: &[u8; 32]) -> aws_lc_rs::signature::PqdsaKeyPair {
        aws_lc_rs::signature::PqdsaKeyPair::from_seed(
            &aws_lc_rs::signature::ML_DSA_65_SIGNING,
            seed,
        )
        .expect("any seed is a key")
    }
}

impl Library for AwsLc {
    fn name(&self) -> &'static str {
        "aws-lc"
    }

    fn x25519(&self, secret: &[u8; 32], point: &[u8]) -> Option<Vec<u8>> {
        use aws_lc_rs::agreement::{PrivateKey, UnparsedPublicKey, X25519, agree};
        let key = PrivateKey::from_private_key(&X25519, secret).expect("any 32 bytes are a key");
        agree(&key, UnparsedPublicKey::new(&X25519, point), (), |it| {
            Ok(it.to_vec())
        })
        .ok()
    }

    fn sha(&self, bits: usize, data: &[u8]) -> Vec<u8> {
        let algorithm = match bits {
            256 => &aws_lc_rs::digest::SHA256,
            384 => &aws_lc_rs::digest::SHA384,
            _ => &aws_lc_rs::digest::SHA512,
        };
        aws_lc_rs::digest::digest(algorithm, data).as_ref().to_vec()
    }

    fn hmac(&self, bits: usize, key: &[u8], data: &[u8]) -> Vec<u8> {
        let algorithm = if bits == 384 {
            aws_lc_rs::hmac::HMAC_SHA384
        } else {
            aws_lc_rs::hmac::HMAC_SHA512
        };
        aws_lc_rs::hmac::sign(&aws_lc_rs::hmac::Key::new(algorithm, key), data)
            .as_ref()
            .to_vec()
    }

    fn seal(&self, key: &[u8], iv: [u8; 12], aad: &[u8], data: &[u8]) -> Vec<u8> {
        use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
        let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, key).expect("it has 32 bytes"));
        let mut sealed = data.to_vec();
        key.seal_in_place_append_tag(
            Nonce::assume_unique_for_key(iv),
            Aad::from(aad),
            &mut sealed,
        )
        .expect("it is short");
        sealed
    }

    fn public_key(&self, seed: &[u8; 32]) -> Vec<u8> {
        Self::key(seed).public_key().as_ref().to_vec()
    }

    fn sign(&self, seed: &[u8; 32], message: &[u8]) -> Vec<u8> {
        let key = Self::key(seed);
        let mut signature = vec![0; key.algorithm().signature_len()];
        key.sign(message, &mut signature).expect("it signs");
        signature
    }

    fn verify(&self, public: &[u8], message: &[u8], signature: &[u8]) -> bool {
        aws_lc_rs::signature::UnparsedPublicKey::new(&aws_lc_rs::signature::ML_DSA_65, public)
            .verify(message, signature)
            .is_ok()
    }

    fn provider(&self) -> rustls::crypto::CryptoProvider {
        rustls::crypto::aws_lc_rs::default_provider()
    }
}

pub const ALL: [&dyn Library; 2] = [&Rind, &AwsLc];
