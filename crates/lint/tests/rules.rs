use soroban_zk_sentinel_core::{Confidence, FindingClass, Severity};
use soroban_zk_sentinel_lint::{
    LintError, MAX_NESTING_DEPTH, RULE_MISSING_AUTH, RULE_PANIC_ON_INPUT, RULE_UNCHECKED_VERIFY,
    RULE_UNUSED_PUBLIC_INPUT, analyze_source,
};

fn rules(source: &str) -> Vec<String> {
    analyze_source("lib.rs", source)
        .unwrap()
        .findings
        .into_iter()
        .map(|f| f.rule_id)
        .collect()
}

fn wrap(body: &str) -> String {
    format!("#[contractimpl]\nimpl C {{\n{body}\n}}\n")
}

#[test]
fn missing_auth_fails_on_an_unauthorised_key_change() {
    let src = wrap(
        "pub fn set_vk(env: Env, vk: Bytes) { env.storage().instance().set(&DataKey::Vk, &vk); }",
    );
    assert_eq!(rules(&src), vec![RULE_MISSING_AUTH]);
}

#[test]
fn missing_auth_fails_on_admin_named_functions_and_admin_state_writes() {
    assert_eq!(
        rules(&wrap(
            "pub fn upgrade(env: Env, hash: BytesN<32>) { env.deployer().update_current_contract_wasm(hash); }"
        )),
        vec![RULE_MISSING_AUTH]
    );
    let src = wrap(
        "pub fn rotate(env: Env, a: Address) { env.storage().instance().set(&DataKey::Admin, &a); }",
    );
    assert_eq!(rules(&src), vec![RULE_MISSING_AUTH]);
}

#[test]
fn missing_auth_passes_when_the_caller_is_authorised() {
    let src = wrap(
        "pub fn set_vk(env: Env, admin: Address, vk: Bytes) { admin.require_auth(); env.storage().instance().set(&DataKey::Vk, &vk); }",
    );
    assert!(rules(&src).is_empty());
    let src = wrap(
        "pub fn set_vk(env: Env, vk: Bytes) { let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap(); admin.require_auth(); env.storage().instance().set(&DataKey::Vk, &vk); }",
    );
    assert!(rules(&src).is_empty());
}

#[test]
fn missing_auth_ignores_constructors_and_unrelated_writes() {
    let src = wrap(
        "pub fn __constructor(env: Env, vk: Bytes) { env.storage().instance().set(&DataKey::Vk, &vk); }\npub fn record(env: Env, n: BytesN<32>) { env.storage().persistent().set(&DataKey::Nullifier(n), &true); }",
    );
    assert!(rules(&src).is_empty());
}

#[test]
fn unchecked_verify_fails_for_every_way_of_dropping_the_result() {
    for stmt in [
        "client.verify(&proof, &inputs);",
        "let _ = client.verify(&proof, &inputs);",
        "client.verify(&proof, &inputs).unwrap();",
        "client.try_verify(&proof, &inputs).expect(\"x\");",
        "verify(&proof, &inputs)?;",
        "bn.pairing_check(a, b);",
    ] {
        let src = wrap(&format!(
            "pub fn go(env: Env, proof: Bytes, inputs: Vec<BytesN<32>>) {{ {stmt} }}"
        ));
        assert!(
            rules(&src).contains(&RULE_UNCHECKED_VERIFY.to_owned()),
            "not flagged: {stmt}"
        );
    }
}

#[test]
fn unchecked_verify_passes_when_the_result_is_used() {
    for body in [
        "if !client.verify(&proof, &inputs) { return Err(E::Bad); } Ok(())",
        "let ok = client.verify(&proof, &inputs); if !ok { return Err(E::Bad); } Ok(())",
        "assert!(client.verify(&proof, &inputs)); Ok(())",
        "Ok(client.verify(&proof, &inputs))",
        "match client.verify(&proof, &inputs) { true => Ok(()), false => Err(E::Bad) }",
    ] {
        let src = wrap(&format!(
            "pub fn go(env: Env, proof: Bytes, inputs: Vec<BytesN<32>>) -> Result<(), E> {{ {body} }}"
        ));
        assert!(
            !rules(&src).contains(&RULE_UNCHECKED_VERIFY.to_owned()),
            "false positive: {body}"
        );
    }
}

#[test]
fn unchecked_verify_applies_to_helper_functions_too() {
    let src = "fn helper(c: &Client) { c.verify(&p, &i); }";
    assert_eq!(rules(src), vec![RULE_UNCHECKED_VERIFY]);
}

#[test]
fn panic_on_input_fails_for_unwrap_expect_and_indexing_of_arguments() {
    for body in [
        "let raw: BytesN<64> = proof.slice(0..64).try_into().unwrap();",
        "let raw = proof.get(0).expect(\"empty\");",
        "let first = inputs[0].clone();",
        "let copy = proof.clone(); let raw: BytesN<4> = copy.try_into().unwrap();",
    ] {
        let src = wrap(&format!(
            "pub fn go(env: Env, proof: Bytes, inputs: Vec<BytesN<32>>) {{ {body} }}"
        ));
        assert!(
            rules(&src).contains(&RULE_PANIC_ON_INPUT.to_owned()),
            "not flagged: {body}"
        );
    }
    let src = wrap(
        "pub fn go(env: Env, proof: Bytes) { let raw: BytesN<64> = proof.slice(0..64).try_into().unwrap(); }",
    );
    let finding = &analyze_source("lib.rs", &src).unwrap().findings[0];
    assert_eq!(finding.class, FindingClass::StaticWarning);
    assert_eq!(finding.confidence, Confidence::Low);
    assert_eq!(finding.severity, Severity::Medium);
}

#[test]
fn panic_on_input_passes_for_internal_state_and_checked_handling() {
    for body in [
        "let vk: Bytes = env.storage().instance().get(&DataKey::Vk).unwrap(); let _ = vk;",
        "let raw: Result<BytesN<64>, _> = proof.slice(0..64).try_into(); let _ = raw.map_err(|_| E::Bad)?;",
        "if proof.len() != 256 { return Err(E::Bad); }",
    ] {
        let src = wrap(&format!(
            "pub fn go(env: Env, proof: Bytes) -> Result<(), E> {{ {body} Ok(()) }}"
        ));
        assert!(
            !rules(&src).contains(&RULE_PANIC_ON_INPUT.to_owned()),
            "false positive: {body}"
        );
    }
}

#[test]
fn unused_public_input_fails_when_the_parameter_is_ignored_or_only_measured() {
    let ignored = wrap(
        "pub fn verify(env: Env, proof: Bytes, public_inputs: Vec<BytesN<32>>) -> bool { proof.len() == 256 }",
    );
    assert_eq!(rules(&ignored), vec![RULE_UNUSED_PUBLIC_INPUT]);
    let measured = wrap(
        "pub fn verify(env: Env, proof: Bytes, public_inputs: Vec<BytesN<32>>) -> bool { public_inputs.len() == 4 && proof.len() == 256 }",
    );
    assert_eq!(rules(&measured), vec![RULE_UNUSED_PUBLIC_INPUT]);
}

#[test]
fn unused_public_input_passes_when_the_inputs_are_read() {
    let used = wrap(
        "pub fn verify(env: Env, proof: Bytes, public_inputs: Vec<BytesN<32>>) -> bool { for i in public_inputs.iter() { let _ = i; } proof.len() == 256 }",
    );
    assert!(rules(&used).is_empty());
    let in_macro = wrap(
        "pub fn verify(env: Env, proof: Bytes, pub_signals: Vec<BytesN<32>>) -> bool { assert!(pub_signals.get(0).is_some()); proof.len() == 256 }",
    );
    assert!(rules(&in_macro).is_empty());
}

#[test]
fn test_modules_and_non_contract_impls_are_ignored() {
    let src = "#[cfg(test)]\nmod tests { fn t(c: &Client) { c.verify(&p, &i); } }\nimpl Plain { pub fn set_vk(&self) { self.s.set(&Vk, 1); } }\n";
    assert!(rules(src).is_empty());
}

#[test]
fn findings_carry_locations_requirements_and_are_sorted() {
    let src = "fn helper(c: &Client) {\n    c.verify(&p, &i);\n}\nfn other(c: &Client) {\n    c.verify(&p, &i);\n}\n";
    let analysis = analyze_source("src/lib.rs", src).unwrap();
    assert_eq!(analysis.findings.len(), 2);
    let first = analysis.findings[0].location.as_ref().unwrap();
    assert_eq!((first.file.as_str(), first.line), ("src/lib.rs", Some(2)));
    assert!(first.column.unwrap() >= 1);
    assert_eq!(
        analysis.findings[1].location.as_ref().unwrap().line,
        Some(5)
    );
    assert!(
        analysis
            .findings
            .iter()
            .all(|f| f.requirements == vec!["FR-22".to_owned()])
    );
}

#[test]
fn syntax_errors_are_reported_with_a_location_and_never_panic() {
    let err = analyze_source("bad.rs", "fn broken( {").unwrap_err();
    assert!(matches!(err, LintError::Parse { line: 1, .. }), "{err:?}");
    assert!(err.to_string().starts_with("bad.rs:1:"));
    for hostile in ["", "\u{0}", "fn", "}}}}", "#[contractimpl] impl"] {
        let _ = analyze_source("h.rs", hostile);
    }
    let too_deep = format!("fn f() {{ {}1{} }}", "(".repeat(300), ")".repeat(300));
    assert!(matches!(
        analyze_source("deep.rs", &too_deep),
        Err(LintError::TooDeep {
            limit: MAX_NESTING_DEPTH,
            ..
        })
    ));
    let within_limit = format!("fn f() {{ {}1{} }}", "(".repeat(90), ")".repeat(90));
    let _ = analyze_source("ok_deep.rs", &within_limit);
    let nested_blocks = format!("fn f() {{ {}{} }}", "{".repeat(95), "}".repeat(95));
    let _ = analyze_source("blocks.rs", &nested_blocks);
}
