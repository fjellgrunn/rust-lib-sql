# Relational storage in Rust · fjell-lib-sql 0.1.0-alpha.1

Relational uniqueness must match the Item's identity. Decide whether the adapter maps existing columns or owns a dedicated representation.

## Check the fit

A report over an existing view can use a query directly when it does not reconstruct or mutate Items.

SQLite and PostgreSQL use different locking and driver behavior. Name the engine actually tested. Never infer a production schema migration from a demonstration.

## Locate the implementation

Use Cargo.lock and cargo metadata to locate the selected crate source. Check the Git revision and active features, including transitive features. The expected entry in the distributed project is `AGENTS.md`. If an older artifact has no guide, compare the version and revision with the [reference checkout](https://github.com/fjellgrunn/rust-lib-sql/tree/730a0b8bef386e710f690081aa667719a875a0b2). Use the matching guide as an external reference.

This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

## Start with the public surface

`SqliteStore`, `PostgresStore`

Enable sqlite or postgres explicitly. A SQLite store borrows the connection. A PostgreSQL store accepts a mutable GenericClient, including a transaction. Keep the store within that lifetime and verify after commit or rollback.

Find the relevant definitions in [the source map](api.md). Inspect [the source example or test](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/tests/contract.rs) for concrete argument shapes. Confirm imports with the package's own exports. Avoid paths inside an implementation just because an example can reach them from its source checkout.

## Ask for a bounded change

Build an isolated SQL fixture containing entry 0 under A and B. Verify round trips. Change A inside a transaction and deliberately abort it.

Keep application policy separate from what a library demonstrates. A read after rollback returns the two original amounts. A separate committed update affects only A. Confirm the counterexample in [the verification guide](verify.md) before enabling the change.

## Give the agent a starting point

In a project-aware coding tool such as Claude Code, point to the exact installed directory. In ChatGPT, share the contract file, public declarations or cited test, and a small synthetic input. Omit customer data and credentials. Without a runner, ask for a test and label its result as predicted.

> Read the installed fjell-lib-sql manifest and FJELL_AGENT.json or the attached copies. State the revision and one reason to skip this dependency. Build an isolated SQL fixture containing entry 0 under A and B. Verify round trips. Change A inside a transaction and deliberately abort it. First propose a failing check. Insert the same complete identity twice. An explicit duplicate outcome must leave one row and preserve the original body. Use only synthetic data. Ask before any external write or new service. Separate predictions from tests you actually ran. Return the identity constraint, parameter bindings using synthetic inputs and a read from outside the transaction.

[Read the machine contract](../FJELL_AGENT.json) · [Open the workflow](SKILL.md)
