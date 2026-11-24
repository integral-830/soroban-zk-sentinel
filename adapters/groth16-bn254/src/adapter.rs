use ark_bn254::{Fq, Fq2};
use ark_ec::AffineRepr;
use ark_ff::PrimeField;
use sha2::{Digest, Sha256};
use soroban_zk_sentinel_core::Backend;
use soroban_zk_sentinel_core::adapter::{
    AdapterError, ElementKind, MutationKind, ProofAdapter, ProofElement,
};
use soroban_zk_sentinel_core::rng::SplitMix64;

use crate::encoding::{
    FP_LEN, G1_LEN, G2_LEN, encode_fq, encode_fq2_pub, fq_modulus_be, fr_modulus_be,
    g2_coordinates, g2_from_unchecked, g2_point_from_x, parse_g1, parse_g2,
};
use crate::proof::{PROOF_LEN, ParsedProof, ParsedVk, malleate_negate_ab};

pub const VK_FINGERPRINT_TAG: &[u8] = b"zk-sentinel/groth16-bn254/vk/v1";

#[derive(Debug, Clone, Copy, Default)]
pub struct Groth16Bn254Adapter;

fn random_fq(rng: &mut SplitMix64) -> Fq {
    let mut bytes = [0u8; 64];
    rng.fill(&mut bytes);
    Fq::from_be_bytes_mod_order(&bytes)
}

fn off_curve_g1(valid: &[u8], rng: &mut SplitMix64) -> Option<Vec<u8>> {
    let point = parse_g1(valid).ok()?;
    let (x, mut y) = point.xy()?;
    for _ in 0..8 {
        y += Fq::from(1u64 + rng.below(1000) as u64);
        let candidate = ark_bn254::G1Affine::new_unchecked(x, y);
        if !candidate.is_on_curve() {
            let mut out = Vec::with_capacity(G1_LEN);
            out.extend_from_slice(&encode_fq(&x));
            out.extend_from_slice(&encode_fq(&y));
            return Some(out);
        }
    }
    None
}

fn off_curve_g2(valid: &[u8], rng: &mut SplitMix64) -> Option<Vec<u8>> {
    let point = parse_g2(valid).ok()?;
    let (x, y) = g2_coordinates(&point)?;
    for _ in 0..8 {
        let y = Fq2::new(y.c0 + Fq::from(1u64 + rng.below(1000) as u64), y.c1);
        if !g2_from_unchecked(x, y).is_on_curve() {
            let mut out = Vec::with_capacity(G2_LEN);
            out.extend_from_slice(&encode_fq2_pub(&x));
            out.extend_from_slice(&encode_fq2_pub(&y));
            return Some(out);
        }
    }
    None
}

fn not_in_subgroup_g2(rng: &mut SplitMix64) -> Option<Vec<u8>> {
    for _ in 0..64 {
        let x = Fq2::new(random_fq(rng), random_fq(rng));
        if let Some(point) = g2_point_from_x(x, false)
            && point.is_on_curve()
            && !point.is_in_correct_subgroup_assuming_on_curve()
        {
            let (x, y) = g2_coordinates(&point)?;
            let mut out = Vec::with_capacity(G2_LEN);
            out.extend_from_slice(&encode_fq2_pub(&x));
            out.extend_from_slice(&encode_fq2_pub(&y));
            return Some(out);
        }
    }
    None
}

impl ProofAdapter for Groth16Bn254Adapter {
    fn backend(&self) -> Backend {
        Backend::Groth16Bn254
    }

    fn proof_layout(&self) -> Vec<ProofElement> {
        vec![
            ProofElement {
                name: "a".to_owned(),
                offset: 0,
                len: G1_LEN,
                kind: ElementKind::G1,
            },
            ProofElement {
                name: "b".to_owned(),
                offset: G1_LEN,
                len: G2_LEN,
                kind: ElementKind::G2,
            },
            ProofElement {
                name: "c".to_owned(),
                offset: G1_LEN + G2_LEN,
                len: G1_LEN,
                kind: ElementKind::G1,
            },
        ]
    }

    fn validate_proof_encoding(&self, proof: &[u8]) -> Result<(), AdapterError> {
        if proof.len() != PROOF_LEN {
            return Err(AdapterError::Malformed(format!(
                "proof must be {PROOF_LEN} bytes, got {}",
                proof.len()
            )));
        }
        ParsedProof::parse(proof).map(|_| ())
    }

    fn point_variants(
        &self,
        kind: ElementKind,
        valid: &[u8],
        rng: &mut SplitMix64,
    ) -> Vec<(MutationKind, Vec<u8>)> {
        let mut out = Vec::new();
        let modulus = fq_modulus_be();
        match kind {
            ElementKind::G1 => {
                if let Some(bytes) = off_curve_g1(valid, rng) {
                    out.push((MutationKind::OffCurvePoint, bytes));
                }
                let mut bytes = valid.to_vec();
                bytes[..FP_LEN].copy_from_slice(&modulus);
                out.push((MutationKind::CoordinateOutOfRange, bytes));
                let mut bytes = valid.to_vec();
                bytes[0] |= 0x80;
                out.push((MutationKind::FlagBitsSet, bytes));
            }
            ElementKind::G2 => {
                if let Some(bytes) = off_curve_g2(valid, rng) {
                    out.push((MutationKind::OffCurvePoint, bytes));
                }
                let mut bytes = valid.to_vec();
                bytes[..FP_LEN].copy_from_slice(&modulus);
                out.push((MutationKind::CoordinateOutOfRange, bytes));
                let mut bytes = valid.to_vec();
                bytes[0] |= 0x40;
                out.push((MutationKind::FlagBitsSet, bytes));
                if let Some(bytes) = not_in_subgroup_g2(rng) {
                    out.push((MutationKind::NotInSubgroup, bytes));
                }
            }
            _ => {}
        }
        out
    }

    fn infinity_encoding(&self, kind: ElementKind) -> Option<Vec<u8>> {
        match kind {
            ElementKind::G1 => Some(vec![0u8; G1_LEN]),
            ElementKind::G2 => Some(vec![0u8; G2_LEN]),
            _ => None,
        }
    }

    fn scalar_modulus_be(&self) -> Option<[u8; 32]> {
        Some(fr_modulus_be())
    }

    fn public_input_size(&self) -> usize {
        32
    }

    fn vk_fingerprint(&self, vk: &[u8]) -> Result<String, AdapterError> {
        let canonical = ParsedVk::parse(vk)?.to_bytes();
        let mut hasher = Sha256::new();
        hasher.update(VK_FINGERPRINT_TAG);
        hasher.update(&canonical);
        let digest = hasher.finalize();
        Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
    }

    fn unconstrained_public_inputs(&self, vk: &[u8]) -> Result<Vec<usize>, AdapterError> {
        Ok(ParsedVk::parse(vk)?.unconstrained_inputs())
    }

    fn malleate_proof(&self, proof: &[u8]) -> Option<Vec<u8>> {
        malleate_negate_ab(proof).ok()
    }
}
