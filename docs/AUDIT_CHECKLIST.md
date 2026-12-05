# Audit checklist

This checklist is keyed to the Soroban ZK Sentinel threat-model taxonomy. Each item cites a bug class and either the kit checks that cover it or a manual step. A clean kit run does not tick an item by itself, and the kit is not an audit.

## Public-input range (`public_input_range`)

Requirements: FR-06, FR-12

- [ ] **CL-01** Does the verifier reject every public input that is not below the scalar field modulus?
  - Kit checks: `ZKS-INPUT-NONCANONICAL-ACCEPTED`
- [ ] **CL-02** Are withdrawal amounts strictly positive?
  - Kit checks: `ZKS-AMOUNT-NONPOSITIVE-ACCEPTED`
  - Manual step: Confirm an upper bound against the token supply and decimals.

## Nullifier reuse and aliasing (`nullifier_reuse_aliasing`)

Requirements: FR-10, FR-12

- [ ] **CL-03** Is a nullifier accepted at most once?
  - Kit checks: `ZKS-NULLIFIER-REUSE`
- [ ] **CL-04** Are nullifiers required to be canonical before they are compared or stored?
  - Kit checks: `ZKS-NULLIFIER-ALIAS-ACCEPTED`
- [ ] **CL-05** Is the nullifier derivation domain-separated per pool and per note in the circuit?
  - Manual step: Review the circuit: the contract tests cannot see how the nullifier is derived.

## Non-atomic state update (`non_atomic_state_update`)

Requirements: FR-11

- [ ] **CL-06** Does a withdrawal that fails leave all pool state unchanged?
  - Kit checks: `ZKS-NULLIFIER-BURNED-BY-FAILURE`
- [ ] **CL-07** If the payout step fails, is the whole withdrawal reverted including the nullifier write?
  - Kit checks: `ZKS-NULLIFIER-BURNED-BY-FAILURE`
  - Manual step: Provide a payout failure hook to the target so the check can run; otherwise review every external call after a state write.

## Root handling (`root_handling`)

Requirements: FR-13

- [ ] **CL-08** Are roots that the pool never recorded rejected?
  - Kit checks: `ZKS-ROOT-UNKNOWN-ACCEPTED`
- [ ] **CL-09** Is the stale-root window explicit, bounded and enforced?
  - Kit checks: `ZKS-ROOT-STALE-ACCEPTED`, `ZKS-ROOT-HISTORY-UNBOUNDED`
  - Manual step: Document the window and set root_history_limit in the configuration.
- [ ] **CL-10** Who may add roots, and does the tree depth match the circuit?
  - Kit checks: `ZKS-LINT-MISSING-AUTH`
  - Manual step: Compare the contract's tree parameters with the circuit's.

## Unbound proof (`unbound_proof`)

Requirements: FR-16

- [ ] **CL-11** Are the recipient and the amount public inputs that the contract recomputes from its arguments?
  - Kit checks: `ZKS-PROOF-UNBOUND-RECIPIENT`, `ZKS-PROOF-UNBOUND-AMOUNT`
- [ ] **CL-12** Are the chain and the contract identifiers bound into the statement?
  - Manual step: The kit reports this check as unsupported; review the circuit's public inputs for a chain or contract identifier.
- [ ] **CL-13** Is the boolean result of every verification checked, and is an invalid proof refused?
  - Kit checks: `ZKS-LINT-UNCHECKED-VERIFY`, `ZKS-POOL-INVALID-PROOF-ACCEPTED`

## Key mismatch (`key_mismatch`)

Requirements: FR-15

- [ ] **CL-14** Does the deployed verifying key have the same fingerprint as the circuit artifact?
  - Kit checks: `ZKS-VK-MISMATCH`
- [ ] **CL-15** Was the verifying key produced by a trusted setup whose provenance you can verify?
  - Manual step: Out of scope for the kit: review the ceremony transcript or setup process.

## Unused public input (`unused_public_input`)

Requirements: FR-22

- [ ] **CL-16** Is every declared public input constrained and used?
  - Kit checks: `ZKS-VK-UNCONSTRAINED-INPUT`, `ZKS-LINT-UNUSED-PUBLIC-INPUT`, `ZKS-INPUT-MUTATION-ACCEPTED`
  - Manual step: Review the circuit for inputs that appear in no constraint.

## Malformed curve data (`malformed_curve_data`)

Requirements: FR-05

- [ ] **CL-17** Are malformed proofs and curve points rejected with a typed error instead of acceptance or an untyped panic?
  - Kit checks: `ZKS-PROOF-MUTATION-ACCEPTED`, `ZKS-VERIFIER-PANIC`, `ZKS-LINT-PANIC-ON-INPUT`

## Malleable proof (`malleable_proof`)

Requirements: FR-07

- [ ] **CL-18** Is uniqueness enforced through the nullifier and never through the proof bytes or their hash?
  - Kit checks: `ZKS-PROOF-MALLEABLE-REPLAY`

## Resource exhaustion (`resource_exhaustion`)

Requirements: FR-19, FR-20

- [ ] **CL-19** Does worst-case verification and withdrawal stay within the resource budget?
  - Kit checks: `ZKS-BUDGET-EXCEEDED`
  - Manual step: Measure the deployed Wasm: native test runs omit Wasm VM costs.

## Privileged key change (`privileged_key_change`)

Requirements: FR-17

- [ ] **CL-20** Do all functions that change the verifying key, the verifier, or the admin require the admin's authorisation?
  - Kit checks: `ZKS-LINT-MISSING-AUTH`
- [ ] **CL-21** Are key changes and upgrades protected by a delay, a multisig, or another guardrail?
  - Manual step: The kit does not model guardrails: review the governance of upgrade and key rotation paths.

## False privacy claim (`false_privacy_claim`)

Requirements: FR-18

- [ ] **CL-22** Do the privacy claims survive linkability through amounts, timing, recipients and the size of the anonymity set?
  - Manual step: The kit does not analyse privacy claims: review them against the actual anonymity set and metadata.

