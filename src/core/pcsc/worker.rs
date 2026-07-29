use async_channel::{Receiver, Sender};
use std::thread::JoinHandle;

use crate::core::card::session::{Session, SessionError, card_session};
use crate::core::pcsc::error::PcscError::OperationError;
use crate::core::pcsc::watcher::{ReaderWatcher, WatcherCommand};
use crate::core::pcsc::{PcscResult, context::PcscContext};
use crate::core::state::reader::ReaderStatus;

use super::PcscError;

#[derive(Debug)]
pub enum PcscCommand {
    ListReaders,
    Watch(String),
    GetSession(String),
    Shutdown,
}

#[derive(Debug)]
pub enum PcscEvent {
    Readers(Vec<String>),
    StatusChanged {
        reader_name: String,
        status: ReaderStatus,
    },
    Session {
        reader_name: String,
        session: Session,
    },
    SessionError {
        reader_name: String,
        error: PcscError,
    },
    Error(PcscError),
}

pub struct PcscWorker {
    sender: Sender<PcscCommand>,
    handle: Option<JoinHandle<()>>,
}

pub type SendCommandError = async_channel::SendError<PcscCommand>;

impl PcscWorker {
    pub fn new(sender: Sender<PcscEvent>) -> Self {
        println!("[PCSC][worker][lifecycle] creating PC/SC worker");

        let (s, r) = async_channel::unbounded::<PcscCommand>();
        let handle = std::thread::spawn(move || run(sender, r));

        Self {
            sender: s,
            handle: Some(handle),
        }
    }

    pub fn send_command(&self, cmd: PcscCommand) -> Result<(), SendCommandError> {
        println!("[PCSC][worker][send][app->worker] command: {:?}", cmd);
        self.sender.send_blocking(cmd)
    }

    pub fn shutdown(&mut self) {
        let Some(handle) = self.handle.take() else {
            return;
        };

        let command = PcscCommand::Shutdown;
        println!("[PCSC][worker][send][app->worker] command: {:?}", command);

        let _ = self.sender.send_blocking(command);
        let _ = handle.join();
    }
}

impl Drop for PcscWorker {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn run(sender: Sender<PcscEvent>, receiver: Receiver<PcscCommand>) {
    let mut context: Option<PcscContext> = None;
    let watcher = ReaderWatcher::new(sender.clone());

    while let Ok(command) = receiver.recv_blocking() {
        println!("[PCSC][worker][recv][app->worker] command: {:?}", command);

        match command {
            PcscCommand::ListReaders => handle_readers(&mut context, &sender),
            PcscCommand::Watch(reader) => {
                let watcher_command = WatcherCommand::Watch(reader.clone());
                println!(
                    "[PCSC][worker][send][worker->watcher] command: {:?}",
                    watcher_command
                );
                if let Err(e) = watcher.watch(reader) {
                    eprintln!("[PCSC][worker][error] could not send command to watcher: {e}");
                }
            }
            PcscCommand::GetSession(reader) => handle_session(&mut context, reader, &sender),
            PcscCommand::Shutdown => break,
        }
    }
}

// Worker functions
fn ensure_context(context: &mut Option<PcscContext>) -> PcscResult<&PcscContext> {
    if context.is_none() {
        let new = PcscContext::establish_context()?;
        *context = Some(new);
    }

    Ok(context
        .as_ref()
        .expect("PC/SC context must exist after initialization"))
}

fn handle_readers(context: &mut Option<PcscContext>, sender: &Sender<PcscEvent>) {
    let result = ensure_context(context).and_then(PcscContext::list_readers);
    let event = match result {
        Ok(readers) => PcscEvent::Readers(readers),
        Err(error) => {
            *context = None;
            PcscEvent::Error(error)
        }
    };

    println!("[PCSC][worker][send][worker->app] event: {:?}", event);
    if let Err(e) = sender.send_blocking(event) {
        eprintln!("[PCSC][worker][error] could not send event to app: {e}");
    }
}

fn handle_session(
    context: &mut Option<PcscContext>,
    reader_name: String,
    sender: &Sender<PcscEvent>,
) {
    let result = match ensure_context(context) {
        Ok(ctx) => card_session(ctx, &reader_name),
        Err(err) => Err(SessionError::from(err)),
    };

    let event = match result {
        Ok(session) => PcscEvent::Session {
            reader_name,
            session,
        },
        Err(e) => PcscEvent::SessionError {
            reader_name,
            error: OperationError(e.to_string()),
        },
    };

    println!("[PCSC][worker][send][worker->app] event: {:?}", event);
    if let Err(e) = sender.send_blocking(event) {
        eprintln!("[PCSC][worker][error] could not send event to app: {e}");
    }
}
