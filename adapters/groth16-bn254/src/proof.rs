use ark_bn254::{Bn254, Fr, G1Affine, G1Projective, G2Affine};
use ark_ec::{AffineRepr, CurveGroup, pairing::Pairing};
use ark_ff::Zero;
use soroban_zk_sentinel_core::adapter::AdapterError;

use crate::encoding::{G1_LEN, G2_LEN, encode_g1, encode_g2, parse_g1, parse_g2};

pub const PROOF_LEN: usize = G1_LEN + G2_LEN + G1_LEN;
pub const VK_FIXED_LEN: usize = G1_LEN + 3 * G2_LEN;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedProof {
    pub a: G1Affine,
    pub b: G2Affine,
    pub c: G1Affine,
}

impl ParsedProof {
    pub fn parse(bytes: &[u8]) -> Result<Self, AdapterError> {
        if bytes.len() != PROOF_LEN {
            return Err(AdapterError::Malformed(format!(
                "proof must be {PROOF_LEN} bytes, got {}",
                bytes.len()
            )));
        }
        Ok(ParsedProof {
            a: parse_g1(&bytes[..G1_LEN])?,
            b: parse_g2(&bytes[G1_LEN..G1_LEN + G2_LEN])?,
            c: parse_g1(&bytes[G1_LEN + G2_LEN..])?,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PROOF_LEN);
        out.extend_from_slice(&encode_g1(&self.a));
        out.extend_from_slice(&encode_g2(&self.b));
        out.extend_from_slice(&encode_g1(&self.c));
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedVk {
    pub alpha: G1Affine,
    pub beta: G2Affine,
    pub gamma: G2Affine,
    pub delta: G2Affine,
    pub ic: Vec<G1Affine>,
}

pub const MAX_IC_POINTS: usize = 65;

impl ParsedVk {
    pub fn parse(bytes: &[u8]) -> Result<Self, AdapterError> {
        if bytes.len() < VK_FIXED_LEN + G1_LEN
            || !(bytes.len() - VK_FIXED_LEN).is_multiple_of(G1_LEN)
        {
            return Err(AdapterError::Malformed(format!(
                "verifying key must be {VK_FIXED_LEN} + n*{G1_LEN} bytes with n >= 1, got {}",
                bytes.len()
            )));
        }
        let ic_count = (bytes.len() - VK_FIXED_LEN) / G1_LEN;
        if ic_count > MAX_IC_POINTS {
            return Err(AdapterError::Malformed(format!(
                "verifying key has {ic_count} IC points, limit is {MAX_IC_POINTS}"
            )));
        }
        let mut offset = 0;
        let alpha = parse_g1(&bytes[offset..offset + G1_LEN])?;
        offset += G1_LEN;
        let beta = parse_g2(&bytes[offset..offset + G2_LEN])?;
        offset += G2_LEN;
        let gamma = parse_g2(&bytes[offset..offset + G2_LEN])?;
        offset += G2_LEN;
        let delta = parse_g2(&bytes[offset..offset + G2_LEN])?;
        offset += G2_LEN;
        let mut ic = Vec::with_capacity(ic_count);
        for _ in 0..ic_count {
            ic.push(parse_g1(&bytes[offset..offset + G1_LEN])?);
            offset += G1_LEN;
        }
        Ok(ParsedVk {
            alpha,
            beta,
            gamma,
            delta,
            ic,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&encode_g1(&self.alpha));
        out.extend_from_slice(&encode_g2(&self.beta));
        out.extend_from_slice(&encode_g2(&self.gamma));
        out.extend_from_slice(&encode_g2(&self.delta));
        for point in &self.ic {
            out.extend_from_slice(&encode_g1(point));
        }
        out
    }

    pub fn public_input_count(&self) -> usize {
        self.ic.len() - 1
    }

    pub fn unconstrained_inputs(&self) -> Vec<usize> {
        self.ic
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, point)| point.is_zero())
            .map(|(i, _)| i - 1)
            .collect()
    }
}

pub fn verify(vk: &ParsedVk, proof: &ParsedProof, inputs: &[Fr]) -> bool {
    if inputs.len() != vk.public_input_count() {
        return false;
    }
    let mut acc: G1Projective = vk.ic[0].into_group();
    for (input, point) in inputs.iter().zip(vk.ic.iter().skip(1)) {
        acc += *point * input;
    }
    let vk_x = acc.into_affine();
    Bn254::multi_pairing(
        [proof.a, -vk.alpha, -vk_x, -proof.c],
        [proof.b, vk.beta, vk.gamma, vk.delta],
    )
    .is_zero()
}

pub fn malleate_negate_ab(proof: &[u8]) -> Result<Vec<u8>, AdapterError> {
    let parsed = ParsedProof::parse(proof)?;
    Ok(ParsedProof {
        a: -parsed.a,
        b: -parsed.b,
        c: parsed.c,
    }
    .to_bytes())
}
