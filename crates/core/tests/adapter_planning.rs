use soroban_zk_sentinel_core::Backend;
use soroban_zk_sentinel_core::adapter::{
    AdapterError, ElementKind, InputMutationKind, MutationKind, ProofAdapter, ProofElement,
    plan_proof_mutations, plan_public_input_mutations,
};
use soroban_zk_sentinel_core::rng::SplitMix64;

struct Mock {
    modulus: Option<[u8; 32]>,
}

impl ProofAdapter for Mock {
    fn backend(&self) -> Backend {
        Backend::Groth16Bn254
    }
    fn proof_layout(&self) -> Vec<ProofElement> {
        vec![
            ProofElement {
                name: "a".into(),
                offset: 0,
                len: 8,
                kind: ElementKind::G1,
            },
            ProofElement {
                name: "b".into(),
                offset: 8,
                len: 16,
                kind: ElementKind::G2,
            },
            ProofElement {
                name: "c".into(),
                offset: 24,
                len: 8,
                kind: ElementKind::G1,
            },
            ProofElement {
                name: "d".into(),
                offset: 32,
                len: 4,
                kind: ElementKind::Opaque,
            },
        ]
    }
    fn validate_proof_encoding(&self, proof: &[u8]) -> Result<(), AdapterError> {
        if proof.len() == 36 {
            Ok(())
        } else {
            Err(AdapterError::Malformed("length".into()))
        }
    }
    fn point_variants(
        &self,
        _kind: ElementKind,
        valid: &[u8],
        _rng: &mut SplitMix64,
    ) -> Vec<(MutationKind, Vec<u8>)> {
        let mut off = valid.to_vec();
        off[0] ^= 0x40;
        vec![(MutationKind::FlagBitsSet, off)]
    }
    fn infinity_encoding(&self, kind: ElementKind) -> Option<Vec<u8>> {
        match kind {
            ElementKind::G1 => Some(vec![0; 8]),
            ElementKind::G2 => Some(vec![0; 16]),
            _ => None,
        }
    }
    fn scalar_modulus_be(&self) -> Option<[u8; 32]> {
        self.modulus
    }
    fn public_input_size(&self) -> usize {
        32
    }
}

fn modulus() -> [u8; 32] {
    let mut m = [0u8; 32];
    m[0] = 0x30;
    m[31] = 0x01;
    m
}

fn valid_proof() -> Vec<u8> {
    (1u8..=36).collect()
}

fn valid_inputs() -> Vec<Vec<u8>> {
    (1u8..=3)
        .map(|n| {
            let mut v = vec![0u8; 32];
            v[31] = n;
            v
        })
        .collect()
}

#[test]
fn proof_plan_is_deterministic_bounded_and_never_equals_the_valid_proof() {
    let adapter = Mock {
        modulus: Some(modulus()),
    };
    let a = plan_proof_mutations(&adapter, &valid_proof(), 7, 10_000);
    let b = plan_proof_mutations(&adapter, &valid_proof(), 7, 10_000);
    assert_eq!(a, b);
    let c = plan_proof_mutations(&adapter, &valid_proof(), 8, 10_000);
    assert_ne!(a, c);
    assert!(plan_proof_mutations(&adapter, &valid_proof(), 7, 5).len() == 5);
    assert!(a.iter().all(|m| m.bytes != valid_proof()));
    for (i, m) in a.iter().enumerate() {
        assert!(
            a.iter().skip(i + 1).all(|n| n.bytes != m.bytes),
            "duplicate mutation"
        );
    }
}

#[test]
fn proof_plan_covers_each_structural_mutation_family() {
    let adapter = Mock {
        modulus: Some(modulus()),
    };
    let plan = plan_proof_mutations(&adapter, &valid_proof(), 1, 10_000);
    for kind in [
        MutationKind::BitFlip,
        MutationKind::Truncate,
        MutationKind::Extend,
        MutationKind::ZeroElement,
        MutationKind::InfinityPoint,
        MutationKind::FlagBitsSet,
        MutationKind::SwapElements,
    ] {
        assert!(
            plan.iter().any(|m| m.kind == kind),
            "missing {}",
            kind.name()
        );
    }
    let swap = plan
        .iter()
        .find(|m| m.kind == MutationKind::SwapElements)
        .unwrap();
    assert_eq!(&swap.bytes[..8], &valid_proof()[24..32]);
    assert!(!plan.iter().any(|m| m.kind == MutationKind::NotInSubgroup));
}

#[test]
fn empty_and_tiny_proofs_do_not_panic() {
    let adapter = Mock { modulus: None };
    for proof in [vec![], vec![1u8], vec![0u8; 31]] {
        let _ = plan_proof_mutations(&adapter, &proof, 3, 1000);
    }
}

#[test]
fn input_plan_contains_field_boundaries_and_structure_mutations() {
    let adapter = Mock {
        modulus: Some(modulus()),
    };
    let (plan, unsupported) = plan_public_input_mutations(&adapter, &valid_inputs(), 10_000);
    assert!(unsupported.is_empty());
    for kind in [
        InputMutationKind::Zero,
        InputMutationKind::One,
        InputMutationKind::ModulusMinusOne,
        InputMutationKind::Modulus,
        InputMutationKind::ModulusPlusOne,
        InputMutationKind::AliasOfValid,
        InputMutationKind::MaxValue,
        InputMutationKind::ShortElement,
        InputMutationKind::LongElement,
        InputMutationKind::MissingInput,
        InputMutationKind::ExtraInput,
        InputMutationKind::WrongOrder,
    ] {
        assert!(
            plan.iter().any(|m| m.kind == kind),
            "missing {}",
            kind.name()
        );
    }
    let alias = plan
        .iter()
        .find(|m| m.kind == InputMutationKind::AliasOfValid && m.index == Some(1))
        .unwrap();
    let mut expected = modulus();
    expected[31] = expected[31].wrapping_add(2);
    assert_eq!(alias.inputs[1], expected.to_vec());
    let minus = plan
        .iter()
        .find(|m| m.kind == InputMutationKind::ModulusMinusOne)
        .unwrap();
    assert_eq!(minus.inputs[0][31], 0x00);
    assert_eq!(minus.inputs[0][0], 0x30);
}

#[test]
fn input_plan_reports_unsupported_boundaries_instead_of_skipping_silently() {
    let adapter = Mock { modulus: None };
    let (plan, unsupported) = plan_public_input_mutations(&adapter, &valid_inputs(), 10_000);
    assert_eq!(unsupported.len(), 4);
    assert!(!plan.iter().any(|m| m.kind == InputMutationKind::Modulus));
    assert!(plan.iter().any(|m| m.kind == InputMutationKind::Zero));
}

#[test]
fn input_plan_is_bounded_and_handles_empty_inputs() {
    let adapter = Mock {
        modulus: Some(modulus()),
    };
    assert_eq!(
        plan_public_input_mutations(&adapter, &valid_inputs(), 4)
            .0
            .len(),
        4
    );
    let (plan, _) = plan_public_input_mutations(&adapter, &[], 100);
    assert!(plan.iter().all(|m| m.kind == InputMutationKind::ExtraInput));
}

#[test]
fn rng_is_deterministic_and_below_respects_bounds() {
    let mut a = SplitMix64::new(5);
    let mut b = SplitMix64::new(5);
    for _ in 0..100 {
        assert_eq!(a.next_u64(), b.next_u64());
        assert!(a.below(7) < 7);
        b.below(7);
    }
    assert_eq!(SplitMix64::new(0).below(0), 0);
    let mut buf = [0u8; 13];
    SplitMix64::new(1).fill(&mut buf);
    assert!(buf.iter().any(|b| *b != 0));
}
