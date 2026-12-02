#![cfg(feature = "prover")]

use std::sync::OnceLock;

use ark_bn254::Fr;
use ark_ff::{BigInteger, PrimeField};
use soroban_zk_sentinel_core::adapter::{
    ElementKind, InputMutationKind, MutationKind, ProofAdapter, plan_proof_mutations,
    plan_public_input_mutations,
};
use soroban_zk_sentinel_core::rng::SplitMix64;
use soroban_zk_sentinel_groth16_bn254::encoding::{
    G1_LEN, G2_LEN, encode_fr, parse_fr_canonical, parse_g1, parse_g2,
};
use soroban_zk_sentinel_groth16_bn254::prover::{INPUT_AMOUNT, ToyProof, ToyWithdrawSetup};
use soroban_zk_sentinel_groth16_bn254::{
    Groth16Bn254Adapter, PROOF_LEN, ParsedProof, ParsedVk, malleate_negate_ab, verify,
};

struct Fixture {
    setup: ToyWithdrawSetup,
    proof: ToyProof,
}

fn fixture() -> &'static Fixture {
    static CELL: OnceLock<Fixture> = OnceLock::new();
    CELL.get_or_init(|| {
        let setup = ToyWithdrawSetup::new(1).unwrap();
        let proof = setup
            .prove(
                7,
                encode_fr(&Fr::from(12345u64)),
                encode_fr(&Fr::from(1000u64)),
                2,
            )
            .unwrap();
        Fixture { setup, proof }
    })
}

fn native_accepts(vk_bytes: &[u8], proof: &[u8], inputs: &[Vec<u8>]) -> bool {
    let Ok(vk) = ParsedVk::parse(vk_bytes) else {
        return false;
    };
    let Ok(proof) = ParsedProof::parse(proof) else {
        return false;
    };
    let mut scalars = Vec::new();
    for input in inputs {
        match parse_fr_canonical(input) {
            Ok(value) => scalars.push(value),
            Err(_) => return false,
        }
    }
    verify(&vk, &proof, &scalars)
}

fn inputs() -> Vec<Vec<u8>> {
    fixture()
        .proof
        .public_inputs
        .iter()
        .map(|i| i.to_vec())
        .collect()
}

#[test]
fn valid_fixture_verifies_natively_and_has_the_documented_shape() {
    let f = fixture();
    assert_eq!(f.proof.proof.len(), PROOF_LEN);
    assert_eq!(f.proof.public_inputs.len(), 4);
    assert!(native_accepts(&f.setup.vk_bytes, &f.proof.proof, &inputs()));
    Groth16Bn254Adapter
        .validate_proof_encoding(&f.proof.proof)
        .unwrap();
}

#[test]
fn proof_and_vk_encodings_round_trip_exactly() {
    let f = fixture();
    assert_eq!(
        ParsedProof::parse(&f.proof.proof).unwrap().to_bytes(),
        f.proof.proof
    );
    assert_eq!(
        ParsedVk::parse(&f.setup.vk_bytes).unwrap().to_bytes(),
        f.setup.vk_bytes
    );
}

#[test]
fn proofs_are_deterministic_for_a_fixed_seed() {
    let f = fixture();
    let again = f
        .setup
        .prove(
            7,
            encode_fr(&Fr::from(12345u64)),
            encode_fr(&Fr::from(1000u64)),
            2,
        )
        .unwrap();
    assert_eq!(again.proof, f.proof.proof);
}

#[test]
fn wrong_public_inputs_are_rejected() {
    let f = fixture();
    for i in 0..4 {
        let mut changed = inputs();
        changed[i] =
            encode_fr(&(Fr::from_be_bytes_mod_order(&changed[i]) + Fr::from(1u64))).to_vec();
        assert!(
            !native_accepts(&f.setup.vk_bytes, &f.proof.proof, &changed),
            "input {i}"
        );
    }
}

#[test]
fn every_planned_proof_mutation_is_rejected_by_parsing_or_verification() {
    let f = fixture();
    let plan = plan_proof_mutations(&Groth16Bn254Adapter, &f.proof.proof, 5, 400);
    assert!(plan.len() >= 30, "plan too small: {}", plan.len());
    for m in &plan {
        assert!(
            !native_accepts(&f.setup.vk_bytes, &m.bytes, &inputs()),
            "mutation accepted: {} ({})",
            m.description,
            m.kind.name()
        );
    }
}

#[test]
fn semantic_point_variants_are_rejected_by_the_strict_parser() {
    let f = fixture();
    let adapter = Groth16Bn254Adapter;
    let mut rng = SplitMix64::new(3);
    let a = &f.proof.proof[..G1_LEN];
    let b = &f.proof.proof[G1_LEN..G1_LEN + G2_LEN];
    for (kind, bytes) in adapter.point_variants(ElementKind::G1, a, &mut rng) {
        assert!(parse_g1(&bytes).is_err(), "G1 {} parsed", kind.name());
    }
    let g2_variants = adapter.point_variants(ElementKind::G2, b, &mut rng);
    for expected in [
        MutationKind::OffCurvePoint,
        MutationKind::CoordinateOutOfRange,
        MutationKind::FlagBitsSet,
        MutationKind::NotInSubgroup,
    ] {
        assert!(
            g2_variants.iter().any(|(k, _)| *k == expected),
            "no G2 {}",
            expected.name()
        );
    }
    for (kind, bytes) in g2_variants {
        assert!(parse_g2(&bytes).is_err(), "G2 {} parsed", kind.name());
    }
}

#[test]
fn not_in_subgroup_point_is_on_the_curve_but_rejected_only_by_the_subgroup_check() {
    let f = fixture();
    let b = &f.proof.proof[G1_LEN..G1_LEN + G2_LEN];
    let mut rng = SplitMix64::new(9);
    let (_, bytes) = Groth16Bn254Adapter
        .point_variants(ElementKind::G2, b, &mut rng)
        .into_iter()
        .find(|(k, _)| *k == MutationKind::NotInSubgroup)
        .unwrap();
    let err = parse_g2(&bytes).unwrap_err().to_string();
    assert!(err.contains("subgroup"), "{err}");
}

#[test]
fn point_at_infinity_is_a_valid_encoding_but_does_not_verify() {
    let f = fixture();
    let mut proof = f.proof.proof.clone();
    proof[..G1_LEN].fill(0);
    Groth16Bn254Adapter.validate_proof_encoding(&proof).unwrap();
    assert!(!native_accepts(&f.setup.vk_bytes, &proof, &inputs()));
}

#[test]
fn negating_a_and_b_yields_a_different_proof_that_still_verifies() {
    let f = fixture();
    let malleated = malleate_negate_ab(&f.proof.proof).unwrap();
    assert_ne!(malleated, f.proof.proof);
    assert!(native_accepts(&f.setup.vk_bytes, &malleated, &inputs()));
    assert_eq!(malleate_negate_ab(&malleated).unwrap(), f.proof.proof);
}

#[test]
fn input_plan_aliases_are_non_canonical_and_rejected_by_the_canonical_parser() {
    let f = fixture();
    let (plan, unsupported) = plan_public_input_mutations(&Groth16Bn254Adapter, &inputs(), 1000);
    assert!(unsupported.is_empty());
    let mut checked = 0;
    for m in plan.iter().filter(|m| m.kind.is_non_canonical()) {
        assert!(
            !native_accepts(&f.setup.vk_bytes, &f.proof.proof, &m.inputs),
            "{}",
            m.description
        );
        checked += 1;
    }
    assert!(checked >= 8);
    let alias = plan
        .iter()
        .find(|m| m.kind == InputMutationKind::AliasOfValid)
        .unwrap();
    let index = alias.index.unwrap();
    let reduced = Fr::from_be_bytes_mod_order(&alias.inputs[index]);
    assert_eq!(encode_fr(&reduced).to_vec(), inputs()[index]);
}

#[test]
fn scalar_modulus_matches_the_bn254_scalar_field() {
    let expected = Fr::MODULUS.to_bytes_be();
    assert_eq!(
        Groth16Bn254Adapter.scalar_modulus_be().unwrap().to_vec(),
        expected
    );
    assert!(parse_fr_canonical(&expected).is_err());
}

#[test]
fn unconstrained_public_inputs_are_detected_from_infinity_ic_points() {
    let f = fixture();
    let vk = ParsedVk::parse(&f.setup.vk_bytes).unwrap();
    assert!(vk.unconstrained_inputs().is_empty());
    let mut bytes = f.setup.vk_bytes.clone();
    let start = 448 + 64 * (INPUT_AMOUNT + 1);
    bytes[start..start + 64].fill(0);
    let flawed = ParsedVk::parse(&bytes).unwrap();
    assert_eq!(flawed.unconstrained_inputs(), vec![INPUT_AMOUNT]);
}

#[test]
fn hostile_bytes_never_panic_the_parsers() {
    let mut rng = SplitMix64::new(11);
    for len in [
        0usize, 1, 31, 32, 63, 64, 65, 127, 128, 129, 255, 256, 257, 1000,
    ] {
        for _ in 0..40 {
            let mut bytes = vec![0u8; len];
            rng.fill(&mut bytes);
            let _ = parse_g1(&bytes);
            let _ = parse_g2(&bytes);
            let _ = ParsedProof::parse(&bytes);
            let _ = ParsedVk::parse(&bytes);
            let _ = parse_fr_canonical(&bytes);
        }
    }
    let oversized_vk = vec![0u8; 448 + 64 * 200];
    assert!(ParsedVk::parse(&oversized_vk).is_err());
}

#[test]
fn verification_rejects_a_wrong_number_of_inputs() {
    let f = fixture();
    let mut short = inputs();
    short.pop();
    assert!(!native_accepts(&f.setup.vk_bytes, &f.proof.proof, &short));
}

#[test]
fn circuit_shapes_produce_the_documented_public_inputs_and_verify() {
    use soroban_zk_sentinel_groth16_bn254::prover::CircuitShape;
    for (shape, count) in [
        (CircuitShape::Full, 4usize),
        (CircuitShape::NoAmount, 3),
        (CircuitShape::NoAction, 2),
    ] {
        assert_eq!(shape.public_input_count(), count);
        let setup = ToyWithdrawSetup::with_shape(1, shape).unwrap();
        let proof = setup
            .prove(
                7,
                encode_fr(&Fr::from(12345u64)),
                encode_fr(&Fr::from(1000u64)),
                2,
            )
            .unwrap();
        assert_eq!(proof.public_inputs.len(), count);
        assert_eq!(
            ParsedVk::parse(&setup.vk_bytes)
                .unwrap()
                .public_input_count(),
            count
        );
        let inputs: Vec<Vec<u8>> = proof.public_inputs.iter().map(|i| i.to_vec()).collect();
        assert!(
            native_accepts(&setup.vk_bytes, &proof.proof, &inputs),
            "{shape:?}"
        );
    }
}
