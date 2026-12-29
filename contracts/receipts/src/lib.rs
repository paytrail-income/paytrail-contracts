//! Payment receipts: send a payment with its reason attached.
//!
//! The payer signs one call that moves the money and records why. The contract
//! holds no funds, keeps no storage and has no administrator.
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, panic_with_error, token, Address, Env,
    String,
};

/// Longest reason accepted, in bytes.
pub const MAX_REASON_BYTES: u32 = 140;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AmountNotPositive = 1,
    ReasonEmpty = 2,
    ReasonTooLong = 3,
    PayingYourself = 4,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    #[topic]
    pub from: Address,
    #[topic]
    pub to: Address,
    pub token: Address,
    pub amount: i128,
    pub reason: String,
}

#[contract]
pub struct Receipts;

#[contractimpl]
impl Receipts {
    /// Transfers `amount` of `token` from `from` to `to` and publishes a receipt.
    ///
    /// Paytrail reads these arguments back from Horizon, so changing their order
    /// means changing the backend too.
    pub fn pay(env: Env, from: Address, to: Address, token: Address, amount: i128, reason: String) {
        from.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, Error::AmountNotPositive);
        }
        if reason.is_empty() {
            panic_with_error!(&env, Error::ReasonEmpty);
        }
        if reason.len() > MAX_REASON_BYTES {
            panic_with_error!(&env, Error::ReasonTooLong);
        }
        if from == to {
            panic_with_error!(&env, Error::PayingYourself);
        }
        token::Client::new(&env, &token).transfer(&from, &to, &amount);
        Receipt {
            from,
            to,
            token,
            amount,
            reason,
        }
        .publish(&env);
    }
}

#[cfg(test)]
mod test;
