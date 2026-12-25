# Using fjell-lib-sql 0.1.0-alpha.1 with an agent

Relational uniqueness must match the Item's identity. Decide whether the adapter maps existing columns or owns a dedicated representation.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `SqliteStore`, `PostgresStore`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Enable sqlite or postgres explicitly. A SQLite store borrows the connection. A PostgreSQL store accepts a mutable GenericClient, including a transaction. Keep the store within that lifetime and verify after commit or rollback.

**Skip it when appropriate.** A report over an existing view can use a query directly when it does not reconstruct or mutate Items.

**First test.** Insert the same complete identity twice. An explicit duplicate outcome must leave one row and preserve the original body.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Fjell lib-sql for Rust

Work in `src/lib.rs` and its tests. Keep changes within this component. Compare parsed snapshots and keep the original-body predicate. Keep initialization opt-in.

Read [the playbooks](docs/playbooks.md) and the public API in [README.md](README.md).
Use Rust 1.89+. Keep direct Fjell dependencies pinned to reviewed commits. Do not
introduce a dependency on the integration package or reach into a sibling working tree.
Exercise failure paths with synthetic data in a disposable environment. Keep credentials
and real customer data out of code, fixtures, logs and test output.

Add a failing regression for the smallest relevant input, implement the fix and run
the commands below. Report revisions, enabled features, backend versions, skipped
checks and residual risks. Publishing and deployments are separate tasks.

```sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```
