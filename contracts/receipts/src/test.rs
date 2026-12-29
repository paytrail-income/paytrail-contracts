use soroban_sdk::{
    testutils::{Address as _, Events as _},
    token::{StellarAssetClient, TokenClient},
    Address, Env, Event, String,
};

use crate::{Error, Receipt, Receipts, ReceiptsClient, MAX_REASON_BYTES};

struct Setup {
    env: Env,
    contract: Address,
    token: Address,
    payer: Address,
    payee: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    let contract = env.register(Receipts, ());
    let issuer = Address::generate(&env);
    let token = env.register_stellar_asset_contract_v2(issuer).address();
    let payer = Address::generate(&env);
    let payee = Address::generate(&env);
    StellarAssetClient::new(&env, &token).mint(&payer, &1_000);
    Setup {
        env,
        contract,
        token,
        payer,
        payee,
    }
}

impl Setup {
    fn client(&self) -> ReceiptsClient<'_> {
        ReceiptsClient::new(&self.env, &self.contract)
    }

    fn reason(&self, text: &str) -> String {
        String::from_str(&self.env, text)
    }

    fn try_pay(&self, amount: i128, reason: &str) -> Option<soroban_sdk::Error> {
        let result = self.client().try_pay(
            &self.payer,
            &self.payee,
            &self.token,
            &amount,
            &self.reason(reason),
        );
        match result {
            Ok(_) => None,
            Err(error) => Some(error.expect("a contract error")),
        }
    }
}

#[test]
fn moves_the_money_and_publishes_a_receipt() {
    let s = setup();
    let reason = s.reason("Logo design");
    s.client().pay(&s.payer, &s.payee, &s.token, &400, &reason);

    // Read the events before any other call replaces them.
    let expected = Receipt {
        from: s.payer.clone(),
        to: s.payee.clone(),
        token: s.token.clone(),
        amount: 400,
        reason,
    };
    assert_eq!(
        s.env.events().all().filter_by_contract(&s.contract),
        [expected.to_xdr(&s.env, &s.contract)]
    );

    let token = TokenClient::new(&s.env, &s.token);
    assert_eq!(token.balance(&s.payer), 600);
    assert_eq!(token.balance(&s.payee), 400);
    assert_eq!(token.balance(&s.contract), 0);
}

#[test]
fn needs_the_payer_to_sign() {
    let s = setup();
    s.env.set_auths(&[]);
    let result = s
        .client()
        .try_pay(&s.payer, &s.payee, &s.token, &400, &s.reason("Logo design"));
    assert!(result.is_err());
    assert_eq!(TokenClient::new(&s.env, &s.token).balance(&s.payer), 1_000);
}

#[test]
fn rejects_bad_input() {
    let s = setup();
    assert_eq!(s.try_pay(0, "x"), Some(Error::AmountNotPositive.into()));
    assert_eq!(s.try_pay(-5, "x"), Some(Error::AmountNotPositive.into()));
    assert_eq!(s.try_pay(1, ""), Some(Error::ReasonEmpty.into()));
}

#[test]
fn limits_the_reason_length() {
    let s = setup();
    let longest = [b'a'; MAX_REASON_BYTES as usize];
    let too_long = [b'a'; MAX_REASON_BYTES as usize + 1];
    assert_eq!(s.try_pay(1, core::str::from_utf8(&longest).unwrap()), None);
    assert_eq!(
        s.try_pay(1, core::str::from_utf8(&too_long).unwrap()),
        Some(Error::ReasonTooLong.into())
    );
}

#[test]
fn refuses_a_receipt_for_paying_yourself() {
    let s = setup();
    let result = s
        .client()
        .try_pay(&s.payer, &s.payer, &s.token, &1, &s.reason("Salary"));
    assert_eq!(result, Err(Ok(Error::PayingYourself.into())));
}
