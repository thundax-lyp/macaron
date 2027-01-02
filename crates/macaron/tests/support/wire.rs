use super::*;
use std::{
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpStream},
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};
pub(crate) static COUNT: AtomicUsize = AtomicUsize::new(0);
pub(crate) struct Wire {
    pub(crate) socket: BufReader<TcpStream>,
    pub(crate) addr: SocketAddr,
    pub(crate) token: String,
    pub(crate) project: String,
    pub(crate) worker: Option<std::thread::JoinHandle<()>>,
}
impl Wire {
    pub(crate) fn connect(
        addr: SocketAddr,
        token: String,
        project: &str,
        serve: impl FnOnce() + Send + 'static,
    ) -> Self {
        let worker = Some(std::thread::spawn(serve));
        let stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(90)))
            .unwrap();
        Self {
            socket: BufReader::new(stream),
            addr,
            token,
            project: project.into(),
            worker,
        }
    }
    pub(crate) fn send(&mut self, method: &str, mut params: Value) -> usize {
        let id = COUNT.fetch_add(1, Ordering::SeqCst) + 1;
        if !matches!(method, "Initialize" | "Decide") && params.get("project").is_none() {
            params["project"] = json!(self.project)
        }
        let frame = json!({"token":self.token,"host":self.addr,"origin":format!("http://{}",self.addr),"rpc":{"id":id,"jsonrpc":"2.0","method":method,"params":params}});
        writeln!(self.socket.get_mut(), "{frame}").unwrap();
        id
    }
    pub(crate) fn call(&mut self, method: &str, params: Value) -> Value {
        let id = self.send(method, params);
        let mut line = String::new();
        if self.socket.read_line(&mut line).unwrap() == 0 {
            return Value::Null;
        }
        assert!(line.len() <= 65536);
        for bad in ["QRY_SECRET", "B_PRIVATE", "data:image", "iVBORw0"] {
            assert!(!line.contains(bad))
        }
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], id);
        if reply.get("error").is_some() {
            assert!(reply.get("result").is_none());
            assert_eq!(
                reply["error"],
                json!({"code":-32000,"message":"无法核实请求或结果，请核对授权。发布结果未知时先查批次。"})
            );
            return json!(false);
        }
        reply["result"].clone()
    }
    pub(crate) fn init(&mut self) {
        assert_eq!(
            self.call("Initialize", json!({"version":1})),
            json!({"version":1})
        )
    }
    pub(crate) fn finish(mut self) {
        drop(self.socket);
        self.worker.take().unwrap().join().unwrap()
    }
}
