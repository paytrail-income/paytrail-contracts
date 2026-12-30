# Paytrail contracts

Payment receipts on Stellar: send a payment with its reason attached.

A block explorer shows that money moved, not what it was for. When a payer uses this
contract, the reason is signed by the same account that sent the money, and Paytrail
shows it on the statement as **confirmed by the payer**.

The other parts: the [web app](https://github.com/paytrail-income/paytrail-app) and the
[backend](https://github.com/paytrail-income/paytrail-backend).

> **Unaudited. Use testnet only.** Do not send real money through it until it has
> been reviewed.

## The contract

One function:

```
pay(from, to, token, amount, reason)
```

It moves `amount` of `token` from `from` to `to` and publishes a `receipt` event.
`from` must sign. It holds no funds, keeps no storage and has no administrator.

It refuses an amount of zero or less, an empty reason, a reason over 140 bytes, and
paying yourself.

The reason is public and permanent. Never put anything private in it.

A receipt proves which address signed the payment, not who that person is. Someone
with two addresses can send themselves a receipt.

## Build and test

You need Rust (the version in `rust-toolchain.toml` installs itself).

```sh
cargo test
```

To build the file that gets deployed, use the
[Stellar CLI](https://developers.stellar.org/docs/tools/cli):

```sh
stellar contract build --locked
```

It writes `target/wasm32v1-none/release/paytrail_receipts.wasm` and prints its hash.
Plain `cargo build` also works, but gives a larger file with a different hash.

## Testnet deployment

| | |
|---|---|
| Contract | [`CCIIFC3EKYIBYA77XNPYP7JYRV23GQ5BLE2JXUBVM66RTX7W234L3N27`](https://lab.stellar.org/r/testnet/contract/CCIIFC3EKYIBYA77XNPYP7JYRV23GQ5BLE2JXUBVM66RTX7W234L3N27) |
| Wasm hash | `a21a879b5796da6e2f87392d0e895e16e993170332fcc284b60c462ce61d1383` |
| Deployed | 30 December 2026 |
| Example payment | [`43508df9…`](https://stellar.expert/explorer/testnet/tx/43508df97c832d8558e8f76f13c45f0aca463fbaef2741b4a347f24e04327844), which the backend reads back as a receipt |

Testnet is reset from time to time. If the contract is gone, deploy your own as below.

## Try it on testnet

With the [Stellar CLI](https://developers.stellar.org/docs/tools/cli) and a funded
testnet identity:

```sh
stellar contract deploy --wasm target/wasm32v1-none/release/paytrail_receipts.wasm --source-account <identity> --network testnet
```

```sh
stellar contract invoke --id <contract> --source-account <identity> --network testnet -- pay --from <identity> --to <address> --token <token-contract> --amount 10000000 --reason "Logo design"
```

Then start the [backend](https://github.com/paytrail-income/paytrail-backend) with
`HORIZON_URL=https://horizon-testnet.stellar.org` and
`RECEIPTS_CONTRACT_ID=<contract>`.

## Not done yet

- Not deployed on mainnet.
- No audit.
- No screen in the app for sending a payment; use the CLI or your own wallet code.

## License

[MIT](LICENSE)
