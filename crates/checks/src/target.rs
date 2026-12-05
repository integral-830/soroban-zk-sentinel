use soroban_sdk::xdr::{ScErrorCode, ScErrorType};
use soroban_sdk::{Address, Bytes, Env, IntoVal, Symbol, TryFromVal, Val};
use soroban_zk_sentinel_core::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Accepted,
    RejectedFalse,
    ContractError(u32),
    HostError(String),
    Panicked(String),
}

impl Outcome {
    pub fn is_accepted(&self) -> bool {
        matches!(self, Outcome::Accepted)
    }

    pub fn describe(&self) -> String {
        match self {
            Outcome::Accepted => "accepted".to_owned(),
            Outcome::RejectedFalse => "rejected (returned false)".to_owned(),
            Outcome::ContractError(code) => format!("rejected (contract error {code})"),
            Outcome::HostError(detail) => format!("rejected (host error {detail})"),
            Outcome::Panicked(detail) => format!("aborted (untyped panic: {detail})"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resources {
    pub cpu_instructions: u64,
    pub memory_bytes: u64,
    pub read_entries: u32,
    pub write_entries: u32,
    pub read_bytes: u32,
    pub write_bytes: u32,
}

pub trait VerifierTarget {
    fn verify(&self, proof: &[u8], public_inputs: &[Vec<u8>]) -> Outcome;

    fn verify_measured(
        &self,
        proof: &[u8],
        public_inputs: &[Vec<u8>],
    ) -> (Outcome, Option<Resources>) {
        (self.verify(proof, public_inputs), None)
    }
}

pub fn classify_error(error: &soroban_sdk::Error) -> Outcome {
    if error.is_type(ScErrorType::Contract) {
        return Outcome::ContractError(error.get_code());
    }
    let untyped_abort = (error.is_type(ScErrorType::WasmVm) || error.is_type(ScErrorType::Context))
        && error.is_code(ScErrorCode::InvalidAction);
    if untyped_abort {
        return Outcome::Panicked(format!("{error:?}"));
    }
    Outcome::HostError(format!("{error:?}"))
}

pub fn is_valid_function_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub struct SorobanContractTarget {
    env: Env,
    contract: Address,
    function: String,
}

impl SorobanContractTarget {
    pub fn new(env: Env, contract: Address, function: &str) -> Result<Self> {
        if !is_valid_function_name(function) {
            return Err(Error::InvalidTarget(format!(
                "\"{function}\" is not a valid Soroban function name"
            )));
        }
        Ok(SorobanContractTarget {
            env,
            contract,
            function: function.to_owned(),
        })
    }

    pub fn env(&self) -> &Env {
        &self.env
    }

    pub fn invoke_measured(&self, args: soroban_sdk::Vec<Val>) -> (Outcome, Option<Resources>) {
        let outcome = self.invoke(args);
        let resources = last_resources(&self.env);
        (outcome, resources)
    }

    pub fn invoke(&self, args: soroban_sdk::Vec<Val>) -> Outcome {
        let env = &self.env;
        env.cost_estimate().budget().reset_unlimited();
        let function = Symbol::new(env, &self.function);
        match env.try_invoke_contract::<Val, soroban_sdk::Error>(&self.contract, &function, args) {
            Ok(Ok(value)) => match bool::try_from_val(env, &value) {
                Ok(true) | Err(_) => Outcome::Accepted,
                Ok(false) => Outcome::RejectedFalse,
            },
            Ok(Err(_)) => Outcome::HostError("return value conversion".to_owned()),
            Err(Ok(error)) => refine_abort(env, classify_error(&error)),
            Err(Err(_)) => Outcome::Panicked("invocation aborted".to_owned()),
        }
    }
}

fn last_resources(env: &Env) -> Option<Resources> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        env.cost_estimate().resources()
    }))
    .ok()?;
    Some(Resources {
        cpu_instructions: u64::try_from(result.instructions).ok()?,
        memory_bytes: u64::try_from(result.mem_bytes).ok()?,
        read_entries: result
            .disk_read_entries
            .saturating_add(result.memory_read_entries),
        write_entries: result.write_entries,
        read_bytes: result.disk_read_bytes,
        write_bytes: result.write_bytes,
    })
}

fn panic_message(event: &str) -> Option<String> {
    let start = event.find("caught panic '")? + "caught panic '".len();
    let rest = &event[start..];
    let end = rest.find("' from contract function")?;
    Some(rest[..end].to_owned())
}

fn is_host_crypto_message(message: &str) -> bool {
    let lower = message.to_lowercase();
    lower.starts_with("bn254") || lower.starts_with("bls12") || lower.starts_with("bls ")
}

fn first_error_topic(text: &str) -> Option<String> {
    let start = text.find("Error(")?;
    let rest = &text[start..];
    let end = rest.find("))")? + 2;
    Some(rest[..end].to_owned())
}

fn refine_abort(env: &Env, outcome: Outcome) -> Outcome {
    if !matches!(outcome, Outcome::Panicked(_)) {
        return outcome;
    }
    let Ok(events) = env.host().get_diagnostic_events() else {
        return outcome;
    };
    let new_events: Vec<String> = events
        .0
        .iter()
        .map(|event| format!("{:?}", event.event))
        .collect();
    if let Some(text) = new_events.iter().find(|text| text.contains("caught panic")) {
        if let Some(message) = panic_message(text)
            && is_host_crypto_message(&message)
        {
            return Outcome::HostError(format!("host crypto error: {message}"));
        }
        return outcome;
    }
    match new_events.iter().find_map(|text| first_error_topic(text)) {
        Some(detail) => Outcome::HostError(detail),
        None => outcome,
    }
}

impl SorobanContractTarget {
    fn verify_args(&self, proof: &[u8], public_inputs: &[Vec<u8>]) -> soroban_sdk::Vec<Val> {
        let env = &self.env;
        let mut inputs = soroban_sdk::Vec::<Bytes>::new(env);
        for input in public_inputs {
            inputs.push_back(Bytes::from_slice(env, input));
        }
        soroban_sdk::vec![
            env,
            Bytes::from_slice(env, proof).into_val(env),
            inputs.into_val(env)
        ]
    }
}

impl VerifierTarget for SorobanContractTarget {
    fn verify(&self, proof: &[u8], public_inputs: &[Vec<u8>]) -> Outcome {
        self.invoke(self.verify_args(proof, public_inputs))
    }

    fn verify_measured(
        &self,
        proof: &[u8],
        public_inputs: &[Vec<u8>],
    ) -> (Outcome, Option<Resources>) {
        self.invoke_measured(self.verify_args(proof, public_inputs))
    }
}
