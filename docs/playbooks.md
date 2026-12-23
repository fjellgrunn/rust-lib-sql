# Fjell lib-sql for Rust playbooks

## Change the component

1. Create the table in a disposable schema, insert entry zero and verify the full key on read.
2. Vary whitespace and numeric notation in the stored body without changing its content.
   Confirm conditional replace and remove work. Change the amount and check both operations fail.
3. In two sessions, compete for the same key. Require one winner and no lost update.
4. Verify child lists under multiple parents and corrupt the owner index in an isolated test.
5. Set FJELL_TEST_DSN only for a disposable PostgreSQL database. Exercise the temporary-table
   integration test and verify rollback. Never connect these tests to a production schema.

## Verify in isolation

Use a clean checkout with Rust 1.89+ and Git. The following commands exercise this package.

```sh
cargo test --locked --all-features
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```

## Check downstream compatibility

Pin the new commit in a disposable checkout of the [Rust integration repository](https://github.com/fjellgrunn/rust).
Update each intervening dependent in order so all callers use one copy of each typed contract.
Re-run the account and storage exercises and compare the output with the
[shared fixture](https://github.com/fjellgrunn/graph-api/blob/main/fixtures/items.json).
Read the [cross-language playbook](https://getfjell.com/agents.html#exchange) before
changing identity, wire data or ordering. Preserve the last known working references
until downstream verification finishes. Restore those references if it fails.
