//! Propietario de ensayo. No implementa ni registra una aplicación de la suite.

use nb_capability::{Commit, OwnedResource, OwnerError, StateOwner, StoredSnapshot};
use nb_protocol::capability::{Identifier, ResourceKey, Sequence};
use rusqlite::{Connection, TransactionBehavior, params};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU8, Ordering},
    },
    time::Duration,
};
use tempfile::TempDir;

/// Base SQLite temporal del ensayo; nunca se registra como app real.
pub struct Fixture {
    _directory: TempDir,
    pub path: PathBuf,
    pub fault: Arc<AtomicU8>,
    pub race: Arc<AtomicBool>,
}

impl Fixture {
    /// Crea el fixture temporal aislado usado por los ensayos de transacción.
    ///
    /// # Panics
    ///
    /// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
    pub fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fixture.sqlite");
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE state (id INTEGER PRIMARY KEY CHECK(id=1), sequence INTEGER NOT NULL, value INTEGER NOT NULL); INSERT INTO state VALUES (1,0,0);").unwrap();
        Self {
            _directory: directory,
            path,
            fault: Arc::new(AtomicU8::new(0)),
            race: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Entrega el adaptador de ensayo que conserva la autoridad de la transacción.
    ///
    /// # Panics
    ///
    /// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
    pub fn owner(&self) -> SqliteOwner {
        let conn = Connection::open(&self.path).unwrap();
        conn.busy_timeout(Duration::from_secs(2)).unwrap();
        SqliteOwner {
            conn,
            path: self.path.clone(),
            fault: self.fault.clone(),
            race: self.race.clone(),
        }
    }

    /// Construye el recurso de ensayo sobre su propietario temporal.
    ///
    /// # Panics
    ///
    /// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
    pub fn resource(&self) -> OwnedResource<SqliteOwner> {
        OwnedResource::new(key(), self.owner()).unwrap()
    }

    /// Lee el dato persistido del fixture para contrastar la respuesta del recurso.
    ///
    /// # Panics
    ///
    /// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
    pub fn stored(&self) -> (u64, i64) {
        let (sequence, value): (i64, i64) = Connection::open(&self.path)
            .unwrap()
            .query_row("SELECT sequence,value FROM state WHERE id=1", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        (u64::try_from(sequence).unwrap(), value)
    }

    /// Simula una escritura externa dentro del fixture, no en una base de usuario.
    pub fn external_write(&self, sequence: u64, value: i64) {
        write_external(&self.path, sequence, value);
    }
}

fn write_external(path: &Path, sequence: u64, value: i64) {
    let mut conn = Connection::open(path).unwrap();
    conn.busy_timeout(Duration::from_secs(2)).unwrap();
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    tx.execute(
        "UPDATE state SET sequence=?1,value=?2 WHERE id=1",
        params![i64::try_from(sequence).unwrap(), value],
    )
    .unwrap();
    tx.commit().unwrap();
}

/// Clave declarativa y estable del recurso temporal del ensayo.
///
/// # Panics
///
/// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
pub fn key() -> ResourceKey {
    fn id(value: &str) -> Identifier {
        Identifier::try_from(value.to_owned()).unwrap()
    }
    ResourceKey {
        app_id: id("nb.test"),
        installation_id: id("fixture"),
        capability_id: id("counter"),
        major_version: 1.try_into().unwrap(),
        resource_id: id("primary"),
    }
}

/// Adaptador SQLite exclusivo de pruebas que compara y escribe en una transacción.
pub struct SqliteOwner {
    conn: Connection,
    path: PathBuf,
    pub fault: Arc<AtomicU8>,
    race: Arc<AtomicBool>,
}

fn read(conn: &Connection) -> Result<StoredSnapshot<i64>, OwnerError> {
    let (sequence, value): (i64, i64) = conn
        .query_row("SELECT sequence,value FROM state WHERE id=1", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .map_err(|_| OwnerError::Persistence)?;
    Ok(StoredSnapshot {
        sequence: Sequence::try_from(u64::try_from(sequence).map_err(|_| OwnerError::Persistence)?)
            .map_err(|_| OwnerError::Persistence)?,
        value,
    })
}

impl StateOwner for SqliteOwner {
    type Value = i64;
    type Command = i64;

    fn read(&mut self) -> Result<StoredSnapshot<i64>, OwnerError> {
        if self
            .fault
            .compare_exchange(3, 0, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            return Err(OwnerError::Unavailable);
        }
        read(&self.conn)
    }

    fn compare_and_set(
        &mut self,
        expected: Sequence,
        command: i64,
    ) -> Result<Commit<i64>, OwnerError> {
        // Intercalado controlado: otro escritor confirma tras la lectura previa del coordinador.
        if self.race.swap(false, Ordering::SeqCst) {
            write_external(&self.path, expected.checked_next().unwrap().get(), 77);
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| OwnerError::Persistence)?;
        let current = read(&tx)?;
        if current.sequence != expected {
            return Ok(Commit::Conflict(current));
        }
        if command < 0 {
            return Err(OwnerError::InvalidInput);
        }
        if command == current.value {
            return Ok(Commit::Unchanged(current));
        }
        let fault = self.fault.swap(0, Ordering::SeqCst);
        let sequence = if fault == 4 {
            expected
        } else {
            expected
                .checked_next()
                .ok_or(OwnerError::RevisionExhausted)?
        };
        tx.execute(
            "UPDATE state SET sequence=?1,value=?2 WHERE id=1",
            params![
                i64::try_from(sequence.get()).map_err(|_| OwnerError::Persistence)?,
                command
            ],
        )
        .map_err(|_| OwnerError::Persistence)?;
        if fault == 1 {
            return Err(OwnerError::Persistence);
        }
        tx.commit().map_err(|_| OwnerError::ResultUnknown)?;
        if fault == 2 {
            return Err(OwnerError::ResultUnknown);
        }
        Ok(Commit::Applied(StoredSnapshot {
            sequence,
            value: command,
        }))
    }
}
