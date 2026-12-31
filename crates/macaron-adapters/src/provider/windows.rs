//! Map cancelled I/O to a terminal error. Otherwise read_line and write_all
//! retry Interrupted and can block on an inherited pipe after the host exits.
use std::io::{self, Read, Write};
pub(super) struct Pipe<T>(pub T);
fn terminal(e: io::Error) -> io::Error {
    if e.kind() == io::ErrorKind::Interrupted {
        io::ErrorKind::BrokenPipe.into()
    } else {
        e
    }
}
impl<T: Read> Read for Pipe<T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf).map_err(terminal)
    }
}
impl<T: Write> Write for Pipe<T> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf).map_err(terminal)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

use std::{
    os::windows::{
        io::{AsHandle, AsRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    thread::JoinHandle,
    time::Duration,
};
use windows_sys::Win32::System::{
    Threading::CREATE_NO_WINDOW,
    IO::{CancelIoEx, CancelSynchronousIo},
};

pub(super) struct Channel(Vec<OwnedHandle>);

impl super::ChildChannel for Channel {
    type Input = Pipe<ChildStdin>;
    type Output = Pipe<ChildStdout>;

    fn prepare(command: &mut Command, home: &Path) -> io::Result<Self> {
        command
            .creation_flags(CREATE_NO_WINDOW)
            .env("USERPROFILE", home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        if let Some(root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", root);
        }
        Ok(Self(Vec::new()))
    }
    fn attach(&mut self, child: &mut Child) -> io::Result<(Self::Input, Self::Output)> {
        let input = child.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
        let output = child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
        for pipe in [input.as_handle(), output.as_handle()] {
            self.0.push(pipe.try_clone_to_owned()?);
        }
        Ok((Pipe(input), Pipe(output)))
    }
    fn shutdown(&self) {
        // Pipe I/O can only be cancelled reliably while waiting for each worker.
    }
    fn finish(&self, worker: JoinHandle<()>) {
        // Descendants may hold inherited pipes. Cancel only our own blocked I/O.
        while !worker.is_finished() {
            // SAFETY: the worker and duplicated pipe handles remain owned until join.
            unsafe {
                CancelSynchronousIo(worker.as_raw_handle());
                for pipe in &self.0 {
                    CancelIoEx(pipe.as_raw_handle(), std::ptr::null());
                }
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let _ = worker.join();
    }
}
