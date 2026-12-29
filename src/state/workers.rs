//! Asynchronous lookup. One outstanding index request and one clipboard reader.
//! New searches invalidate all older requests, including any in-flight query.
use super::{Event, Mail};
use kite::{catalog::Apartment, clipboard, exclusions::Exclusions, files::Index};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Sender},
    },
    thread,
    time::Duration,
};

struct Request {
    id: u64,
    query: String,
    filters: Exclusions,
    wait: Duration,
}

#[derive(Default)]
pub(crate) struct Lookup {
    generation: Arc<AtomicU64>,
    tx: Option<Sender<Request>>,
    pub pending: bool,
}
impl Lookup {
    pub fn cancel(&mut self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
        self.pending = false;
    }
    pub fn current(&self, id: u64) -> bool {
        self.generation.load(Ordering::Relaxed) == id
    }
    pub(super) fn start(
        &mut self,
        mail: &Mail,
        query: &str,
        filters: &Exclusions,
        files_only: bool,
    ) {
        self.cancel();
        let id = self.generation.load(Ordering::Relaxed);
        let tx = self.tx.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<Request>();
            let generation = self.generation.clone();
            let mail = mail.clone();
            thread::spawn(move || {
                let mut apt = None;
                let mut conn = None;
                loop {
                    // Release the provider after a quiet period, then sleep on the
                    // channel with no polling. File search stays lazy at startup.
                    let mut job = match if apt.is_some() {
                        rx.recv_timeout(Duration::from_secs(15))
                    } else {
                        rx.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected)
                    } {
                        Ok(job) => job,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            conn = None;
                            apt = None;
                            continue;
                        }
                    };
                    loop {
                        match rx.recv_timeout(job.wait) {
                            Ok(newest) => job = newest,
                            Err(mpsc::RecvTimeoutError::Disconnected) => return,
                            Err(mpsc::RecvTimeoutError::Timeout) => break,
                        }
                    }
                    let stale = || generation.load(Ordering::Relaxed) != job.id;
                    if stale() {
                        continue;
                    }
                    if apt.is_none() {
                        apt = Apartment::init();
                    }
                    if conn.is_none() && apt.is_some() {
                        conn = Index::open().ok();
                    }
                    let result = conn
                        .as_ref()
                        .and_then(|index| index.query(&job.query, &job.filters, stale).ok());
                    if result.is_none() {
                        conn = None;
                    }
                    if !stale() {
                        mail.post(Event::Indexed(job.id, result));
                    }
                }
                drop(conn);
                drop(apt);
            });
            tx
        });
        self.pending = tx
            .send(Request {
                id,
                query: query.into(),
                filters: filters.clone(),
                wait: Duration::from_millis(if files_only { 40 } else { 90 }),
            })
            .is_ok();
    }
}

pub(super) struct Reader(Sender<(u64, u32, Exclusions)>);
impl Reader {
    pub fn start(mail: Mail) -> Self {
        let (tx, rx) = mpsc::channel::<(u64, u32, Exclusions)>();
        thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                let (id, seq, filters) = rx.try_iter().last().unwrap_or(job);
                if let Some(text) = clipboard::capture(seq, &filters) {
                    mail.post(Event::Copied(id, text));
                }
            }
        });
        Self(tx)
    }
    pub fn update(&self, id: u64, filters: &Exclusions) {
        let _ = self.0.send((id, clipboard::sequence(), filters.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_generations_are_rejected() {
        let mut worker = Lookup::default();
        for n in 0..1000 {
            assert!(worker.current(n));
            worker.cancel();
            assert!(!worker.current(n));
        }
    }
}
