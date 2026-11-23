#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VulnClass {
    PublicInputRange,
    NullifierReuseAliasing,
    NonAtomicStateUpdate,
    RootHandling,
    UnboundProof,
    KeyMismatch,
    UnusedPublicInput,
    MalformedCurveData,
    MalleableProof,
    ResourceExhaustion,
    PrivilegedKeyChange,
    FalsePrivacyClaim,
}

impl VulnClass {
    pub const ALL: [VulnClass; 12] = [
        VulnClass::PublicInputRange,
        VulnClass::NullifierReuseAliasing,
        VulnClass::NonAtomicStateUpdate,
        VulnClass::RootHandling,
        VulnClass::UnboundProof,
        VulnClass::KeyMismatch,
        VulnClass::UnusedPublicInput,
        VulnClass::MalformedCurveData,
        VulnClass::MalleableProof,
        VulnClass::ResourceExhaustion,
        VulnClass::PrivilegedKeyChange,
        VulnClass::FalsePrivacyClaim,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            VulnClass::PublicInputRange => "public_input_range",
            VulnClass::NullifierReuseAliasing => "nullifier_reuse_aliasing",
            VulnClass::NonAtomicStateUpdate => "non_atomic_state_update",
            VulnClass::RootHandling => "root_handling",
            VulnClass::UnboundProof => "unbound_proof",
            VulnClass::KeyMismatch => "key_mismatch",
            VulnClass::UnusedPublicInput => "unused_public_input",
            VulnClass::MalformedCurveData => "malformed_curve_data",
            VulnClass::MalleableProof => "malleable_proof",
            VulnClass::ResourceExhaustion => "resource_exhaustion",
            VulnClass::PrivilegedKeyChange => "privileged_key_change",
            VulnClass::FalsePrivacyClaim => "false_privacy_claim",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            VulnClass::PublicInputRange => "Public-input range",
            VulnClass::NullifierReuseAliasing => "Nullifier reuse and aliasing",
            VulnClass::NonAtomicStateUpdate => "Non-atomic state update",
            VulnClass::RootHandling => "Root handling",
            VulnClass::UnboundProof => "Unbound proof",
            VulnClass::KeyMismatch => "Key mismatch",
            VulnClass::UnusedPublicInput => "Unused public input",
            VulnClass::MalformedCurveData => "Malformed curve data",
            VulnClass::MalleableProof => "Malleable proof",
            VulnClass::ResourceExhaustion => "Resource exhaustion",
            VulnClass::PrivilegedKeyChange => "Privileged key change",
            VulnClass::FalsePrivacyClaim => "False privacy claim",
        }
    }

    pub fn requirements(self) -> &'static [&'static str] {
        match self {
            VulnClass::PublicInputRange => &["FR-06", "FR-12"],
            VulnClass::NullifierReuseAliasing => &["FR-10", "FR-12"],
            VulnClass::NonAtomicStateUpdate => &["FR-11"],
            VulnClass::RootHandling => &["FR-13"],
            VulnClass::UnboundProof => &["FR-16"],
            VulnClass::KeyMismatch => &["FR-15"],
            VulnClass::UnusedPublicInput => &["FR-22"],
            VulnClass::MalformedCurveData => &["FR-05"],
            VulnClass::MalleableProof => &["FR-07"],
            VulnClass::ResourceExhaustion => &["FR-19", "FR-20"],
            VulnClass::PrivilegedKeyChange => &["FR-17"],
            VulnClass::FalsePrivacyClaim => &["FR-18"],
        }
    }

    pub fn from_slug(slug: &str) -> Option<VulnClass> {
        VulnClass::ALL.into_iter().find(|c| c.slug() == slug)
    }
}
