# Verify fjell-lib-sql 0.1.0-alpha.1

## Reproduce from source

[Baseline 0.1.0-alpha.1 at 730a0b8bef38](https://github.com/fjellgrunn/rust-lib-sql/tree/730a0b8bef386e710f690081aa667719a875a0b2) · [Evidence file](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/tests/contract.rs)

Run source checks only from a clean, trusted checkout. An installed package may omit the test suite. Read the test file, fixtures, hooks and service requirements before running any commands. Installation may download dependencies and execute project build steps.

Use Rust 1.89+ and the checked lockfile. Inspect feature flags and ignored cases. Test optional drivers independently. The first check is local. A PostgreSQL claim requires a PostgreSQL run with the actual driver.

```sh
cargo test --locked --features sqlite --test contract
```

## Test the consumer separately

The following is a proposed application exercise. The linked source check covers one part of the problem. It cannot certify the consuming application.

1. Build an isolated SQL fixture containing entry 0 under A and B. Verify round trips. Change A inside a transaction and deliberately abort it.
2. **Observe success.** A read after rollback returns the two original amounts. A separate committed update affects only A.
3. **Break one assumption.** Insert the same complete identity twice. An explicit duplicate outcome must leave one row and preserve the original body.
4. **Check the boundary.** SQLite and PostgreSQL use different locking and driver behavior. Name the engine actually tested. Never infer a production schema migration from a demonstration.

Start with an assertion that fails for the intended reason. A missing tool, permission failure or skipped case cannot serve as that failure. Restore the correct implementation, repeat both checks and keep the failing fixture in the suite.

## Handoff

Return the identity constraint, parameter bindings using synthetic inputs and a read from outside the transaction.

Record the revision, runtime, command, exit status and skipped services. Separate the observed baseline, the observed application result and what remains unverified. Stop when the version or surface differs from the one reviewed. Request an updated source reference before proceeding.

[Integration](use.md) · [Machine contract](../FJELL_AGENT.json)
