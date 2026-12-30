// Compiled independently with rustc. Only the executable is shared.
use std::{
    env, fs,
    io::{self, BufRead, Write},
    process,
    time::SystemTime,
};

fn main() {
    let home = std::path::PathBuf::from(env::var_os("HOME").unwrap());
    assert_eq!(env::var_os("CODEX_HOME").unwrap(), home);
    let root = home.parent().unwrap();
    let mut trace = fs::OpenOptions::new()
        .append(true)
        .open(root.with_extension("timing"))
        .ok();
    let mut mark = |event: &str| {
        if let Some(file) = &mut trace {
            writeln!(
                file,
                "{} {} {event}",
                SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap()
                    .as_micros(),
                process::id()
            )
            .unwrap();
        }
    };
    mark("start");
    let input = fs::read_to_string(root.join("archive.rpc")).unwrap();
    let mut lines = input.lines();
    let probe = match lines.next().unwrap() {
        "trap" => {
            fs::write(root.join("started"), []).unwrap();
            process::exit(1);
        }
        "probe" => true,
        "capture" => false,
        _ => process::exit(1),
    };
    let mut log = probe.then(|| fs::File::create(home.join("requests")).unwrap());
    let mut requests = io::stdin().lock().lines();
    let mut output = io::stdout().lock();
    for (i, line) in lines.enumerate() {
        let (method, response) = line.split_once('\t').unwrap();
        let Some(Ok(req)) = requests.next() else {
            process::exit(1)
        };
        if !req.contains(&format!(r#""method":"{method}""#)) {
            process::exit(1);
        }
        if let Some(file) = &mut log {
            writeln!(file, "{method}").unwrap();
            if method == "thread/list" && !req.contains(&format!(r#""archived":{}"#, i == 4)) {
                process::exit(2);
            }
            if method == "thread/read" {
                if !req.contains(r#""includeTurns":false"#) {
                    process::exit(3)
                }
                if !req.contains(r#""threadId":"a""#) {
                    process::exit(4)
                }
            }
        }
        if method != "initialized" {
            writeln!(output, "{response}").unwrap();
            output.flush().unwrap();
            if i == 0 {
                mark("frame");
            }
        }
    }
    if let Some(mut file) = log {
        if let Some(Ok(_)) = requests.next() {
            writeln!(file, "unexpected").unwrap();
            process::exit(5);
        }
    }
}
