use soroban_sdk::{Address, Env, contract, contracterror, contractimpl, contracttype};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum PayoutError {
    Failed = 1,
}

#[contracttype]
enum DataKey {
    Fail,
}

#[contract]
pub struct Payout;

#[contractimpl]
impl Payout {
    pub fn set_fail(env: Env, fail: bool) {
        env.storage().instance().set(&DataKey::Fail, &fail);
    }

    pub fn pay(env: Env, _to: Address, _amount: i128) -> Result<(), PayoutError> {
        let fail: bool = env
            .storage()
            .instance()
            .get(&DataKey::Fail)
            .unwrap_or(false);
        if fail {
            return Err(PayoutError::Failed);
        }
        Ok(())
    }
}
