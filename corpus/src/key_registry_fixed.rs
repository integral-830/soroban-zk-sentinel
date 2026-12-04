use soroban_sdk::{Address, Bytes, Env, contract, contractimpl, contracttype};

#[contracttype]
enum DataKey {
    Admin,
    Vk,
}

#[contract]
pub struct KeyRegistryFixed;

#[contractimpl]
impl KeyRegistryFixed {
    pub fn __constructor(env: Env, admin: Address, vk: Bytes) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Vk, &vk);
    }

    pub fn set_vk(env: Env, vk: Bytes) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        env.storage().instance().set(&DataKey::Vk, &vk);
    }

    pub fn vk(env: Env) -> Bytes {
        env.storage().instance().get(&DataKey::Vk).unwrap()
    }
}
