# Source map · fjell-lib-sql 0.1.0-alpha.1

Check `fjell-lib-sql` in Cargo.lock. The default crate name in source is `fjell_lib_sql`. Check for a local dependency rename in Cargo.toml.

## Start here

- [`SqliteStore`](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/src/lib.rs#L47) · declaration
- [`PostgresStore`](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/src/lib.rs#L173) · declaration

Enable sqlite or postgres explicitly. A SQLite store borrows the connection. A PostgreSQL store accepts a mutable GenericClient, including a transaction. Keep the store within that lifetime and verify after commit or rollback.

Use these anchors to inspect the declarations and the relevant examples in a single revision. A file path is a reference for reading source. It does not grant a supported deep import. Confirm argument and return types before editing the caller.

## Read a check before implementing

- [`sqlite`](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/tests/contract.rs#L59)
- [`postgres_temp`](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/tests/contract.rs#L73)
- [`preserve_noncanonical_json_on_conditional_write`](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/tests/contract.rs#L90)
- [`sql_numeric_reencoding_preserves_guards`](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/tests/contract.rs#L109)
- [`independent_connections_and_conflicting_revisions`](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/tests/contract.rs#L144)

The [reference file](https://github.com/fjellgrunn/rust-lib-sql/blob/730a0b8bef386e710f690081aa667719a875a0b2/tests/contract.rs) comes from `730a0b8bef386e710f690081aa667719a875a0b2`. Its SHA-256 is `035adacb6c31bdbd6b8ff1e0b92ba559d3bf012b37e8578aa63956628e002e1c`. Compare the complete file at that commit with the recorded bytes if there is a version discrepancy.

## Catch the wrong result

Insert the same complete identity twice. An explicit duplicate outcome must leave one row and preserve the original body.

[Run the source checks](verify.md) · [Plan an integration](use.md)
