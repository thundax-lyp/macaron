use macaron_adapters::provider::{StdioServer, Transport};
use serde_json::{json, Value};
pub(crate) fn rpc(s: &mut StdioServer, id: u64, method: &str, params: Value) -> Value {
    s.send(json!({"method":method,"id":id,"params":params}))
        .unwrap();
    loop {
        let frame = s.receive().unwrap();
        if frame["id"] == id {
            assert!(
                frame.get("error").is_none(),
                "{method} {:?}",
                frame["error"]["code"]
            );
            return frame["result"].clone();
        }
    }
}
pub(crate) fn responder() -> String {
    fixture(false)
}
pub(crate) fn fixture(tool: bool) -> String {
    observed_fixture(tool, None)
}
pub(crate) fn observed_fixture(
    tool: bool,
    observe: Option<std::sync::mpsc::Sender<Value>>,
) -> String {
    command_fixture(
        tool,
        observe,
        if cfg!(windows) {
            "Get-Content probe.txt"
        } else {
            "/bin/cat probe.txt"
        },
    )
}
pub(crate) fn command_fixture(
    tool: bool,
    observe: Option<std::sync::mpsc::Sender<Value>>,
    command: &'static str,
) -> String {
    reply_fixture(tool, observe, command, "LA05_CANARY")
}
pub(crate) fn reply_fixture(
    tool: bool,
    observe: Option<std::sync::mpsc::Sender<Value>>,
    command: &'static str,
    reply: &'static str,
) -> String {
    timed_fixture(tool, observe, command, reply, 0)
}
pub(crate) fn timed_fixture(
    tool: bool,
    observe: Option<std::sync::mpsc::Sender<Value>>,
    command: &'static str,
    reply: &'static str,
    delay: u64,
) -> String {
    controlled_fixture(tool, observe, command, reply, move || {
        std::thread::sleep(std::time::Duration::from_secs(delay))
    })
}
pub(crate) fn controlled_fixture(
    tool: bool,
    observe: Option<std::sync::mpsc::Sender<Value>>,
    command: &'static str,
    reply: &'static str,
    wait: impl Fn() + Send + Sync + 'static,
) -> String {
    let wait = std::sync::Arc::new(wait);
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = server.local_addr().unwrap();
    let mut call = tool;
    std::thread::spawn(move || {
        for stream in server.incoming().flatten() {
            let wait = wait.clone();
            let first = call;
            let observe = observe.clone();
            call = false;
            std::thread::spawn(move || {
                let mut stream = stream;
                let mut bytes = vec![0; 262144];
                let mut len = 0;
                loop {
                    let Ok(n) = stream.read(&mut bytes[len..]) else {
                        return;
                    };
                    if n == 0 {
                        return;
                    }
                    len += n;
                    let req = String::from_utf8_lossy(&bytes[..len]);
                    if let Some((headers, body)) = req.split_once("\r\n\r\n") {
                        let size = headers
                            .lines()
                            .find_map(|line| {
                                line.to_ascii_lowercase()
                                    .strip_prefix("content-length: ")?
                                    .parse::<usize>()
                                    .ok()
                            })
                            .unwrap_or(0);
                        if body.len() >= size {
                            if let Some(channel) = observe {
                                let _ = channel.send(serde_json::from_str(&body[..size]).unwrap());
                            }
                            break;
                        }
                    }
                }
                wait();
                let mut data = String::new();
                for event in [
                    json!({"type":"response.created","response":{"id":"resp_1"}}),
                    if first {
                        json!({"type":"response.output_item.done","item":{"type":"function_call","name":"exec_command","call_id":"fixture-call","arguments":json!({"cmd":command,"login":false}).to_string()}})
                    } else {
                        json!({"type":"response.output_item.done","item":{"type":"message","id":"msg_1","role":"assistant","content":[{"type":"output_text","text":reply}]}})
                    },
                    json!({"type":"response.completed","response":{"id":"resp_1","status":"completed","output":[]}}),
                ] {
                    data.push_str(&format!(
                        "event: {}\ndata: {event}\n\n",
                        event["type"].as_str().unwrap()
                    ));
                }
                let _=write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{data}",data.len());
            });
        }
    });
    format!("http://{address}/v1")
}

pub(crate) fn wait_turn(s: &mut StdioServer, id: &Value) {
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" && e["params"]["threadId"] == *id {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
}
