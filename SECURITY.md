# Security policy

Soroban ZK Sentinel is pre-alpha pre-audit tooling. It is not an audit, and a clean report does not show that a contract is secure.

## Reporting a vulnerability in this repository

Report issues in the tool itself (for example a way to make it crash on hostile input, execute fixture data, or leak data) privately, not in a public issue.

Contact: **to be completed by the maintainer** (enable GitHub private vulnerability reporting or add a monitored address; tracked as ZKS-I005).

## Vulnerabilities in other people's contracts

If the tool helps you find a live, exploitable vulnerability in a deployed contract, follow coordinated disclosure: tell the maintainers of that contract privately, allow time to fix, and do not publish exploit details or add them to the corpus before they are fixed and the maintainers agree. The corpus is synthetic or limited to already-public, fixed cases.

## Scope of the tool

In scope: contract-side behaviour of ZK verifiers and the applications that call them. Out of scope: circuit soundness, trusted-setup integrity, proof-generation randomness, and cryptographic correctness of the proof system.
