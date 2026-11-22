use soroban_zk_sentinel_core::config::{DEFAULT_MAX_MUTATIONS, MAX_CONFIG_BYTES};
use soroban_zk_sentinel_core::{Backend, Binding, Config};

const FULL: &str = r#"[target]
crate_path = "contracts/pool"

[verifier]
backend = "groth16-bn254"
verifying_key = "keys/vk.json"
fixtures = "fixtures/valid.json"

[[public_inputs]]
name = "root"
binding = "root"

[[public_inputs]]
name = "nullifier"
binding = "nullifier"

[[public_inputs]]
name = "recipient"
binding = "recipient"

[run]
seed = 99
max_mutations = 500

[budget]
max_cpu_instructions = 400000000
max_memory_bytes = 41943040
max_read_entries = 40
max_write_entries = 25
"#;

const MINIMAL: &str = "[verifier]\nbackend = \"ultrahonk\"\n";

#[test]
fn full_configuration_parses() {
    let c = Config::parse("zk.toml", FULL).unwrap();
    assert_eq!(c.backend, Backend::Groth16Bn254);
    assert_eq!(c.public_inputs.len(), 3);
    assert_eq!(c.public_inputs[2].binding, Binding::Recipient);
    assert_eq!(c.seed, 99);
    assert_eq!(c.max_mutations, 500);
    assert_eq!(c.budget.max_cpu_instructions, Some(400_000_000));
    assert_eq!(c.crate_path.unwrap().to_str(), Some("contracts/pool"));
}

#[test]
fn defaults_apply_to_a_minimal_configuration() {
    let c = Config::parse("zk.toml", MINIMAL).unwrap();
    assert_eq!(c.backend, Backend::UltraHonk);
    assert_eq!(c.seed, 0);
    assert_eq!(c.max_mutations, DEFAULT_MAX_MUTATIONS);
    assert!(c.public_inputs.is_empty());
}

#[test]
fn unknown_backend_error_points_at_the_value() {
    let err = Config::parse("zk.toml", "[verifier]\nbackend = \"plonk\"\n").unwrap_err();
    assert_eq!((err.line, err.column), (Some(2), Some(11)));
    assert!(
        err.to_string()
            .starts_with("zk.toml:2:11: unknown backend \"plonk\"")
    );
}

#[test]
fn unknown_key_error_is_location_aware() {
    let err = Config::parse(
        "zk.toml",
        "[verifier]\nbackend = \"ultrahonk\"\nbogus = 1\n",
    )
    .unwrap_err();
    assert_eq!(err.line, Some(3));
    assert!(err.message.contains("unknown field"));
}

#[test]
fn missing_required_section_is_reported() {
    let err = Config::parse("zk.toml", "[run]\nseed = 1\n").unwrap_err();
    assert!(err.message.contains("verifier"), "{}", err.message);
}

#[test]
fn type_errors_are_located() {
    let err = Config::parse("zk.toml", "[verifier]\nbackend = 5\n").unwrap_err();
    assert_eq!(err.line, Some(2));
}

#[test]
fn duplicate_and_invalid_public_input_names_are_located() {
    let text = "[verifier]\nbackend = \"ultrahonk\"\n\n[[public_inputs]]\nname = \"a\"\nbinding = \"root\"\n\n[[public_inputs]]\nname = \"a\"\nbinding = \"nullifier\"\n";
    let err = Config::parse("zk.toml", text).unwrap_err();
    assert_eq!(err.line, Some(9));
    assert!(err.message.contains("duplicate"));
    let text = "[verifier]\nbackend = \"ultrahonk\"\n\n[[public_inputs]]\nname = \"1bad\"\nbinding = \"root\"\n";
    assert_eq!(Config::parse("zk.toml", text).unwrap_err().line, Some(5));
}

#[test]
fn unknown_binding_is_located() {
    let text = "[verifier]\nbackend = \"ultrahonk\"\n\n[[public_inputs]]\nname = \"a\"\nbinding = \"sideways\"\n";
    let err = Config::parse("zk.toml", text).unwrap_err();
    assert_eq!((err.line, err.column), (Some(6), Some(11)));
}

#[test]
fn bounds_are_enforced() {
    let err = Config::parse(
        "zk.toml",
        "[verifier]\nbackend = \"ultrahonk\"\n[run]\nmax_mutations = 0\n",
    )
    .unwrap_err();
    assert_eq!(err.line, Some(4));
    let err = Config::parse(
        "zk.toml",
        "[verifier]\nbackend = \"ultrahonk\"\n[run]\nmax_mutations = 100001\n",
    )
    .unwrap_err();
    assert!(err.message.contains("between 1 and"));
    let mut many = String::from("[verifier]\nbackend = \"ultrahonk\"\n");
    for i in 0..65 {
        many.push_str(&format!(
            "[[public_inputs]]\nname = \"n{i}\"\nbinding = \"unbound\"\n"
        ));
    }
    assert!(
        Config::parse("zk.toml", &many)
            .unwrap_err()
            .message
            .contains("at most 64")
    );
}

#[test]
fn hostile_input_returns_errors_without_panicking() {
    let oversized = " ".repeat(MAX_CONFIG_BYTES + 1);
    let err = Config::parse("zk.toml", &oversized).unwrap_err();
    assert_eq!(err.line, None);
    let deep = format!("a = {}{}", "[".repeat(100_000), "]".repeat(100_000));
    assert!(Config::parse("zk.toml", &deep).is_err());
    for hostile in [
        "",
        "\u{0}",
        "[[[[",
        "= = =",
        "[verifier]\nbackend = \"\u{0}\"\n",
        "\u{feff}[verifier]",
    ] {
        let _ = Config::parse("zk.toml", hostile);
    }
}

#[test]
fn parsing_is_deterministic() {
    assert_eq!(
        Config::parse("a", FULL).unwrap(),
        Config::parse("a", FULL).unwrap()
    );
}
