use std::{
    fmt,
    io::{self, Write},
};

use portable_pty::{ChildKiller, ExitStatus, MasterPty};
use thiserror::Error;
use uuid::Uuid;

use crate::{config::model::Profile, terminal::Viewport};

pub type SessionId = Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectMode {
    Interactive,
    ForwardOnly,
}

#[derive(Debug, Clone)]
pub struct ConnectRequest {
    pub session_id: SessionId,
    pub profile: Profile,
    pub terminal_size: Viewport,
    pub mode: ConnectMode,
}

impl ConnectRequest {
    pub fn new(profile: Profile, terminal_size: Viewport) -> Self {
        Self::with_session_id_and_mode(
            Uuid::new_v4(),
            profile,
            terminal_size,
            ConnectMode::Interactive,
        )
    }

    pub fn forwarding(profile: Profile, terminal_size: Viewport) -> Self {
        Self::with_session_id_and_mode(
            Uuid::new_v4(),
            profile,
            terminal_size,
            ConnectMode::ForwardOnly,
        )
    }

    pub fn with_session_id_and_mode(
        session_id: SessionId,
        profile: Profile,
        terminal_size: Viewport,
        mode: ConnectMode,
    ) -> Self {
        Self {
            session_id,
            profile,
            terminal_size,
            mode,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionEvent {
    Output {
        session_id: SessionId,
        bytes: Vec<u8>,
    },
    Exited {
        session_id: SessionId,
        status: ExitReport,
    },
    Error {
        session_id: SessionId,
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitReport {
    pub code: u32,
    pub signal: Option<String>,
    pub success: bool,
}

impl ExitReport {
    pub fn from_status(status: ExitStatus) -> Self {
        Self {
            code: status.exit_code(),
            signal: status.signal().map(ToString::to_string),
            success: status.success(),
        }
    }

    pub fn label(&self) -> String {
        if self.success {
            "exited successfully".to_string()
        } else if let Some(signal) = &self.signal {
            format!("terminated by {signal}")
        } else {
            format!("exited with code {}", self.code)
        }
    }
}

pub trait SshBackend {
    fn connect(&self, request: ConnectRequest) -> Result<SessionHandle, SshError>;
}

#[derive(Debug, Error)]
pub enum SshError {
    #[error("could not open PTY: {0}")]
    OpenPty(String),
    #[error("could not spawn ssh process: {0}")]
    Spawn(String),
    #[error("could not clone PTY reader: {0}")]
    CloneReader(String),
    #[error("could not take PTY writer: {0}")]
    TakeWriter(String),
    #[error("could not write to session: {0}")]
    Write(io::Error),
    #[error("could not resize session: {0}")]
    Resize(String),
    #[error("could not close session: {0}")]
    Close(io::Error),
}

pub struct SessionHandle {
    session_id: SessionId,
    process_id: Option<u32>,
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
    kill_on_drop: bool,
}

impl SessionHandle {
    pub fn new(
        session_id: SessionId,
        process_id: Option<u32>,
        master: Box<dyn MasterPty + Send>,
        writer: Box<dyn Write + Send>,
        killer: Box<dyn ChildKiller + Send + Sync>,
    ) -> Self {
        Self {
            session_id,
            process_id,
            master,
            writer,
            killer,
            kill_on_drop: true,
        }
    }

    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    pub fn process_id(&self) -> Option<u32> {
        self.process_id
    }

    pub fn write_all(&mut self, bytes: &[u8]) -> Result<(), SshError> {
        self.writer.write_all(bytes).map_err(SshError::Write)?;
        self.writer.flush().map_err(SshError::Write)
    }

    pub fn resize(&mut self, viewport: Viewport) -> Result<(), SshError> {
        self.master
            .resize(crate::terminal::pty::pty_size(viewport))
            .map_err(|error| SshError::Resize(error.to_string()))
    }

    pub fn close(&mut self) -> Result<(), SshError> {
        self.kill_on_drop = false;
        self.killer.kill().map_err(SshError::Close)
    }

    pub fn disarm(&mut self) {
        self.kill_on_drop = false;
    }
}

impl fmt::Debug for SessionHandle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SessionHandle")
            .field("session_id", &self.session_id)
            .field("process_id", &self.process_id)
            .field("kill_on_drop", &self.kill_on_drop)
            .finish_non_exhaustive()
    }
}

impl Drop for SessionHandle {
    fn drop(&mut self) {
        if self.kill_on_drop {
            let _ = self.killer.kill();
        }
    }
}
