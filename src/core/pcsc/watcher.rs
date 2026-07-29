use std::ffi::CString;
use std::thread::JoinHandle;
use std::time::Duration;

use async_channel::{Receiver, Sender, TryRecvError};

use crate::core::state::reader::ReaderStatus;

use super::context::PcscContext;
use super::{PcscError, PcscEvent, PcscResult};

const WATCH_TIMEOUT: Duration = Duration::from_millis(200);

#[derive(Debug)]
pub enum WatcherCommand {
    Watch(String),
    Shutdown,
}

enum PendingCommand {
    Command(WatcherCommand),
    ChannelClosed,
}

pub struct ReaderWatcher {
    sender: Sender<WatcherCommand>,
    handle: Option<JoinHandle<()>>,
}

impl Drop for ReaderWatcher {
    fn drop(&mut self) {
        self.shutdown();
    }
}

impl ReaderWatcher {
    pub fn new(sender: Sender<PcscEvent>) -> Self {
        println!("[PCSC][watcher][lifecycle] creating reader watcher");

        let (s, r) = async_channel::unbounded::<WatcherCommand>();
        let handle = std::thread::spawn(move || run(r, sender));

        Self {
            sender: s,
            handle: Some(handle),
        }
    }

    pub fn watch(
        &self,
        reader_name: String,
    ) -> Result<(), async_channel::SendError<WatcherCommand>> {
        let command = WatcherCommand::Watch(reader_name);
        self.sender.send_blocking(command)
    }

    pub fn shutdown(&mut self) {
        let Some(handle) = self.handle.take() else {
            return;
        };

        let command = WatcherCommand::Shutdown;

        println!(
            "[PCSC][watcher][send][worker->watcher] command: {:?}",
            command
        );

        let _ = self.sender.send_blocking(command);
        let _ = handle.join();
    }
}

fn reader_name_to_cstring(reader_name: &str) -> PcscResult<CString> {
    let native_name = CString::new(reader_name)?;
    Ok(native_name)
}

fn create_reader_state(reader_name: CString) -> pcsc::ReaderState {
    pcsc::ReaderState::new(reader_name, pcsc::State::UNAWARE)
}

fn reader_status_from_state(reader_state: &pcsc::ReaderState) -> ReaderStatus {
    let state = reader_state.event_state();

    if state.contains(pcsc::State::PRESENT) {
        ReaderStatus::CardPresent
    } else if state.contains(pcsc::State::EMPTY) {
        ReaderStatus::Empty
    } else {
        ReaderStatus::Unknown
    }
}

fn prepare_reader_watch(reader_name: String) -> PcscResult<(String, pcsc::ReaderState)> {
    let native_name = reader_name_to_cstring(&reader_name)?;
    let reader_state = create_reader_state(native_name);

    Ok((reader_name, reader_state))
}

fn establish_watcher_context() -> PcscResult<PcscContext> {
    PcscContext::establish_context()
}

fn wait_for_reader_change(
    context: &PcscContext,
    reader_state: &mut pcsc::ReaderState,
) -> PcscResult<()> {
    context.get_status_change(WATCH_TIMEOUT, std::slice::from_mut(reader_state))
}

fn send_reader_status(
    event_sender: &Sender<PcscEvent>,
    reader_name: &str,
    reader_state: &pcsc::ReaderState,
) -> bool {
    let status = reader_status_from_state(reader_state);
    let event = PcscEvent::StatusChanged {
        reader_name: reader_name.to_owned(),
        status,
    };

    println!("[PCSC][watcher][send][watcher->app] event: {:?}", event);
    event_sender.send_blocking(event).is_ok()
}

fn send_watcher_error(event_sender: &Sender<PcscEvent>, error: PcscError) -> bool {
    let event = PcscEvent::Error(error);
    println!("[PCSC][watcher][send][watcher->app] event: {:?}", event);
    event_sender.send_blocking(event).is_ok()
}

fn is_timeout(error: &PcscError) -> bool {
    matches!(error, PcscError::Native(pcsc::Error::Timeout))
}

fn watch_once(
    context: &PcscContext,
    reader_name: &str,
    reader_state: &mut pcsc::ReaderState,
    sender: &Sender<PcscEvent>,
) -> bool {
    match wait_for_reader_change(context, reader_state) {
        Ok(()) => {
            let event_sent = send_reader_status(sender, reader_name, reader_state);
            if !event_sent {
                return false;
            }

            reader_state.sync_current_state();
            true
        }
        Err(error) if is_timeout(&error) => true,
        Err(error) => {
            send_watcher_error(sender, error);
            false
        }
    }
}

fn receive_pending_command(command_receiver: &Receiver<WatcherCommand>) -> Option<PendingCommand> {
    match command_receiver.try_recv() {
        Ok(command) => {
            println!(
                "[PCSC][watcher][recv][worker->watcher] command: {:?}",
                command
            );
            Some(PendingCommand::Command(command))
        }
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Closed) => {
            println!("[PCSC][watcher][recv][worker->watcher] channel closed");
            Some(PendingCommand::ChannelClosed)
        }
    }
}

fn run(receiver: Receiver<WatcherCommand>, sender: Sender<PcscEvent>) {
    let mut context: Option<PcscContext> = None;
    let mut reader_name: Option<String> = None;
    let mut reader_state: Option<pcsc::ReaderState> = None;

    loop {
        // No reader watched, we can block because there is no remaining PC/SC operation
        if reader_state.is_none() {
            let Ok(command) = receiver.recv_blocking() else {
                println!("[PCSC][watcher][recv][worker->watcher] channel closed");
                break;
            };

            println!(
                "[PCSC][watcher][recv][worker->watcher] command: {:?}",
                command
            );

            match command {
                WatcherCommand::Watch(name) => match prepare_reader_watch(name) {
                    Ok((name, state)) => {
                        reader_name = Some(name);
                        reader_state = Some(state);
                    }
                    Err(error) => {
                        if !send_watcher_error(&sender, error) {
                            break;
                        }
                    }
                },

                WatcherCommand::Shutdown => {
                    break;
                }
            }

            continue;
        }

        if let Some(pending_command) = receive_pending_command(&receiver) {
            let PendingCommand::Command(command) = pending_command else {
                break;
            };

            match command {
                WatcherCommand::Watch(name) => match prepare_reader_watch(name) {
                    Ok((name, state)) => {
                        reader_name = Some(name);
                        reader_state = Some(state);
                    }
                    Err(error) => {
                        if !send_watcher_error(&sender, error) {
                            break;
                        }
                    }
                },
                WatcherCommand::Shutdown => break,
            }

            continue;
        }

        if context.is_none() {
            println!(
                "[PCSC][watcher][state] no active PC/SC context; establishing watcher context"
            );

            match establish_watcher_context() {
                Ok(new_context) => {
                    context = Some(new_context);
                    println!("[PCSC][watcher][state] watcher context established");
                }
                Err(error) => {
                    send_watcher_error(&sender, error);
                    reader_name = None;
                    reader_state = None;
                    continue;
                }
            }
        }

        let Some(watcher_context) = context.as_ref() else {
            continue;
        };

        let Some(watched_reader_name) = reader_name.as_deref() else {
            continue;
        };

        let Some(watched_reader_state) = reader_state.as_mut() else {
            continue;
        };

        let should_continue = watch_once(
            watcher_context,
            watched_reader_name,
            watched_reader_state,
            &sender,
        );

        if !should_continue {
            context = None;
            reader_name = None;
            reader_state = None;
        }
    }
}
