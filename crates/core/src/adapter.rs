use std::fmt;

use crate::config::Backend;
use crate::rng::SplitMix64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterError {
    Malformed(String),
    Unsupported(String),
}

impl fmt::Display for AdapterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AdapterError::Malformed(m) => write!(f, "malformed input: {m}"),
            AdapterError::Unsupported(m) => write!(f, "unsupported: {m}"),
        }
    }
}

impl std::error::Error for AdapterError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ElementKind {
    G1,
    G2,
    Scalar,
    Opaque,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofElement {
    pub name: String,
    pub offset: usize,
    pub len: usize,
    pub kind: ElementKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MutationKind {
    BitFlip,
    Truncate,
    Extend,
    ZeroElement,
    OffCurvePoint,
    CoordinateOutOfRange,
    FlagBitsSet,
    InfinityPoint,
    NotInSubgroup,
    SwapElements,
}

impl MutationKind {
    pub fn name(self) -> &'static str {
        match self {
            MutationKind::BitFlip => "bit_flip",
            MutationKind::Truncate => "truncate",
            MutationKind::Extend => "extend",
            MutationKind::ZeroElement => "zero_element",
            MutationKind::OffCurvePoint => "off_curve_point",
            MutationKind::CoordinateOutOfRange => "coordinate_out_of_range",
            MutationKind::FlagBitsSet => "flag_bits_set",
            MutationKind::InfinityPoint => "infinity_point",
            MutationKind::NotInSubgroup => "not_in_subgroup",
            MutationKind::SwapElements => "swap_elements",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofMutation {
    pub kind: MutationKind,
    pub description: String,
    pub bytes: Vec<u8>,
}

pub trait ProofAdapter {
    fn backend(&self) -> Backend;

    fn proof_layout(&self) -> Vec<ProofElement>;

    fn validate_proof_encoding(&self, proof: &[u8]) -> Result<(), AdapterError>;

    fn point_variants(
        &self,
        kind: ElementKind,
        valid: &[u8],
        rng: &mut SplitMix64,
    ) -> Vec<(MutationKind, Vec<u8>)>;

    fn infinity_encoding(&self, kind: ElementKind) -> Option<Vec<u8>>;

    fn scalar_modulus_be(&self) -> Option<[u8; 32]>;

    fn public_input_size(&self) -> usize;

    fn unsupported_mutations(&self) -> Vec<(MutationKind, String)> {
        Vec::new()
    }

    fn vk_fingerprint(&self, _vk: &[u8]) -> Result<String, AdapterError> {
        Err(AdapterError::Unsupported(
            "this adapter does not define a verifying-key fingerprint".to_owned(),
        ))
    }

    fn unconstrained_public_inputs(&self, _vk: &[u8]) -> Result<Vec<usize>, AdapterError> {
        Err(AdapterError::Unsupported(
            "this adapter cannot analyse verifying keys for unconstrained inputs".to_owned(),
        ))
    }

    fn malleate_proof(&self, _proof: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

pub fn plan_proof_mutations(
    adapter: &dyn ProofAdapter,
    valid_proof: &[u8],
    seed: u64,
    max: usize,
) -> Vec<ProofMutation> {
    let mut rng = SplitMix64::new(seed);
    let layout = adapter.proof_layout();
    let mut out: Vec<ProofMutation> = Vec::new();

    let push =
        |out: &mut Vec<ProofMutation>, kind: MutationKind, description: String, bytes: Vec<u8>| {
            if bytes != valid_proof && !out.iter().any(|m| m.bytes == bytes) {
                out.push(ProofMutation {
                    kind,
                    description,
                    bytes,
                });
            }
        };

    let len = valid_proof.len();
    for cut in [
        0usize,
        1,
        len / 2,
        len.saturating_sub(32),
        len.saturating_sub(1),
    ] {
        if cut < len {
            push(
                &mut out,
                MutationKind::Truncate,
                format!("truncate proof to {cut} bytes"),
                valid_proof[..cut].to_vec(),
            );
        }
    }
    for extra in [1usize, 32, 64] {
        let mut bytes = valid_proof.to_vec();
        let mut tail = vec![0u8; extra];
        rng.fill(&mut tail);
        bytes.extend_from_slice(&tail);
        push(
            &mut out,
            MutationKind::Extend,
            format!("append {extra} bytes"),
            bytes,
        );
    }

    for element in &layout {
        let end = element.offset + element.len;
        if end > len {
            continue;
        }
        let original = &valid_proof[element.offset..end];
        let mut bit_positions = vec![(0usize, 7u8), (element.len - 1, 0u8)];
        for _ in 0..3 {
            bit_positions.push((rng.below(element.len), (rng.below(8)) as u8));
        }
        for (byte, bit) in bit_positions {
            let mut bytes = valid_proof.to_vec();
            bytes[element.offset + byte] ^= 1 << bit;
            push(
                &mut out,
                MutationKind::BitFlip,
                format!("flip bit {bit} of byte {byte} in element {}", element.name),
                bytes,
            );
        }
        if matches!(element.kind, ElementKind::G1 | ElementKind::G2) {
            if let Some(infinity) = adapter.infinity_encoding(element.kind)
                && infinity.len() == element.len
            {
                let mut bytes = valid_proof.to_vec();
                bytes[element.offset..end].copy_from_slice(&infinity);
                push(
                    &mut out,
                    MutationKind::InfinityPoint,
                    format!("point at infinity in element {}", element.name),
                    bytes,
                );
            }
            for (kind, replacement) in adapter.point_variants(element.kind, original, &mut rng) {
                if replacement.len() != element.len {
                    continue;
                }
                let mut bytes = valid_proof.to_vec();
                bytes[element.offset..end].copy_from_slice(&replacement);
                push(
                    &mut out,
                    kind,
                    format!("{} in element {}", kind.name(), element.name),
                    bytes,
                );
            }
        }
        let mut zeroed = valid_proof.to_vec();
        zeroed[element.offset..end].fill(0);
        push(
            &mut out,
            MutationKind::ZeroElement,
            format!("zero element {}", element.name),
            zeroed,
        );
    }

    for (i, a) in layout.iter().enumerate() {
        for b in layout.iter().skip(i + 1) {
            if a.kind == b.kind
                && a.len == b.len
                && a.offset + a.len <= len
                && b.offset + b.len <= len
            {
                let mut bytes = valid_proof.to_vec();
                let first = valid_proof[a.offset..a.offset + a.len].to_vec();
                let second = valid_proof[b.offset..b.offset + b.len].to_vec();
                bytes[a.offset..a.offset + a.len].copy_from_slice(&second);
                bytes[b.offset..b.offset + b.len].copy_from_slice(&first);
                push(
                    &mut out,
                    MutationKind::SwapElements,
                    format!("swap elements {} and {}", a.name, b.name),
                    bytes,
                );
            }
        }
    }

    out.truncate(max);
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InputMutationKind {
    Zero,
    One,
    ModulusMinusOne,
    Modulus,
    ModulusPlusOne,
    AliasOfValid,
    MaxValue,
    ShortElement,
    LongElement,
    MissingInput,
    ExtraInput,
    WrongOrder,
}

impl InputMutationKind {
    pub fn name(self) -> &'static str {
        match self {
            InputMutationKind::Zero => "zero",
            InputMutationKind::One => "one",
            InputMutationKind::ModulusMinusOne => "modulus_minus_one",
            InputMutationKind::Modulus => "modulus",
            InputMutationKind::ModulusPlusOne => "modulus_plus_one",
            InputMutationKind::AliasOfValid => "alias_of_valid",
            InputMutationKind::MaxValue => "max_value",
            InputMutationKind::ShortElement => "short_element",
            InputMutationKind::LongElement => "long_element",
            InputMutationKind::MissingInput => "missing_input",
            InputMutationKind::ExtraInput => "extra_input",
            InputMutationKind::WrongOrder => "wrong_order",
        }
    }

    pub fn is_non_canonical(self) -> bool {
        matches!(
            self,
            InputMutationKind::Modulus
                | InputMutationKind::ModulusPlusOne
                | InputMutationKind::AliasOfValid
                | InputMutationKind::MaxValue
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputMutation {
    pub kind: InputMutationKind,
    pub index: Option<usize>,
    pub description: String,
    pub inputs: Vec<Vec<u8>>,
}

fn add_be(a: &[u8; 32], b: &[u8; 32]) -> Option<[u8; 32]> {
    let mut out = [0u8; 32];
    let mut carry = 0u16;
    for i in (0..32).rev() {
        let sum = a[i] as u16 + b[i] as u16 + carry;
        out[i] = (sum & 0xff) as u8;
        carry = sum >> 8;
    }
    if carry == 0 { Some(out) } else { None }
}

fn sub_one_be(a: &[u8; 32]) -> [u8; 32] {
    let mut out = *a;
    for i in (0..32).rev() {
        if out[i] == 0 {
            out[i] = 0xff;
        } else {
            out[i] -= 1;
            break;
        }
    }
    out
}

fn one_be() -> [u8; 32] {
    let mut one = [0u8; 32];
    one[31] = 1;
    one
}

pub fn plan_public_input_mutations(
    adapter: &dyn ProofAdapter,
    valid_inputs: &[Vec<u8>],
    max: usize,
) -> (Vec<InputMutation>, Vec<(InputMutationKind, String)>) {
    let mut out: Vec<InputMutation> = Vec::new();
    let mut unsupported: Vec<(InputMutationKind, String)> = Vec::new();
    let size = adapter.public_input_size();
    let modulus = adapter.scalar_modulus_be();
    let sized = size == 32;
    if modulus.is_none() || !sized {
        for kind in [
            InputMutationKind::Modulus,
            InputMutationKind::ModulusMinusOne,
            InputMutationKind::ModulusPlusOne,
            InputMutationKind::AliasOfValid,
        ] {
            unsupported.push((
                kind,
                "adapter does not expose a 32-byte scalar field modulus".to_owned(),
            ));
        }
    }

    let push = |out: &mut Vec<InputMutation>,
                kind: InputMutationKind,
                index: Option<usize>,
                description: String,
                inputs: Vec<Vec<u8>>| {
        if inputs != valid_inputs && !out.iter().any(|m| m.inputs == inputs) {
            out.push(InputMutation {
                kind,
                index,
                description,
                inputs,
            });
        }
    };

    for index in 0..valid_inputs.len() {
        let replace = |value: Vec<u8>| {
            let mut inputs = valid_inputs.to_vec();
            inputs[index] = value;
            inputs
        };
        let mut values: Vec<(InputMutationKind, Vec<u8>)> = vec![
            (InputMutationKind::Zero, vec![0u8; size]),
            (InputMutationKind::MaxValue, vec![0xffu8; size]),
        ];
        if sized {
            values.push((InputMutationKind::One, one_be().to_vec()));
        }
        if let (Some(modulus), true) = (modulus, sized) {
            values.push((InputMutationKind::Modulus, modulus.to_vec()));
            values.push((
                InputMutationKind::ModulusMinusOne,
                sub_one_be(&modulus).to_vec(),
            ));
            if let Some(plus_one) = add_be(&modulus, &one_be()) {
                values.push((InputMutationKind::ModulusPlusOne, plus_one.to_vec()));
            }
            if let Ok(original) = <[u8; 32]>::try_from(valid_inputs[index].as_slice())
                && let Some(alias) = add_be(&original, &modulus)
            {
                values.push((InputMutationKind::AliasOfValid, alias.to_vec()));
            }
        }
        for (kind, value) in values {
            push(
                &mut out,
                kind,
                Some(index),
                format!("input {index} = {}", kind.name()),
                replace(value),
            );
        }
        let original = &valid_inputs[index];
        if !original.is_empty() {
            push(
                &mut out,
                InputMutationKind::ShortElement,
                Some(index),
                format!("input {index} truncated by one byte"),
                replace(original[..original.len() - 1].to_vec()),
            );
        }
        let mut longer = original.clone();
        longer.push(0);
        push(
            &mut out,
            InputMutationKind::LongElement,
            Some(index),
            format!("input {index} extended by one byte"),
            replace(longer),
        );
    }

    if !valid_inputs.is_empty() {
        push(
            &mut out,
            InputMutationKind::MissingInput,
            None,
            "last public input removed".to_owned(),
            valid_inputs[..valid_inputs.len() - 1].to_vec(),
        );
    }
    let mut extra = valid_inputs.to_vec();
    extra.push(vec![0u8; size]);
    push(
        &mut out,
        InputMutationKind::ExtraInput,
        None,
        "one extra public input appended".to_owned(),
        extra,
    );
    for i in 0..valid_inputs.len().saturating_sub(1) {
        let mut swapped = valid_inputs.to_vec();
        swapped.swap(i, i + 1);
        push(
            &mut out,
            InputMutationKind::WrongOrder,
            Some(i),
            format!("inputs {i} and {} swapped", i + 1),
            swapped,
        );
    }

    out.truncate(max);
    (out, unsupported)
}
