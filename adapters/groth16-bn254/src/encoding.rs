use ark_bn254::{Fq, Fq2, Fr, G1Affine, G2Affine};
use ark_ec::AffineRepr;
use ark_ff::{BigInteger, PrimeField};
use soroban_zk_sentinel_core::adapter::AdapterError;

pub const FP_LEN: usize = 32;
pub const G1_LEN: usize = 64;
pub const G2_LEN: usize = 128;
pub const FR_LEN: usize = 32;
pub const FLAG_BITS: u8 = 0xc0;

fn malformed(message: impl Into<String>) -> AdapterError {
    AdapterError::Malformed(message.into())
}

pub fn fq_modulus_be() -> [u8; FP_LEN] {
    let mut out = [0u8; FP_LEN];
    out.copy_from_slice(&Fq::MODULUS.to_bytes_be());
    out
}

pub fn fr_modulus_be() -> [u8; FR_LEN] {
    let mut out = [0u8; FR_LEN];
    out.copy_from_slice(&Fr::MODULUS.to_bytes_be());
    out
}

pub fn parse_fq(bytes: &[u8]) -> Result<Fq, AdapterError> {
    if bytes.len() != FP_LEN {
        return Err(malformed(format!(
            "base field element must be {FP_LEN} bytes, got {}",
            bytes.len()
        )));
    }
    if bytes >= fq_modulus_be().as_slice() {
        return Err(malformed(
            "base field element is not canonical (>= modulus)",
        ));
    }
    Ok(Fq::from_be_bytes_mod_order(bytes))
}

pub fn parse_fr_canonical(bytes: &[u8]) -> Result<Fr, AdapterError> {
    if bytes.len() != FR_LEN {
        return Err(malformed(format!(
            "scalar must be {FR_LEN} bytes, got {}",
            bytes.len()
        )));
    }
    if bytes >= fr_modulus_be().as_slice() {
        return Err(malformed("scalar is not canonical (>= modulus)"));
    }
    Ok(Fr::from_be_bytes_mod_order(bytes))
}

pub fn encode_fq(value: &Fq) -> [u8; FP_LEN] {
    let mut out = [0u8; FP_LEN];
    out.copy_from_slice(&value.into_bigint().to_bytes_be());
    out
}

pub fn encode_fr(value: &Fr) -> [u8; FR_LEN] {
    let mut out = [0u8; FR_LEN];
    out.copy_from_slice(&value.into_bigint().to_bytes_be());
    out
}

pub fn parse_g1(bytes: &[u8]) -> Result<G1Affine, AdapterError> {
    if bytes.len() != G1_LEN {
        return Err(malformed(format!(
            "G1 point must be {G1_LEN} bytes, got {}",
            bytes.len()
        )));
    }
    if bytes[0] & FLAG_BITS != 0 {
        return Err(malformed("G1 point has flag bits set"));
    }
    if bytes.iter().all(|b| *b == 0) {
        return Ok(G1Affine::identity());
    }
    let x = parse_fq(&bytes[..FP_LEN])?;
    let y = parse_fq(&bytes[FP_LEN..])?;
    let point = G1Affine::new_unchecked(x, y);
    if !point.is_on_curve() {
        return Err(malformed("G1 point is not on the curve"));
    }
    Ok(point)
}

pub fn encode_g1(point: &G1Affine) -> [u8; G1_LEN] {
    let mut out = [0u8; G1_LEN];
    if let Some((x, y)) = point.xy() {
        out[..FP_LEN].copy_from_slice(&encode_fq(&x));
        out[FP_LEN..].copy_from_slice(&encode_fq(&y));
    }
    out
}

fn parse_fq2(bytes: &[u8]) -> Result<Fq2, AdapterError> {
    let c1 = parse_fq(&bytes[..FP_LEN])?;
    let c0 = parse_fq(&bytes[FP_LEN..])?;
    Ok(Fq2::new(c0, c1))
}

fn encode_fq2(value: &Fq2) -> [u8; 2 * FP_LEN] {
    let mut out = [0u8; 2 * FP_LEN];
    out[..FP_LEN].copy_from_slice(&encode_fq(&value.c1));
    out[FP_LEN..].copy_from_slice(&encode_fq(&value.c0));
    out
}

pub fn parse_g2(bytes: &[u8]) -> Result<G2Affine, AdapterError> {
    if bytes.len() != G2_LEN {
        return Err(malformed(format!(
            "G2 point must be {G2_LEN} bytes, got {}",
            bytes.len()
        )));
    }
    if bytes[0] & FLAG_BITS != 0 {
        return Err(malformed("G2 point has flag bits set"));
    }
    if bytes.iter().all(|b| *b == 0) {
        return Ok(G2Affine::identity());
    }
    let x = parse_fq2(&bytes[..2 * FP_LEN])?;
    let y = parse_fq2(&bytes[2 * FP_LEN..])?;
    let point = G2Affine::new_unchecked(x, y);
    if !point.is_on_curve() {
        return Err(malformed("G2 point is not on the curve"));
    }
    if !point.is_in_correct_subgroup_assuming_on_curve() {
        return Err(malformed("G2 point is not in the prime-order subgroup"));
    }
    Ok(point)
}

pub fn encode_g2(point: &G2Affine) -> [u8; G2_LEN] {
    let mut out = [0u8; G2_LEN];
    if let Some((x, y)) = point.xy() {
        out[..2 * FP_LEN].copy_from_slice(&encode_fq2(&x));
        out[2 * FP_LEN..].copy_from_slice(&encode_fq2(&y));
    }
    out
}

pub(crate) fn g2_coordinates(point: &G2Affine) -> Option<(Fq2, Fq2)> {
    point.xy()
}

pub(crate) fn g2_from_unchecked(x: Fq2, y: Fq2) -> G2Affine {
    G2Affine::new_unchecked(x, y)
}

pub(crate) fn g2_point_from_x(x: Fq2, greatest: bool) -> Option<G2Affine> {
    G2Affine::get_point_from_x_unchecked(x, greatest)
}

pub(crate) fn encode_fq2_pub(value: &Fq2) -> [u8; 2 * FP_LEN] {
    encode_fq2(value)
}

pub type Scalar = Fr;

pub fn scalar_from_u64(value: u64) -> Fr {
    Fr::from(value)
}
