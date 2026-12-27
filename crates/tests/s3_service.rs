// All three hosts require a local RustFS executable and curl with AWS SigV4.
// Synthetic secrets are only transferred in memory, never as CLI arguments.
use std::{
    io::Write,
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};
use uuid::Uuid;
pub struct Service {
    pub url: String,
    pub secret: String,
    pub bucket: String,
    child: Child,
    root: PathBuf,
}
impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
impl Service {
    pub fn start() -> Self {
        let addr = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let root = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let dir = root.join("data");
        std::fs::create_dir_all(&dir).unwrap();
        let access = Uuid::new_v4().simple().to_string();
        let secret = Uuid::new_v4().simple().to_string();
        let mut command = Command::new(std::env::var_os("MACARON_RUSTFS").unwrap());
        command.env_clear();
        #[cfg(windows)]
        command
            .env("SystemRoot", std::env::var_os("SystemRoot").unwrap())
            .env("USERPROFILE", &root)
            .env("TEMP", &root)
            .env("TMP", &root);
        let child = command
            .env("HOME", &root)
            .env("RUSTFS_ADDRESS", addr.to_string())
            .env("RUSTFS_CONSOLE_ENABLE", "false")
            .env("RUSTFS_ACCESS_KEY", &access)
            .env("RUSTFS_SECRET_KEY", &secret)
            .arg(dir)
            .current_dir(&root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut s = Self {
            url: format!("http://{addr}"),
            secret: format!("{access}:{secret}"),
            bucket: format!("fixture-{}", Uuid::new_v4().simple()),
            root,
            child,
        };
        for _ in 0..150 {
            if TcpStream::connect(addr).is_ok() {
                break;
            }
            assert!(s.child.try_wait().unwrap().is_none());
            std::thread::sleep(Duration::from_millis(100));
        }
        for _ in 0..20 {
            if s.request("PUT", "").0 == 200 {
                return s;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("bucket unavailable")
    }
    pub fn request(&self, method: &str, path: &str) -> (u16, Vec<u8>) {
        let mut child = Command::new("curl")
            .args([
                "-q",
                "--noproxy",
                "*",
                "-s",
                "-K",
                "-",
                "--aws-sigv4",
                "aws:amz:us-east-1:s3",
                "-X",
                method,
                "-w",
                "%{http_code}",
                &format!("{}/{}{path}", self.url, self.bucket),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "user = \"{}\"", self.secret).unwrap();
        let mut out = child.wait_with_output().unwrap().stdout;
        let code = out.split_off(out.len() - 3);
        (std::str::from_utf8(&code).unwrap().parse().unwrap(), out)
    }
}
