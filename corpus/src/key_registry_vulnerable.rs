use soroban_sdk::{Address, Bytes, Env, contract, contractimpl, contracttype};

#[contracttype]
enum DataKey {
    Admin,
    Vk,
}

#[contract]
pub struct KeyRegistryVulnerable;

#[contractimpl]
impl KeyRegistryVulnerable {
    pub fn __constructor(env: Env, admin: Address, vk: Bytes) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Vk, &vk);
    }

    pub fn set_vk(env: Env, vk: Bytes) {
        env.storage().instance().set(&DataKey::Vk, &vk);
    }

    pub fn vk(env: Env) -> Bytes {
        env.storage().instance().get(&DataKey::Vk).unwrap()
    }
}
