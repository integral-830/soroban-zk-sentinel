use std::sync::OnceLock;
use std::time::Instant;

use ark_bn254::Fr;
use soroban_sdk::{Bytes, Env};
use soroban_zk_sentinel_checks::fuzz::{
    CHECK_FUZZ, MAX_FUZZ_INPUT, MAX_FUZZ_ITERATIONS, RULE_FUZZ_ACCEPTED, derive_case,
};
use soroban_zk_sentinel_checks::{
    FuzzConfig, FuzzVerdict, Outcome, SorobanContractTarget, ValidFixture, VerifierTarget,
    fuzz_one, run_fuzz,
};
use soroban_zk_sentinel_core::rng::SplitMix64;
use soroban_zk_sentinel_core::{Backend, CheckStatus, Error, FindingClass};
use soroban_zk_sentinel_groth16_bn254::encoding::encode_fr;
use soroban_zk_sentinel_groth16_bn254::prover::ToyWithdrawSetup;
use soroban_zk_sentinel_reference::Verifier;

struct Material {
    setup: ToyWithdrawSetup,
    fixture: ValidFixture,
}

fn material() -> &'static Material {
    static CELL: OnceLock<Material> = OnceLock::new();
    CELL.get_or_init(|| {
        let setup = ToyWithdrawSetup::new(1).unwrap();
        let p = setup
            .prove(
                7,
                encode_fr(&Fr::from(12345u64)),
                encode_fr(&Fr::from(1000u64)),
                2,
            )
            .unwrap();
        let fixture = ValidFixture {
            backend: Backend::Groth16Bn254,
            proof: p.proof,
            public_inputs: p.public_inputs.iter().map(|i| i.to_vec()).collect(),
            vk_fingerprint: None,
            protocol: "26".to_owned(),
            source: "toy".to_owned(),
        };
        Material { setup, fixture }
    })
}

struct Scripted<F: Fn(&[u8], &[Vec<u8>]) -> Outcome>(F);

impl<F: Fn(&[u8], &[Vec<u8>]) -> Outcome> VerifierTarget for Scripted<F> {
    fn verify(&self, p: &[u8], i: &[Vec<u8>]) -> Outcome {
        (self.0)(p, i)
    }
}

fn reference_target() -> SorobanContractTarget {
    let env = Env::default();
    let address = env.register(
        Verifier,
        (Bytes::from_slice(&env, &material().setup.vk_bytes),),
    );
    SorobanContractTarget::new(env, address, "verify").unwrap()
}

fn config(iterations: u64) -> FuzzConfig {
    FuzzConfig {
        seed: 5,
        iterations,
        max_seconds: None,
    }
}

#[test]
fn the_reference_verifier_survives_seeded_fuzzing_without_findings() {
    let m = material();
    let out = run_fuzz(&reference_target(), &m.fixture, config(300)).unwrap();
    assert!(
        out.findings.is_empty(),
        "{:?}",
        out.findings.iter().map(|f| &f.evidence).collect::<Vec<_>>()
    );
    assert_eq!(out.stats["fuzz_executions"], "300");
    assert_eq!(out.stats["fuzz_unexpected_acceptances"], "0");
    assert!(out.stats["fuzz_mode"].contains("not coverage-guided"));
    assert_eq!(out.checks[0].check_id, CHECK_FUZZ);
    assert_eq!(out.checks[0].status, CheckStatus::Executed);
}

#[test]
fn a_target_that_accepts_everything_is_caught_with_a_reproducible_input() {
    let m = material();
    let valid = m.fixture.proof.clone();
    let target = Scripted(move |_p: &[u8], _i: &[Vec<u8>]| {
        let _ = &valid;
        Outcome::Accepted
    });
    let out = run_fuzz(&target, &m.fixture, config(200)).unwrap();
    let finding = out
        .findings
        .iter()
        .find(|f| f.rule_id == RULE_FUZZ_ACCEPTED)
        .unwrap();
    assert_eq!(finding.class, FindingClass::ConfirmedRuntimeViolation);
    let repro = finding.reproduction.as_ref().unwrap();
    assert_eq!(repro.seed, Some(5));
    let data: Vec<u8> = (0..repro.input_hex.as_ref().unwrap().len() / 2)
        .map(|i| {
            u8::from_str_radix(&repro.input_hex.as_ref().unwrap()[2 * i..2 * i + 2], 16).unwrap()
        })
        .collect();
    assert_eq!(
        fuzz_one(&target, &m.fixture, &data),
        FuzzVerdict::UnexpectedAcceptance
    );
}

#[test]
fn a_target_that_rejects_the_valid_fixture_skips_fuzzing() {
    let m = material();
    let target = Scripted(|_: &[u8], _: &[Vec<u8>]| Outcome::RejectedFalse);
    let out = run_fuzz(&target, &m.fixture, config(10)).unwrap();
    assert_eq!(out.checks[0].status, CheckStatus::Skipped);
    assert!(out.findings.is_empty());
}

#[test]
fn panics_are_counted_and_reported_as_a_low_heuristic() {
    let m = material();
    let valid = m.fixture.proof.clone();
    let target = Scripted(move |p: &[u8], _: &[Vec<u8>]| {
        if p == valid.as_slice() {
            Outcome::Accepted
        } else if p.len().is_multiple_of(2) {
            Outcome::Panicked("x".to_owned())
        } else {
            Outcome::RejectedFalse
        }
    });
    let out = run_fuzz(&target, &m.fixture, config(200)).unwrap();
    assert!(out.stats["fuzz_untyped_panics"].parse::<u64>().unwrap() > 0);
    assert!(
        out.findings
            .iter()
            .any(|f| f.class == FindingClass::HeuristicSuspicion)
    );
}

#[test]
fn identical_seed_and_iterations_give_identical_results() {
    let m = material();
    let target = Scripted(|_: &[u8], _: &[Vec<u8>]| Outcome::RejectedFalse);
    let a = run_fuzz(&target, &m.fixture, config(100));
    let valid = m.fixture.proof.clone();
    let target = Scripted(move |p: &[u8], _: &[Vec<u8>]| {
        if p == valid.as_slice() {
            Outcome::Accepted
        } else {
            Outcome::RejectedFalse
        }
    });
    let a2 = run_fuzz(&target, &m.fixture, config(100)).unwrap();
    let b2 = run_fuzz(&target, &m.fixture, config(100)).unwrap();
    assert_eq!(a2.stats, b2.stats);
    assert_eq!(a2.findings, b2.findings);
    assert!(a.unwrap().checks[0].status == CheckStatus::Skipped);
    let other = run_fuzz(
        &target,
        &m.fixture,
        FuzzConfig {
            seed: 6,
            iterations: 100,
            max_seconds: None,
        },
    )
    .unwrap();
    assert_eq!(other.stats["fuzz_executions"], "100");
}

#[test]
fn iteration_and_time_bounds_are_validated_and_enforced() {
    let m = material();
    let valid = m.fixture.proof.clone();
    let target = Scripted(move |p: &[u8], _: &[Vec<u8>]| {
        if p == valid.as_slice() {
            Outcome::Accepted
        } else {
            Outcome::RejectedFalse
        }
    });
    for iterations in [0, MAX_FUZZ_ITERATIONS + 1] {
        assert!(matches!(
            run_fuzz(&target, &m.fixture, config(iterations)),
            Err(Error::InvalidTarget(_))
        ));
    }
    for seconds in [0u64, 3601] {
        let c = FuzzConfig {
            seed: 1,
            iterations: 10,
            max_seconds: Some(seconds),
        };
        assert!(matches!(
            run_fuzz(&target, &m.fixture, c),
            Err(Error::InvalidTarget(_))
        ));
    }
    let slow = Scripted(move |_: &[u8], _: &[Vec<u8>]| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        Outcome::Accepted
    });
    let start = Instant::now();
    let c = FuzzConfig {
        seed: 1,
        iterations: MAX_FUZZ_ITERATIONS,
        max_seconds: Some(1),
    };
    let out = run_fuzz(&slow, &m.fixture, c).unwrap();
    assert!(start.elapsed().as_secs() < 5);
    assert!(out.stats["fuzz_executions"].parse::<u64>().unwrap() < MAX_FUZZ_ITERATIONS);
}

#[test]
fn derive_case_is_total_and_bounded_for_hostile_data() {
    let m = material();
    assert_eq!(
        derive_case(&m.fixture, &[]),
        (m.fixture.proof.clone(), m.fixture.public_inputs.clone())
    );
    let mut rng = SplitMix64::new(77);
    for len in [1usize, 2, 3, 7, 64, 255, 4096, 100_000] {
        for _ in 0..30 {
            let mut data = vec![0u8; len];
            rng.fill(&mut data);
            let (proof, inputs) = derive_case(&m.fixture, &data);
            assert!(proof.len() <= 2 * m.fixture.proof.len() + 1);
            assert!(inputs.len() <= m.fixture.public_inputs.len() + 1);
            assert!(inputs.iter().all(|i| i.len() <= 40 || i.len() == 32));
        }
    }
    let _ = MAX_FUZZ_INPUT;
}

#[test]
fn fuzz_one_never_panics_on_arbitrary_bytes_against_the_real_verifier() {
    let m = material();
    let target = reference_target();
    let mut rng = SplitMix64::new(3);
    for _ in 0..120 {
        let mut data = vec![0u8; 1 + rng.below(96)];
        rng.fill(&mut data);
        assert_ne!(
            fuzz_one(&target, &m.fixture, &data),
            FuzzVerdict::UnexpectedAcceptance
        );
    }
    assert_eq!(
        fuzz_one(&target, &m.fixture, &[]),
        FuzzVerdict::ExpectedAcceptance
    );
}
