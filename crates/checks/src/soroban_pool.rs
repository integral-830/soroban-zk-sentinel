use std::cell::RefCell;

use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, Bytes, Env, IntoVal, Symbol, TryFromVal, Val};
use soroban_zk_sentinel_core::Result;

use crate::pool::{PoolTarget, Recipient, Withdrawal};
use crate::target::{Outcome, Resources, SorobanContractTarget};

#[derive(Debug, Clone)]
pub struct PoolAbi {
    pub deposit: String,
    pub withdraw: String,
    pub is_spent: String,
    pub balance: String,
}

impl Default for PoolAbi {
    fn default() -> Self {
        PoolAbi {
            deposit: "deposit".to_owned(),
            withdraw: "withdraw".to_owned(),
            is_spent: "is_spent".to_owned(),
            balance: "balance".to_owned(),
        }
    }
}

pub type ScalarFn = Box<dyn Fn(&Env, &Address) -> [u8; 32]>;

pub struct SorobanPoolTarget {
    env: Env,
    pool: Address,
    admin: Address,
    abi: PoolAbi,
    deposit: SorobanContractTarget,
    withdraw: SorobanContractTarget,
    recipients: RefCell<Vec<Address>>,
    scalar: ScalarFn,
}

impl SorobanPoolTarget {
    pub fn new(
        env: Env,
        pool: Address,
        admin: Address,
        abi: PoolAbi,
        scalar: ScalarFn,
    ) -> Result<Self> {
        env.mock_all_auths();
        let deposit = SorobanContractTarget::new(env.clone(), pool.clone(), &abi.deposit)?;
        let withdraw = SorobanContractTarget::new(env.clone(), pool.clone(), &abi.withdraw)?;
        SorobanContractTarget::new(env.clone(), pool.clone(), &abi.is_spent)?;
        SorobanContractTarget::new(env.clone(), pool.clone(), &abi.balance)?;
        Ok(SorobanPoolTarget {
            env,
            pool,
            admin,
            abi,
            deposit,
            withdraw,
            recipients: RefCell::new(Vec::new()),
            scalar,
        })
    }

    fn address(&self, index: u32) -> Address {
        let mut recipients = self.recipients.borrow_mut();
        while recipients.len() <= index as usize {
            recipients.push(Address::generate(&self.env));
        }
        recipients[index as usize].clone()
    }

    fn query<T: TryFromVal<Env, Val>>(
        &self,
        function: &str,
        args: soroban_sdk::Vec<Val>,
    ) -> Option<T> {
        let function = Symbol::new(&self.env, function);
        match self
            .env
            .try_invoke_contract::<T, soroban_sdk::Error>(&self.pool, &function, args)
        {
            Ok(Ok(value)) => Some(value),
            _ => None,
        }
    }
}

impl PoolTarget for SorobanPoolTarget {
    fn recipient(&self, index: u32) -> Recipient {
        let address = self.address(index);
        Recipient {
            id: index,
            scalar: (self.scalar)(&self.env, &address),
        }
    }

    fn deposit_root(&self, root: &[u8]) -> Outcome {
        let env = &self.env;
        let args = soroban_sdk::vec![
            env,
            self.admin.clone().into_val(env),
            Bytes::from_slice(env, root).into_val(env)
        ];
        self.deposit.invoke(args)
    }

    fn withdraw(&self, withdrawal: &Withdrawal) -> Outcome {
        self.withdraw_measured(withdrawal).0
    }

    fn withdraw_measured(&self, withdrawal: &Withdrawal) -> (Outcome, Option<Resources>) {
        let env = &self.env;
        let args = soroban_sdk::vec![
            env,
            Bytes::from_slice(env, &withdrawal.proof).into_val(env),
            Bytes::from_slice(env, &withdrawal.root).into_val(env),
            Bytes::from_slice(env, &withdrawal.nullifier).into_val(env),
            self.address(withdrawal.recipient).into_val(env),
            withdrawal.amount.into_val(env)
        ];
        self.withdraw.invoke_measured(args)
    }

    fn is_spent(&self, nullifier: &[u8]) -> Option<bool> {
        let env = &self.env;
        let args = soroban_sdk::vec![env, Bytes::from_slice(env, nullifier).into_val(env)];
        self.query::<bool>(&self.abi.is_spent, args)
    }

    fn balance(&self, recipient: u32) -> Option<i128> {
        let env = &self.env;
        let args = soroban_sdk::vec![env, self.address(recipient).into_val(env)];
        self.query::<i128>(&self.abi.balance, args)
    }
}
