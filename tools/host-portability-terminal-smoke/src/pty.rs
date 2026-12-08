//! Bounded PTY driver that feeds live output into the terminal oracle.

use crate::oracle::{CellReadback, ReferenceTerminal, TerminalSnapshot, TerminalStateOracle};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::io::{Read as _, Write};
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

/// Options for one owned child.
#[derive(Debug, Clone, Copy)]
pub struct PtyOptions {
    /// Initial columns.
    pub columns: u16,
    /// Initial rows.
    pub rows: u16,
    /// Total capture limit.
    pub output_limit: usize,
    /// Default checkpoint timeout.
    pub timeout: Duration,
}

impl Default for PtyOptions {
    fn default() -> Self {
        Self {
            columns: 80,
            rows: 24,
            output_limit: 256 * 1024,
            timeout: Duration::from_secs(8),
        }
    }
}

/// Result of a completed child run.
#[derive(Debug)]
pub struct PtyOutcome {
    /// Whether the child exited successfully.
    pub success: bool,
    /// Captured bytes, bounded by `PtyOptions::output_limit`.
    pub bytes: Vec<u8>,
    /// Final interpreted state.
    pub snapshot: TerminalSnapshot,
}

/// One owned PTY child plus its reader, oracle, and bounds.
///
/// The oracle type parameter defaults to the reference interpreter so the
/// maintained scenarios stay source-compatible. The opt-in libghostty path
/// selects its backend with [`PtySession::spawn_with_oracle`].
pub struct PtySession<O: TerminalStateOracle = ReferenceTerminal> {
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Box<dyn Write + Send>>,
    child: Box<dyn Child + Send>,
    receiver: Receiver<Vec<u8>>,
    reader: Option<std::thread::JoinHandle<()>>,
    terminal: O,
    bytes: Vec<u8>,
    output_limit: usize,
    finished: bool,
}

impl PtySession<ReferenceTerminal> {
    /// Spawns `binary` with `args` in a new PTY.
    pub fn spawn(binary: &Path, args: &[&str], options: PtyOptions) -> Result<Self, String> {
        Self::spawn_with_env(binary, args, options, &[])
    }

    /// Spawns `binary` with explicit environment additions in a new PTY.
    ///
    /// The caller supplies every value; this driver never reads the ambient
    /// environment to decide what a shell should observe.
    pub fn spawn_with_env(
        binary: &Path,
        args: &[&str],
        options: PtyOptions,
        env: &[(&str, &str)],
    ) -> Result<Self, String> {
        Self::spawn_with_oracle_env(
            binary,
            args,
            options,
            ReferenceTerminal::new(options.columns, options.rows),
            env,
        )
    }
}

impl<O: TerminalStateOracle> PtySession<O> {
    /// Spawns `binary` with `args` and an explicitly selected oracle.
    pub fn spawn_with_oracle(
        binary: &Path,
        args: &[&str],
        options: PtyOptions,
        oracle: O,
    ) -> Result<Self, String> {
        Self::spawn_with_oracle_env(binary, args, options, oracle, &[])
    }

    /// Spawns `binary` with explicit environment additions and an oracle.
    pub fn spawn_with_oracle_env(
        binary: &Path,
        args: &[&str],
        options: PtyOptions,
        oracle: O,
        env: &[(&str, &str)],
    ) -> Result<Self, String> {
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: options.rows,
                cols: options.columns,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|error| format!("PTY open failed: {error}"))?;
        let mut command = CommandBuilder::new(binary);
        for arg in args {
            command.arg(arg);
        }
        for (key, value) in env {
            command.env(key, value);
        }
        let child = pair
            .slave
            .spawn_command(command)
            .map_err(|error| format!("PTY spawn failed: {error}"))?;
        drop(pair.slave);
        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|error| format!("PTY reader clone failed: {error}"))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|error| format!("PTY writer failed: {error}"))?;
        let (sender, receiver) = channel();
        let reader_thread = std::thread::spawn(move || {
            let mut buffer = [0u8; 8192];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        if sender.send(buffer[..count].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            master: Some(pair.master),
            writer: Some(writer),
            child,
            receiver,
            reader: Some(reader_thread),
            terminal: oracle,
            bytes: Vec::new(),
            output_limit: options.output_limit,
            finished: false,
        })
    }

    /// Returns the current interpreted state.
    #[must_use]
    pub fn snapshot(&self) -> TerminalSnapshot {
        self.terminal.snapshot()
    }

    /// Returns the selected oracle.
    #[must_use]
    pub fn oracle(&self) -> &O {
        &self.terminal
    }

    /// Captures a cell/scrollback read-back from the selected oracle.
    #[must_use]
    pub fn read_back(&self) -> CellReadback {
        self.terminal.read_back()
    }

    /// Whether a previous read-back no longer matches the selected oracle.
    #[must_use]
    pub fn read_back_is_stale(&self, read_back: &CellReadback) -> bool {
        self.terminal.read_back_is_stale(read_back)
    }

    /// Returns the captured bytes so far.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Writes input to the child.
    pub fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        let Some(writer) = self.writer.as_mut() else {
            return Err("PTY writer is closed".to_string());
        };
        writer
            .write_all(bytes)
            .and_then(|()| writer.flush())
            .map_err(|error| format!("PTY input failed: {error}"))
    }

    /// Resizes the owned PTY.
    pub fn resize(&mut self, columns: u16, rows: u16) -> Result<(), String> {
        let Some(master) = self.master.as_ref() else {
            return Err("PTY master is closed".to_string());
        };
        master
            .resize(PtySize {
                rows,
                cols: columns,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|error| format!("PTY resize failed: {error}"))?;
        self.terminal.resize(columns, rows)
    }

    /// Reads available output until `predicate` accepts a snapshot or the
    /// timeout expires. The child is killed and reaped on timeout.
    pub fn wait_for(
        &mut self,
        predicate: impl Fn(&TerminalSnapshot) -> bool,
        timeout: Duration,
    ) -> Result<TerminalSnapshot, String> {
        let deadline = Instant::now() + timeout;
        loop {
            let snapshot = self.terminal.snapshot();
            if predicate(&snapshot) {
                return Ok(snapshot);
            }
            if Instant::now() >= deadline {
                let tail = snapshot
                    .text_lines()
                    .into_iter()
                    .filter(|line| !line.is_empty())
                    .collect::<Vec<_>>()
                    .join(" | ");
                let killed = self.terminate();
                return Err(format!(
                    "PTY checkpoint timed out after {timeout:?}; last screen: {tail}{killed}"
                ));
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if !self.receive_for(remaining.min(Duration::from_millis(100)))? {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    /// Reads until the visible screen contains `needle`.
    pub fn wait_for_text(
        &mut self,
        needle: &str,
        timeout: Duration,
    ) -> Result<TerminalSnapshot, String> {
        let needle = needle.to_string();
        self.wait_for(|snapshot| snapshot.screen_text().contains(&needle), timeout)
    }

    /// Waits for child exit, then drains and reaps the owned reader.
    pub fn finish(mut self, timeout: Duration) -> Result<PtyOutcome, String> {
        let deadline = Instant::now() + timeout;
        let mut status = None;
        while Instant::now() < deadline {
            match self
                .child
                .try_wait()
                .map_err(|error| format!("PTY wait failed: {error}"))?
            {
                Some(value) => {
                    status = Some(value);
                    break;
                }
                None => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        let success = if let Some(status) = status {
            status.success()
        } else {
            self.child
                .kill()
                .map_err(|error| format!("timed-out child kill failed: {error}"))?;
            self.child
                .wait()
                .map_err(|error| format!("timed-out child wait failed: {error}"))?;
            return Err(format!("PTY child did not exit within {timeout:?}"));
        };
        self.finished = true;
        self.writer = None;
        self.master = None;
        let drain_deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < drain_deadline {
            match self.receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(chunk) => self.append(&chunk)?,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        if let Some(reader) = self.reader.take() {
            reader
                .join()
                .map_err(|_| "PTY reader panicked".to_string())?;
        }
        Ok(PtyOutcome {
            success,
            bytes: std::mem::take(&mut self.bytes),
            snapshot: self.terminal.snapshot(),
        })
    }

    fn receive_for(&mut self, timeout: Duration) -> Result<bool, String> {
        match self.receiver.recv_timeout(timeout) {
            Ok(chunk) => {
                self.append(&chunk)?;
                Ok(true)
            }
            Err(RecvTimeoutError::Timeout) => Ok(false),
            Err(RecvTimeoutError::Disconnected) => Ok(false),
        }
    }

    fn append(&mut self, chunk: &[u8]) -> Result<(), String> {
        if self.bytes.len().saturating_add(chunk.len()) > self.output_limit {
            let killed = self.terminate();
            return Err(format!(
                "PTY output exceeded {} bytes{killed}",
                self.output_limit
            ));
        }
        self.bytes.extend_from_slice(chunk);
        self.terminal.feed(chunk);
        Ok(())
    }

    fn terminate(&mut self) -> String {
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.finished = true;
        self.writer = None;
        self.master = None;
        String::new()
    }
}

impl<O: TerminalStateOracle> Drop for PtySession<O> {
    fn drop(&mut self) {
        if !self.finished {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        self.writer = None;
        self.master = None;
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

/// Timeout used by the maintained smoke scenarios.
pub const CHECKPOINT_TIMEOUT: Duration = Duration::from_secs(8);
