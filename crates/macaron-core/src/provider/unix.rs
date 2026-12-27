use std::{
    io,
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::Path,
    process::{Child, Command},
    thread::JoinHandle,
};

pub(super) struct Channel(UnixStream);

impl super::ChildChannel for Channel {
    type Input = UnixStream;
    type Output = UnixStream;

    fn prepare(command: &mut Command, _: &Path) -> io::Result<Self> {
        let (socket, peer) = UnixStream::pair()?;
        command
            .stdin(OwnedFd::from(peer.try_clone()?))
            .stdout(OwnedFd::from(peer));
        Ok(Self(socket))
    }
    fn attach(&mut self, _: &mut Child) -> io::Result<(Self::Input, Self::Output)> {
        Ok((self.0.try_clone()?, self.0.try_clone()?))
    }
    fn shutdown(&self) {
        let _ = self.0.shutdown(std::net::Shutdown::Both);
    }
    fn finish(&self, worker: JoinHandle<()>) {
        let _ = worker.join();
    }
}
