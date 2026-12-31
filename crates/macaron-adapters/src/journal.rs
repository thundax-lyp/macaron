use macaron_core::journal::{Error, Log, Storage};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};
pub struct Disk;
struct Locked(File);
impl Read for Locked {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}
impl Log for Locked {
    fn append(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.0.write_all(bytes)?;
        self.0.sync_all()?;
        Ok(())
    }
}
impl Storage for Disk {
    fn create(&self, path: &Path, header: &[u8]) -> Result<(), Error> {
        let mut opts = File::options();
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
        let mut file = opts.write(true).create_new(true).open(path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        }
        file.write_all(header)?;
        file.sync_all()?;
        #[cfg(unix)]
        File::open(path.canonicalize()?.parent().ok_or(Error::Io)?)?.sync_all()?;
        Ok(())
    }

    fn open(&self, path: &Path, exclusive: bool) -> Result<Box<dyn Log>, Error> {
        let file = File::options().read(true).append(exclusive).open(path)?;
        if exclusive {
            file.try_lock()
        } else {
            file.try_lock_shared()
        }
        .map_err(|_| Error::Busy)?;
        Ok(Box::new(Locked(file)))
    }
}
