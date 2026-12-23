//! Guarded SQL persistence for Fjell Items in SQLite and PostgreSQL.
#![forbid(unsafe_code)]
#![cfg(any(feature = "postgres", feature = "sqlite"))]
use fjell_core::{Collection, Reader, Store};
use fjell_types::{Error, Item, Key, Result, check};
use fjell_validation::{same_identity as same, validate_page as page};

// Keep driver-specific conversions in the adapter so types and core stay portable.
trait IntoSqlResult<T> {
    fn sql(self) -> Result<T>;
}
impl<T, E: std::error::Error + Send + Sync + 'static> IntoSqlResult<T>
    for std::result::Result<T, E>
{
    fn sql(self) -> Result<T> {
        self.map_err(|e| Error::Backend("SQL", Box::new(e)))
    }
}
fn owner(key: Option<&Key>) -> String {
    key.map(Key::token).unwrap_or_default()
}

fn decode((token, kt, scope, body): (String, String, String, String)) -> Result<Item> {
    let item = Item::from_json(&body)?;
    let key = item.key();
    check(
        key.token() == token && key.kt() == kt && owner(key.parent().as_ref()) == scope,
        "inconsistent stored identity",
    )?;
    Ok(item)
}
// Compare logical JSON, then condition the mutation on the exact stored
// representation. Another language may serialize numbers or spacing differently.
fn original(raw: Option<String>, expected: &Item) -> Result<String> {
    let data = raw.ok_or(Error::Conflict)?;
    if &Item::from_json(&data)? != expected {
        return Err(Error::Conflict);
    }
    Ok(data)
}

fn matched(n: u64, failure: Error) -> Result<()> {
    if n == 1 { Ok(()) } else { Err(failure) }
}

#[cfg(feature = "sqlite")]
pub struct SqliteStore<'a>(pub &'a rusqlite::Connection);
#[cfg(feature = "sqlite")]
impl SqliteStore<'_> {
    fn body(&mut self, expected: &Item) -> Result<String> {
        let k = expected.key();
        use rusqlite::OptionalExtension;
        let body = original(
            self.0
                .query_row(
                    "SELECT body FROM fjell_items WHERE token=?",
                    [k.token()],
                    |r| r.get(0),
                )
                .optional()
                .sql()?,
            expected,
        )?;
        Ok(body)
    }

    pub fn initialize(&self) -> Result<()> {
        self.0
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS fjell_items(
            token TEXT COLLATE BINARY PRIMARY KEY NOT NULL, kt TEXT COLLATE BINARY NOT NULL,
            owner TEXT COLLATE BINARY NOT NULL, body TEXT COLLATE BINARY NOT NULL);
            CREATE INDEX IF NOT EXISTS fjell_parent ON fjell_items(kt,owner,token);",
            )
            .sql()?;
        Ok(())
    }
}
#[cfg(feature = "sqlite")]
impl Reader for SqliteStore<'_> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        use rusqlite::OptionalExtension;
        self.0
            .query_row(
                "SELECT token, kt, owner, body FROM fjell_items WHERE token=?",
                [key.token()],
                |r| r.try_into(),
            )
            .optional()
            .sql()?
            .map(decode)
            .transpose()
    }
}
#[cfg(feature = "sqlite")]
impl Collection for SqliteStore<'_> {
    fn children(
        &mut self,
        kt: &str,
        parent: Option<&Key>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Item>> {
        page(kt, limit, offset)?;
        let mut st = self
            .0
            .prepare(
                "SELECT token,kt,owner,body FROM fjell_items
                            WHERE kt=? AND owner=? ORDER BY token LIMIT ? OFFSET ?",
            )
            .sql()?;
        let rows = st
            .query_map((kt, owner(parent), limit as i64, offset as i64), |r| {
                r.try_into()
            })
            .sql()?;
        rows.map(|r| decode(r.sql()?)).collect()
    }
}
#[cfg(feature = "sqlite")]
impl Store for SqliteStore<'_> {
    fn create(&mut self, item: &Item) -> Result<()> {
        let k = item.key();
        let n = self
            .0
            .execute(
                "INSERT INTO fjell_items (token,kt,owner,body)
             VALUES (?,?,?,?) ON CONFLICT(token) DO NOTHING",
                (
                    k.token(),
                    k.kt(),
                    owner(k.parent().as_ref()),
                    item.to_json(),
                ),
            )
            .sql()?;
        matched(n as u64, Error::Duplicate)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        same(expected, replacement)?;
        let k = expected.key();
        let body = self.body(expected)?;
        let n = self
            .0
            .execute(
                "UPDATE fjell_items SET body=? WHERE token=? AND kt=? AND owner=? AND body=?",
                (
                    replacement.to_json(),
                    k.token(),
                    k.kt(),
                    owner(k.parent().as_ref()),
                    body,
                ),
            )
            .sql()?;
        matched(n as u64, Error::Conflict)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        let k = expected.key();
        let body = self.body(expected)?;
        let n = self
            .0
            .execute(
                "DELETE FROM fjell_items WHERE token=? AND kt=? AND owner=? AND body=?",
                (k.token(), k.kt(), owner(k.parent().as_ref()), body),
            )
            .sql()?;
        matched(n as u64, Error::Conflict)
    }
}

#[cfg(feature = "postgres")]
pub struct PostgresStore<'a, C: postgres::GenericClient>(pub &'a mut C);
#[cfg(feature = "postgres")]
impl<C: postgres::GenericClient> PostgresStore<'_, C> {
    fn body(&mut self, expected: &Item) -> Result<String> {
        let k = expected.key();
        let body = original(
            self.0
                .query_opt("SELECT body FROM fjell_items WHERE token=$1", &[&k.token()])
                .sql()?
                .map(|r| r.try_get(0))
                .transpose()
                .sql()?,
            expected,
        )?;
        Ok(body)
    }

    pub fn initialize(&mut self) -> Result<()> {
        self.0
            .batch_execute(
                r#"CREATE TABLE IF NOT EXISTS fjell_items(
            token TEXT COLLATE "C" PRIMARY KEY NOT NULL, kt TEXT COLLATE "C" NOT NULL,
            owner TEXT COLLATE "C" NOT NULL, body TEXT COLLATE "C" NOT NULL);
            CREATE INDEX IF NOT EXISTS fjell_parent ON fjell_items(kt,owner,token);"#,
            )
            .sql()?;
        Ok(())
    }
}
#[cfg(feature = "postgres")]
fn from_pg(row: postgres::Row) -> Result<Item> {
    decode((
        row.try_get(0).sql()?,
        row.try_get(1).sql()?,
        row.try_get(2).sql()?,
        row.try_get(3).sql()?,
    ))
}
#[cfg(feature = "postgres")]
impl<C: postgres::GenericClient> Reader for PostgresStore<'_, C> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        self.0
            .query_opt(
                "SELECT token,kt,owner,body FROM fjell_items WHERE token=$1",
                &[&key.token()],
            )
            .sql()?
            .map(from_pg)
            .transpose()
    }
}
#[cfg(feature = "postgres")]
impl<C: postgres::GenericClient> Collection for PostgresStore<'_, C> {
    fn children(
        &mut self,
        kt: &str,
        parent: Option<&Key>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Item>> {
        page(kt, limit, offset)?;
        let rows = self
            .0
            .query(
                "SELECT token,kt,owner,body FROM fjell_items
                         WHERE kt=$1 AND owner=$2 ORDER BY token LIMIT $3 OFFSET $4",
                &[&kt, &owner(parent), &(limit as i64), &(offset as i64)],
            )
            .sql()?;
        rows.into_iter().map(from_pg).collect()
    }
}
#[cfg(feature = "postgres")]
impl<C: postgres::GenericClient> Store for PostgresStore<'_, C> {
    fn create(&mut self, item: &Item) -> Result<()> {
        let k = item.key();
        let n = self
            .0
            .execute(
                "INSERT INTO fjell_items (token,kt,owner,body)
            VALUES ($1,$2,$3,$4) ON CONFLICT(token) DO NOTHING",
                &[
                    &k.token(),
                    &k.kt(),
                    &owner(k.parent().as_ref()),
                    &item.to_json(),
                ],
            )
            .sql()?;
        matched(n, Error::Duplicate)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        same(expected, replacement)?;
        let k = expected.key();
        let body = self.body(expected)?;
        let n = self
            .0
            .execute(
                "UPDATE fjell_items SET body=$1 WHERE token=$2 AND kt=$3 AND owner=$4 AND body=$5",
                &[
                    &replacement.to_json(),
                    &k.token(),
                    &k.kt(),
                    &owner(k.parent().as_ref()),
                    &body,
                ],
            )
            .sql()?;
        matched(n, Error::Conflict)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        let k = expected.key();
        let body = self.body(expected)?;
        let n = self
            .0
            .execute(
                "DELETE FROM fjell_items WHERE token=$1 AND kt=$2 AND owner=$3 AND body=$4",
                &[&k.token(), &k.kt(), &owner(k.parent().as_ref()), &body],
            )
            .sql()?;
        matched(n, Error::Conflict)
    }
}
