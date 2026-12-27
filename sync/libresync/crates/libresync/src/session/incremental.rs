//! Optional, new-store-only mode. The encrypted head and changed records share
//! one FULL synchronous SQLite commit. No plaintext record keys reach SQLite.
//! An incompatible marker prevents an old binary from starting an empty session.
use super::*;
use crate::{decrypt_blob, encrypt_blob};
use rusqlite::{params, Connection};
use std::{fs, io::Write, mem};

const MARKER: &[u8] = b"LibreSync incremental v1\n";
const HEAD: &[u8] = b"libresync-session-head-v1";

#[derive(Default, Clone, PartialEq, Eq)]
pub(super) struct Edits {
    before: BTreeMap<String, Option<(ManagedRecord, u64, Option<String>)>>,
    pub by_revision: BTreeMap<u64, String>,
}
impl Edits {
    pub fn capture(
        &mut self,
        id: &str,
        records: &BTreeMap<String, ManagedRecord>,
        seq: &BTreeMap<String, u64>,
        origins: &BTreeMap<String, String>,
    ) {
        self.before.entry(id.into()).or_insert_with(|| {
            records
                .get(id)
                .map(|r| (r.clone(), seq[id], origins.get(id).cloned()))
        });
    }
}

// Move large maps, rather than copying the entire data set on every metadata change.
struct Rows {
    records: BTreeMap<String, ManagedRecord>,
    sequences: BTreeMap<String, u64>,
    origins: BTreeMap<String, String>,
    edits: Edits,
}
impl Rows {
    fn take(e: &mut Envelope) -> Self {
        Self {
            records: mem::take(&mut e.records),
            sequences: mem::take(&mut e.sequences),
            origins: mem::take(&mut e.origins),
            edits: mem::take(&mut e.edits),
        }
    }
    fn restore(self, e: &mut Envelope) {
        e.records = self.records;
        e.sequences = self.sequences;
        e.origins = self.origins;
        e.edits = self.edits;
    }
    fn rollback(&mut self) {
        for (k, old) in mem::take(&mut self.edits.before) {
            self.origins.remove(&k);
            if let Some((r, rev, origin)) = old {
                if let Some(o) = origin {
                    self.origins.insert(k.clone(), o);
                }
                self.sequences.insert(k.clone(), rev);
                self.records.insert(k, r);
            } else {
                self.records.remove(&k);
                self.sequences.remove(&k);
            }
        }
    }
}
pub(super) struct Database {
    conn: Connection,
    bytes: usize,
    fresh: bool,
    backup_ids: Vec<String>,
}

fn sql(e: rusqlite::Error) -> Error {
    Error::Io(std::io::Error::other(e))
}
fn aad(epoch: &str, seq: u64) -> Vec<u8> {
    format!("libresync-row-v1:{epoch}:{seq}").into_bytes()
}

impl Database {
    pub fn open(cfg: &SessionConfig, key: &AppKey) -> Result<(Self, Option<Envelope>)> {
        let path = cfg.state_dir.join("session.db");
        let marker = cfg.state_dir.join("session.enc");
        let fresh = !path.try_exists()?;
        if marker.try_exists()? {
            if fs::read(&marker)? != MARKER || fresh {
                return fail("existing journal or missing incremental database");
            }
        } else if !fresh {
            return fail("incremental store marker missing");
        }
        let conn = Connection::open(&path).map_err(sql)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA fullfsync=ON; PRAGMA trusted_schema=OFF;").map_err(sql)?;
        let mut db = Self {
            conn,
            bytes: 0,
            fresh,
            backup_ids: Vec::new(),
        };
        if fresh {
            return Ok((db, None));
        }
        let sealed: Vec<u8> = db
            .conn
            .query_row("SELECT body FROM state WHERE seq=0", [], |r| r.get(0))
            .map_err(sql)?;
        let (mut e, seqs, backups): (Envelope, Vec<u64>, Vec<String>) =
            serde_json::from_slice(&decrypt_blob(key, &sealed, HEAD)?)?;
        if e.version != 1
            || e.prepared.is_some()
            || !e.records.is_empty()
            || !e.sequences.is_empty()
            || !e.origins.is_empty()
            || !e.recovery.is_empty()
            || backups.len() > 100
            || seqs.len() > 100_000
        {
            return fail("invalid incremental metadata");
        }
        {
            let mut stmt = db
                .conn
                .prepare("SELECT seq,body FROM state WHERE seq<>0 ORDER BY seq")
                .map_err(sql)?;
            let mut rows = stmt.query([]).map_err(sql)?;
            for expected in seqs {
                let Some(row) = rows.next().map_err(sql)? else {
                    return fail("missing encrypted record");
                };
                let seq: u64 = row.get(0).map_err(sql)?;
                if seq != expected || seq > e.revision {
                    return fail("invalid incremental sequence");
                }
                let body: Vec<u8> = row.get(1).map_err(sql)?;
                let (record, origin): (ManagedRecord, Option<String>) =
                    serde_json::from_slice(&decrypt_blob(key, &body, &aad(&e.epoch, seq))?)?;
                let id = record_key(&record.adapter, &record.id)?;
                db.bytes += record_bytes(&record)?;
                if let Some(origin) = origin {
                    e.origins.insert(id.clone(), origin);
                }
                e.sequences.insert(id.clone(), seq);
                e.edits.by_revision.insert(seq, id.clone());
                if e.records.insert(id, record).is_some() {
                    return fail("duplicate encrypted record");
                }
            }
            if rows.next().map_err(sql)?.is_some() {
                return fail("unexpected encrypted record");
            }
        }
        for id in &backups {
            let blob: Vec<u8> = db
                .conn
                .query_row("SELECT body FROM backups WHERE id=?", [id], |r| r.get(0))
                .map_err(sql)?;
            let backup: RecoverySnapshot = serde_json::from_slice(&decrypt_blob(
                key,
                &blob,
                format!("libresync-recovery-v1:{id}").as_bytes(),
            )?)?;
            if backup.id != *id {
                return fail("invalid recovery identity");
            }
            e.recovery.push(Arc::new(backup));
        }
        db.backup_ids = backups;
        Ok((db, Some(e)))
    }
    pub fn initialize(
        &mut self,
        cfg: &SessionConfig,
        key: &AppKey,
        e: &mut Envelope,
    ) -> Result<()> {
        if self.fresh {
            let mut marker = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(cfg.state_dir.join("session.enc"))?;
            marker.write_all(MARKER)?;
            marker.sync_all()?;
            #[cfg(unix)]
            fs::File::open(&cfg.state_dir)?.sync_all()?;
        }
        let rows = Rows::take(e);
        let result = self.persist(key, e, &rows);
        rows.restore(e);
        result
    }
    fn persist(&mut self, key: &AppKey, e: &mut Envelope, rows: &Rows) -> Result<()> {
        let tx = self.conn.transaction().map_err(sql)?;
        if self.fresh {
            tx.execute_batch("CREATE TABLE state(seq INTEGER PRIMARY KEY,body BLOB NOT NULL); CREATE TABLE backups(id TEXT PRIMARY KEY,body BLOB NOT NULL);")
                .map_err(sql)?;
        }
        let mut active = rows.sequences.values().copied().collect::<Vec<_>>();
        {
            let mut put = tx
                .prepare_cached("INSERT INTO state(seq,body) VALUES(?,?)")
                .map_err(sql)?;
            for (k, prior) in &rows.edits.before {
                if let Some((_, seq, _)) = prior {
                    if tx
                        .execute("DELETE FROM state WHERE seq=?", [seq])
                        .map_err(sql)?
                        != 1
                    {
                        return fail("previous encrypted record missing");
                    }
                }
                let seq = rows.sequences[k];
                let plain = serde_json::to_vec(&(&rows.records[k], rows.origins.get(k)))?;
                let body = encrypt_blob(key, &plain, &aad(&e.epoch, seq))?;
                put.execute(params![seq, body]).map_err(sql)?;
            }
        }
        active.sort_unstable();
        // Recovery images are immutable. Retaining one must not double the hot
        // write path or evict any records required to replay a long-offline peer.
        let ids: Vec<_> = e.recovery.iter().map(|r| r.id.clone()).collect();
        for id in &self.backup_ids {
            if !ids.contains(id) {
                tx.execute("DELETE FROM backups WHERE id=?", [id])
                    .map_err(sql)?;
            }
        }
        for snapshot in &e.recovery {
            if !self.backup_ids.contains(&snapshot.id) {
                let blob = encrypt_blob(
                    key,
                    &serde_json::to_vec(snapshot)?,
                    format!("libresync-recovery-v1:{}", snapshot.id).as_bytes(),
                )?;
                tx.execute(
                    "INSERT INTO backups(id,body) VALUES(?,?)",
                    params![snapshot.id, blob],
                )
                .map_err(sql)?;
            }
        }
        let images = mem::take(&mut e.recovery);
        let encoded = serde_json::to_vec(&(&*e, active, &ids));
        e.recovery = images;
        let head = encrypt_blob(key, &encoded?, HEAD)?;
        tx.execute(
            "INSERT OR REPLACE INTO state(seq,body) VALUES (0,?)",
            [head],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)?;
        self.backup_ids = ids;
        self.fresh = false;
        Ok(())
    }
    pub fn mutate<R>(
        &mut self,
        inner: &Inner,
        current: &mut Envelope,
        operation: impl FnOnce(&mut Envelope) -> Result<R>,
    ) -> Result<R> {
        let rows = Rows::take(current);
        let mut next = current.clone();
        rows.restore(&mut next);
        let result = operation(&mut next);
        let mut rows = Rows::take(&mut next);
        let changed = !rows.edits.before.is_empty();
        if result.is_err() || (!changed && *current == next) {
            rows.rollback();
            rows.restore(current);
            return result;
        }
        let save = (|| {
            let mut bytes = self.bytes;
            if changed {
                for (id, prev) in &rows.edits.before {
                    if let Some((old, _, _)) = prev {
                        bytes -= record_bytes(old)?;
                    }
                    bytes += record_bytes(&rows.records[id])?;
                }
                if rows.records.len() > 100_000 || bytes > compact::MAX_BATCH_BYTES - 1024 {
                    return fail_code(
                        SessionErrorCode::InvalidRecord,
                        "incremental export exceeds capacity",
                    );
                }
                // Preserve the complete pre-merge model exactly once at bootstrap.
                if self.bytes != 0
                    && current.peers.iter().any(|(id, p)| {
                        !p.bootstrapped && next.peers.get(id).is_some_and(|n| n.bootstrapped)
                    })
                {
                    let mut prior = rows.records.clone();
                    for (k, before) in &rows.edits.before {
                        if let Some((r, _, _)) = before {
                            prior.insert(k.clone(), r.clone());
                        } else {
                            prior.remove(k);
                        }
                    }
                    next.recovery.push(Arc::new(RecoverySnapshot {
                        id: random_id(),
                        revision: current.revision,
                        records: prior.into_values().collect(),
                    }));
                    next.recovery.drain(
                        ..next
                            .recovery
                            .len()
                            .saturating_sub(inner.config.recovery_retention),
                    );
                }
            }
            inner.check_commit(self.persist(&inner.storage_key, &mut next, &rows))?;
            self.bytes = bytes;
            Ok(())
        })();
        if let Err(error) = save {
            rows.rollback();
            rows.restore(current);
            return Err(error);
        }
        for (k, old) in mem::take(&mut rows.edits.before) {
            if let Some((_, seq, _)) = old {
                rows.edits.by_revision.remove(&seq);
            }
            rows.edits.by_revision.insert(rows.sequences[&k], k);
        }
        rows.restore(&mut next);
        *current = next;
        if changed && current.peers.len() > 1 {
            inner.wake();
        }
        inner.emit(SessionEvent::Changed);
        result
    }
}
// Include a separating comma for each JSON record. Reserve 1 KiB above for
// the worst-case escaped epoch, checkpoint proof and envelope syntax.
fn record_bytes(r: &ManagedRecord) -> Result<usize> {
    if r.clock.device_id.len() > 128 {
        return fail_code(SessionErrorCode::InvalidRecord, "invalid logical clock");
    }
    Ok(serde_json::to_vec(r)?.len() + 1)
}
