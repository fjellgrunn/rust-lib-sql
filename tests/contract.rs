#![cfg(any(feature = "postgres", feature = "sqlite"))]
use fjell_core::{Collection, Reader, Store, copy_verified};
use fjell_lib::MemoryStore;
use fjell_lib_sql::*;
use fjell_types::{Error, Key, Result};
use serde_json::json;
fn rows() -> Vec<fjell_types::Item> {
    fjell_types::loads(include_str!("../fixtures/items.json")).unwrap()
}
fn crud(store: &mut dyn Store) -> Result<()> {
    let items = rows();
    let mut from = MemoryStore::from_items(&items)?;
    for item in &items {
        let key = item.key();
        assert_eq!(store.get(key)?, None);
        assert!(copy_verified(&mut from, store, key)?);
        assert!(!copy_verified(&mut from, store, key)?);
        let changed = item.with_field("revision", json!(2))?;
        assert!(matches!(store.create(&changed), Err(Error::Duplicate)));
        assert_eq!(store.get(key)?.as_ref(), Some(item));
        store.replace(item, &changed)?;
        assert!(matches!(store.replace(item, item), Err(Error::Conflict)));
        assert!(matches!(store.remove(item), Err(Error::Conflict)));
        assert!(matches!(
            copy_verified(&mut from, store, key),
            Err(Error::Conflict)
        ));
        assert_eq!(store.get(key)?.as_ref(), Some(&changed));
        store.remove(&changed)?;
        assert_eq!(store.get(key)?, None);
        assert_eq!(from.get(key)?.as_ref(), Some(item));
    }
    assert!(matches!(
        store.replace(&items[2], &items[3]),
        Err(Error::Invalid(_))
    ));
    Ok(())
}

fn lists(store: &mut dyn Collection) -> Result<()> {
    let items = rows();
    for item in &items {
        store.create(item)?;
    }
    assert_eq!(store.children("account", None, 1, 0)?, items[..1]);
    assert_eq!(
        store.children("entry", Some(items[1].key()), 1, 1)?,
        items[3..4]
    );
    assert!(store.children("entry", None, 10, 0)?.is_empty());
    assert!(store.children("entry", None, 0, 0).is_err());
    let foreign = Key::new("account", "acct-8")?.child("statement", "2026-11")?;
    assert!(store.children("entry", Some(&foreign), 10, 0)?.is_empty());
    Ok(())
}

#[cfg(feature = "sqlite")]
#[test]
fn sqlite() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let conn = rusqlite::Connection::open_in_memory()?;
    let mut store = SqliteStore(&conn);
    store.initialize()?;
    crud(&mut store)?;
    lists(&mut store)?;
    conn.execute("UPDATE fjell_items SET owner='' WHERE kt='entry'", [])?;
    assert!(store.get(rows()[2].key()).is_err());
    Ok(())
}

#[cfg(feature = "postgres")]
#[test]
#[ignore = "requires an isolated, local PostgreSQL FJELL_TEST_DSN"]
fn postgres_temp() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let dsn = std::env::var("FJELL_TEST_DSN").expect("set FJELL_TEST_DSN");
    let mut client = postgres::Client::connect(&dsn, postgres::NoTls)?;
    let mut tx = client.transaction()?;
    tx.batch_execute(
        "CREATE TEMP TABLE fjell_session_marker (id int); SET LOCAL search_path = pg_temp;",
    )?;
    let mut store = PostgresStore(&mut tx);
    store.initialize()?;
    crud(&mut store)?;
    lists(&mut store)?;
    tx.rollback()?;
    Ok(())
}

#[cfg(feature = "sqlite")]
#[test]
fn preserve_noncanonical_json_on_conditional_write()
-> std::result::Result<(), Box<dyn std::error::Error>> {
    let conn = rusqlite::Connection::open_in_memory()?;
    let mut store = SqliteStore(&conn);
    let row = &rows()[2];
    store.initialize()?;
    store.create(row)?;
    conn.execute(
        "UPDATE fjell_items SET body=?",
        [serde_json::to_string_pretty(row.data()).unwrap()],
    )?;
    let edit = row.with_field("amountMinor", json!(107))?;
    store.replace(row, &edit)?;
    assert_eq!(store.get(row.key())?, Some(edit));
    Ok(())
}

#[cfg(feature = "sqlite")]
#[test]
fn sql_numeric_reencoding_preserves_guards() -> std::result::Result<(), Box<dyn std::error::Error>>
{
    let entry = &rows()[2];
    let mut source = MemoryStore::from_items(std::slice::from_ref(entry))?;
    for spelling in ["-1250.0", "-1.25e3", "-125000e-2"] {
        let db = rusqlite::Connection::open_in_memory()?;
        let mut store = SqliteStore(&db);
        store.initialize()?;
        store.create(entry)?;
        let body = entry.to_json().replace("-1250", spelling);
        db.execute("UPDATE fjell_items SET body=?", [&body])?;
        assert_eq!(store.get(entry.key())?.as_ref(), Some(entry));
        assert!(!copy_verified(&mut source, &mut store, entry.key())?);
        for value in [json!(-1250.5), json!(-1249), json!("-1250"), json!(true)] {
            let different = entry.with_field("amountMinor", value)?;
            assert!(matches!(
                store.replace(&different, entry),
                Err(Error::Conflict)
            ));
            assert!(matches!(store.remove(&different), Err(Error::Conflict)));
        }
        let actual: String = db.query_row("SELECT body FROM fjell_items", [], |row| row.get(0))?;
        assert_eq!(actual, body);
        let edited = entry.with_field("category", json!("stationery"))?;
        store.replace(entry, &edited)?;
        assert_eq!(store.get(entry.key())?.as_ref(), Some(&edited));
        db.execute("UPDATE fjell_items SET body=?", [&body])?;
        store.remove(entry)?;
        assert_eq!(store.get(entry.key())?, None);
    }
    Ok(())
}

#[cfg(feature = "sqlite")]
#[test]
fn independent_connections_and_conflicting_revisions()
-> std::result::Result<(), Box<dyn std::error::Error>> {
    let folder = tempfile::tempdir()?;
    let path = folder.path().join("race.db");
    let conn = rusqlite::Connection::open(&path)?;
    let mut db = SqliteStore(&conn);
    db.initialize()?;
    let row = rows()[2].clone();
    let key = row.key();
    let mut before = None;
    for round in 0..2 {
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let mut workers = Vec::new();
        for n in 0..2 {
            let barrier = barrier.clone();
            let path = path.clone();
            let expected = before.clone();
            let candidate = row.with_field("revision", json!(1 + round * 2 + n))?;
            workers.push(std::thread::spawn(move || {
                let conn = rusqlite::Connection::open(&path).unwrap();
                conn.busy_timeout(std::time::Duration::from_secs(10))
                    .unwrap();
                let mut store = SqliteStore(&conn);
                barrier.wait();
                let result = match expected {
                    None => store.create(&candidate),
                    Some(existing) => store.replace(&existing, &candidate),
                };
                match result {
                    Ok(()) => Some(candidate),
                    Err(Error::Duplicate) if round == 0 => None,
                    Err(Error::Conflict) if round == 1 => None,
                    other => panic!("unexpected result {other:?}"),
                }
            }));
        }
        let winners: Vec<_> = workers
            .into_iter()
            .filter_map(|t| t.join().unwrap())
            .collect();
        assert_eq!(winners.len(), 1);
        before = db.get(key)?;
        assert_eq!(winners.first(), before.as_ref());
    }
    Ok(())
}
