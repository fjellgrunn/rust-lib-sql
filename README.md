# Fjell lib-sql for Rust

**Source preview · Rust 1.89+ · Apache-2.0**

Guarded SQL persistence for Fjell Items in SQLite and PostgreSQL.

This adapter keeps one JSON Item per row, a binary-collated primary token and an index
on kind, parent token and identity. Primary records use an empty parent token. SQL can
therefore fetch a page of direct children without scanning each JSON body. Replacement
compares logical JSON first, then checks the exact stored representation in the write.
The connection owner controls commit and rollback. Call initialize only on an empty
dedicated schema. Existing normalized tables need a domain mapping and their own migrations.

## Try this checkout

```sh
cargo test --locked --all-features
```

Enable `sqlite` for the bundled SQLite driver or `postgres` for PostgreSQL.
The default build selects no driver. Use `SqliteStore(&connection)` or
`PostgresStore(&mut transaction)` and import the Reader, Store and Collection traits.
Run the PostgreSQL test against a disposable database with `FJELL_TEST_DSN` set
and `cargo test --locked --all-features -- --include-ignored`.

## Component boundary

- Cargo crate `fjell-lib-sql` exposes `fjell_lib_sql`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core) · [validation](https://github.com/fjellgrunn/rust-validation)
- The [component guide](https://getfjell.com/lib-sequelize.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-lib-sequelize)
