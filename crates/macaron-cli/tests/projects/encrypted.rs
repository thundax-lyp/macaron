// Same expectations on macOS, Linux and Windows. Only this test executable
// substitutes the desktop UI and system store. No test mode in the product.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use macaron_core::{
    credential::{Result, Target, Vault},
    vault::{self, Input},
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[derive(Default)]
struct Memory(RefCell<HashMap<String, Vec<u8>>>);
impl Vault for Memory {
    fn read(&self, t: &Target) -> Result<Option<Vec<u8>>> {
        Ok(self.0.borrow().get(t.id()).cloned())
    }
    fn write(&self, t: &Target, v: &[u8]) -> Result<()> {
        self.0.borrow_mut().insert(t.id().into(), v.to_vec());
        Ok(())
    }
    fn remove(&self, t: &Target) -> Result<()> {
        self.0.borrow_mut().remove(t.id());
        Ok(())
    }
}
fn rejected(kind: &str) -> &'static str {
    match kind {
        "create" => "unsaved",
        "changed" => "wrong",
        "recovery" => "wrong-recovery",
        _ => panic!("unknown fixture"),
    }
}
pub(super) fn sample(kind: &str) -> Result<Input> {
    if kind=="race" {
        let barrier=PathBuf::from(env::var_os("HOME").unwrap()).join("rotate");
        fs::write(&barrier,[]).unwrap();
        for _ in 0..600{
            if !barrier.exists(){return sample("change");}
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        panic!("timed out waiting for rotation")
    }
    let recovery = STANDARD.encode([71; 32]);
    let password = "synthetic local sample";
    let new = "synthetic changed sample";
    let body = match kind {
        "create" | "unsaved" => {
            json!({"kind":"create","secret":password,"new":recovery,"saved":kind=="create"})
        }
        "wrong-recovery" => json!({"kind":"recovery","secret":STANDARD.encode([72;32])}),
        "recovery" => json!({"kind":"recovery","secret":recovery}),
        "change" => json!({"kind":"recovery","secret":recovery,"new":new}),
        _ => {
            json!({"kind":"password","secret":match kind{"password"=>password,"changed"=>new,_=>"incorrect"}})
        }
    };
    Input::parse(&serde_json::to_vec(&body).unwrap())
}
#[test]
#[ignore = "private child of encrypted Local tests"]
fn driver() {
    let args: Vec<String> = serde_json::from_str(&env::var("VAULT_ARGS").unwrap()).unwrap();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let store = Rc::new(Memory::default());
    vault::with_store(store.clone(), || {
        let prompt = |mode: &str, _: &Path| {
            if mode == "pack" {
                return Input::parse(&serde_json::to_vec(&json!({"kind":"create","secret":"synthetic package sample","new":STANDARD.encode([73;32]),"saved":true})).unwrap());
            }
            match env::var("FIXTURE_KIND").unwrap().as_str() {
                "package" => Input::parse(
                    &serde_json::to_vec(
                        &json!({"kind":"password","secret":"synthetic package sample"}),
                    )
                    .unwrap(),
                ),
                "rescue" => Input::parse(
                    &serde_json::to_vec(
                        &json!({"kind":"recovery","secret":STANDARD.encode([73;32])}),
                    )
                    .unwrap(),
                ),
                k => sample(k),
            }
        };
        if args[0] == "auto-cycle" {
            let home = PathBuf::from(env::var_os("HOME").unwrap());
            let host = PathBuf::from(env::var_os("CODEX_HOME").unwrap());
            let root = Path::new(args[1]);
            let manage = |a, k| vault::manage(&home, &host, root, a, || sample(k).map(Some), || ());
            assert!(manage("remember", "wrong").is_err());
            assert!(store.0.borrow().is_empty());
            manage("remember", "recovery").unwrap();
            assert_eq!(store.0.borrow().len(), 1);
            let list = ["snapshot", "list", "--non-interactive", "--json"];
            let run = || crate::cli::dispatch(&list, prompt);
            assert_eq!(run(), std::process::ExitCode::SUCCESS);
            manage("change", "change").unwrap();
            assert_eq!(run(), std::process::ExitCode::SUCCESS);
            let mut checked = false;
            let output =
                macaron_core::backup::offline::read(&home.join(".macaron"), |view, _, _, _| {
                    let (handle, history) = view.open(args[2], args[3]).unwrap();
                    let record = history
                        .reading
                        .records
                        .iter()
                        .position(|r| !r.assets.is_empty())
                        .unwrap();
                    let one = std::num::NonZeroUsize::new(1).unwrap();
                    let cursor = handle.first(one).unwrap().next.unwrap();
                    assert!(handle.attachment(record, 0).is_ok());
                    manage("forget", "wrong").unwrap();
                    assert!(handle.attachment(record, 0).is_err() && handle.read().is_err());
                    assert!(cursor.resume(one).is_err() && view.list(args[2]).is_err());
                    checked = true;
                    Some(json!("must not escape"))
                });
            assert!(checked && output.is_none());
            assert!(store.0.borrow().is_empty());
            assert_ne!(run(), std::process::ExitCode::SUCCESS);
        } else {
            let status = crate::cli::dispatch(&args, prompt);
            let code = env::var("EXPECTED_STATUS").unwrap().parse::<u8>().unwrap();
            assert_eq!(status, std::process::ExitCode::from(code));
        }
    });
}
impl Machine {
    #[track_caller]
    pub(super) fn vault(&self, args: &[&str], kind: &str, code: u8) -> Value {
        let args = [args, &["--json"]].concat();
        let out = self.command(env::current_exe().unwrap())
            .env("VAULT_ARGS", serde_json::to_string(&args).unwrap())
            .env("FIXTURE_KIND", kind)
            .env("EXPECTED_STATUS", code.to_string())
            .args([
                "--ignored",
                "--exact",
                "offline::restore::encrypted::driver",
                "--nocapture",
            ])
            .output()
            .unwrap();
        let output = String::from_utf8(out.stdout).unwrap();
        assert!(
            !output.contains("synthetic local sample")
                && !output.contains("synthetic package sample")
                && !output.contains(&STANDARD.encode([73; 32]))
                && !output.contains(&STANDARD.encode([71; 32]))
        );
        let result: Value = output
            .lines()
            .find_map(|l| serde_json::from_str(l).ok())
            .unwrap_or(Value::Null);
        assert!(
            out.status.success() && !result.is_null(),
            "{} {:?} {}",
            args[0],
            result["error"],
            String::from_utf8_lossy(&out.stderr)
        );
        result
    }
    fn encrypted(&self, path: &Path, kind: &str) {
        let setup = [
            "setup",
            "--storage",
            "local",
            "--path",
            path.to_str().unwrap(),
            "--encrypted",
            "true",
        ];
        let q = self.vault(&setup, kind, 1);
        let yes = answer(&q, 0, "save");
        let apply = [&setup[..], &["--confirm", &yes]].concat();
        let before = files(path);
        let state = fs::read(self.home.join(".macaron/setup.json")).unwrap();
        self.vault(&apply, rejected(kind), 1);
        assert!(
            files(path) == before
                && fs::read(self.home.join(".macaron/setup.json")).unwrap() == state
        );
        let data = self.vault(&apply, kind, 0);
        assert_eq!(data["data"]["encrypted"], true);
    }
    // Query the whole isolated host, including archived threads. The fixture
    // fits one page per state. Never compare a partial result as a full set.
    pub(super) fn host_threads(&self) -> std::collections::BTreeSet<(bool, String)> {
        let mut host = self.start();
        let mut threads = std::collections::BTreeSet::new();
        for archived in [false, true] {
            let page = rpc(
                &mut host,
                1 + u64::from(archived),
                "thread/list",
                json!({"archived":archived,"modelProviders":[],"sourceKinds":macaron_core::capture::SOURCES,"limit":50}),
            );
            assert!(page["nextCursor"].is_null());
            for row in page["data"].as_array().unwrap() {
                assert!(threads.insert((archived, text(&row["id"]).to_owned())));
            }
        }
        threads
    }
    pub(super) fn verify_handoff(&self, done: &Value) {
        let target = &done["data"]["targetThreadId"];
        let operation = text(&done["data"]["operationId"]);
        let path = self
            .home
            .join(".macaron")
            .join(format!("restore-{operation}"));
        let read = |p: &Path| serde_json::from_slice::<Value>(&fs::read(p).unwrap()).unwrap();
        let intent = read(&path);
        assert_eq!(intent["v"], 2);
        Uuid::parse_str(text(&intent["key"])).unwrap();
        assert!(read(&path.with_extension("created")) == *target);
        let receipt = read(&path.with_extension("ready"));
        assert!(receipt == json!([intent, target]));
        let payload = ObjectRef::seal(receipt.to_string().as_bytes())
            .sha256
            .map(|b| format!("{b:02x}"))
            .concat();
        assert!(read(&path.with_extension("handed")) == payload);
        let mut server = self.start();
        let links = rpc(
            &mut server,
            1,
            "thread/attachment/list",
            json!({"threadId":target}),
        );
        assert!(links["nextCursor"].is_null());
        assert_eq!(links["data"].as_array().unwrap().len(), 1);
        let link = &links["data"][0];
        assert!(
            link["attachmentType"] == "macaron.restore.v2"
                && link["identityKey"] == intent["key"]
                && link["payload"] == payload
        );
        let owners = rpc(
            &mut server,
            2,
            "thread/attachmentOwner/list",
            json!({"attachmentType":"macaron.restore.v2","identityKey":intent["key"]}),
        );
        assert!(owners["nextCursor"].is_null());
        assert!(owners["data"] == json!([{"threadId":target,"archived":false}]));
    }
    fn rebind(&self, project: &Value, kind: &str) -> String {
        let bind = [
            "project",
            "bind",
            text(project),
            self.root.to_str().unwrap(),
            "--unlock",
        ];
        let yes = answer(&self.vault(&bind, kind, 1), 0, "bind");
        let saved = self.vault(&[&bind[..], &["--confirm", &yes]].concat(), kind, 0);
        text(&saved["data"]["syncId"]).to_owned()
    }
}
#[test]
#[ignore = "LA03_CODEX 0.180.0, real App Server, isolated homes"]
fn encrypted_restart() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut s, project, _) = Machine::new(&tmp.0.join("a"));
    let repo = tmp.0.join("vault");
    private_dir(&repo);
    a.encrypted(&repo, "create");
    let sync = a.rebind(&project, "recovery");
    let endpoint = responder();
    let id=rpc(&mut s,2,"thread/start",json!({"cwd":a.root.join("nested"),"projectId":project,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut s, 3, &id, "FIRST_RST");
    let backup = ["backup", "--project", &sync, "--unlock"];
    let yes = answer(&a.vault(&backup, "recovery", 1), 0, "mask");
    let result = a.vault(&[&backup[..], &["--confirm", &yes]].concat(), "recovery", 0);
    let snap = text(&result["data"]["snapshotId"]);
    let permit = [
        "backup",
        "--project",
        &sync,
        "--offline-read",
        "grant",
        "--unlock",
    ];
    let yes = answer(&a.vault(&permit, "recovery", 1), 0, "grant");
    a.vault(&[&permit[..], &["--confirm", &yes]].concat(), "recovery", 0);
    let png="iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    rpc(
        &mut s,
        4,
        "turn/start",
        json!({"threadId":id,"input":[{"type":"text","text":"MEDIA_RST"},{"type":"image","url":format!("data:image/png;base64,{png}")}]}),
    );
    loop {
        let e = s.receive().unwrap();
        if e["method"] == "turn/completed" && e["params"]["threadId"] == id {
            assert_eq!(e["params"]["turn"]["status"], "completed");
            break;
        }
    }
    let yes = answer(&a.vault(&backup, "recovery", 1), 0, "mask");
    let media = a.vault(&[&backup[..], &["--confirm", &yes]].concat(), "recovery", 0);
    let media_id = text(&media["data"]["snapshotId"]);
    for (args, expected) in [
        (vec!["thread", "search", "_RST", "--snapshot", media_id, "--unlock"], "thread occurrences"),
        (vec!["thread", "occurrences", text(&id), "_RST", "--snapshot", media_id, "--unlock"], "thread turns"),
    ] {
        let out = a.command(env::current_exe().unwrap())
            .env("VAULT_ARGS", serde_json::to_string(&args).unwrap())
            .env("FIXTURE_KIND", "recovery")
            .env("EXPECTED_STATUS", "0")
            .args(["--ignored", "--exact", "offline::restore::encrypted::driver", "--nocapture"])
            .output().unwrap();
        let output = String::from_utf8(out.stdout).unwrap();
        assert!(out.status.success() && output.contains(&format!("{expected} --snapshot '{media_id}' --unlock ")));
        assert!(!output.contains(&STANDARD.encode([71; 32])));
    }
    let occurrence=["thread","occurrences",text(&id),"_RST","--snapshot",media_id,"--limit","1"];
    let first=a.vault(&[&occurrence[..],&["--unlock"]].concat(),"recovery",0);
    let next=text(&first["data"]["nextCursor"]);
    let jump=text(&first["data"]["items"][0]["turnCursor"]);
    let resume=[&occurrence[..],&["--cursor",next]].concat();
    let second=a.vault(&[&resume[..],&["--unlock"]].concat(),"recovery",0);
    assert_eq!(second["data"]["items"][0]["snippet"],"MEDIA_RST");
    for args in [&resume[..],&["thread","turns",text(&id),"--snapshot",media_id,"--cursor",jump],
        &["thread","search","_RST","--snapshot",media_id]]{
        let denied=a.vault(args,"locked",1);
        assert!(denied.get("data").is_none()&&!denied.to_string().contains("_RST"));
    }
    let before = files(&repo);
    a.vault(
        &["auto-cycle", repo.to_str().unwrap(), text(&id), media_id],
        "recovery",
        0,
    );
    let archive = files(&repo);
    assert_eq!(
        archive
            .iter()
            .filter(|(p, data)| before.get(*p) != Some(*data))
            .count(),
        1
    );
    for (p, bytes) in &archive {
        let raw = STANDARD.decode(png).unwrap();
        assert!(!bytes.windows(raw.len()).any(|w| w == raw));
        for needle in [
            png,
            media_id,
            "MEDIA_RST",
            snap,
            text(&id),
            &sync,
            "FIRST_RST",
            "LA05_CANARY",
            a.root.to_str().unwrap(),
            "synthetic local sample",
            "synthetic changed sample",
            &STANDARD.encode([71; 32]),
        ] {
            assert!(!p.file_name().unwrap().to_string_lossy().contains(needle));
            assert!(!bytes.windows(needle.len()).any(|w| w == needle.as_bytes()));
        }
    }
    let list = ["snapshot", "list", "--unlock"];
    a.vault(&list, "password", 1);
    a.vault(&list, "changed", 0);
    a.vault(&list, "recovery", 0);
    a.vault(&list[..2], "locked", 1);
    a.vault(
        &["backup", "--project", &sync, "--non-interactive"],
        "locked",
        1,
    );
    assert!(archive == files(&repo));
    drop(s);
    fs::rename(tmp.0.join("a"), tmp.0.join("offline")).unwrap();
    for kind in ["changed", "recovery"] {
        let (b, other, dest, _) = Machine::new(&tmp.0.join(kind));
        drop(other);
        let (tx, rx) = std::sync::mpsc::channel();
        let url = observed_fixture(false, Some(tx));
        fs::write(b.host.join("config.toml"), format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {url:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n")).unwrap();

        let replica = tmp.0.join(format!("copy-{kind}"));
        private_dir(&replica);
        for (p, bytes) in &archive {
            let dest = replica.join(p.file_name().unwrap());
            fs::write(&dest, bytes).unwrap();
            mode(&dest, 0o600);
        }
        b.encrypted(&replica, kind);
        b.rebind(&dest, kind);
        let args = [
            "restore",
            "--snapshot",
            snap,
            "--thread",
            text(&id),
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
            "--unlock",
        ];
        let q = b.vault(&args, kind, 1);
        let yes = answer(&q, 0, "restore");
        let grant = answer(&q, 1, "grant");
        let apply = [&args[..], &["--confirm", &yes, "--confirm", &grant]].concat();
        let before = files(&replica);
        let mut expected = b.host_threads();
        assert!(expected.is_empty());
        b.vault(&apply, rejected(kind), 1);
        assert!(files_for_intent(&b.home).is_empty());
        assert!(b.host_threads() == expected);
        assert!(files(&replica) == before);
        let (path, data) = before
            .iter()
            .find(|(_, v)| v.len() > 100 && serde_json::from_slice::<Value>(v).is_err())
            .unwrap();
        let mut bad = data.clone();
        *bad.last_mut().unwrap() ^= 1;
        fs::write(path, &bad).unwrap();
        let damaged = files(&replica);
        assert!(b.host_threads() == expected);
        b.vault(&apply, kind, 1);
        assert!(b.host_threads() == expected);
        assert!(files(&replica) == damaged);
        assert!(files_for_intent(&b.home).is_empty());
        fs::write(path, data).unwrap();
        b.budget_gate(||b.vault(&[&args[..],&["--confirm",&yes]].concat(),kind,1));
        let done = b.vault(&apply, kind, 0);
        let target = &done["data"]["targetThreadId"];
        assert!(target.is_string() && *target != id);
        assert_eq!(done["data"]["association"], "verified");
        assert_eq!(done["data"]["reused"], false);
        b.verify_handoff(&done);
        let committed = files_for_intent(&b.home);
        let handed = committed
            .keys()
            .find(|p| p.extension().is_some_and(|x| x == "handed"))
            .unwrap();
        // Model an acknowledged remote link but missing local handoff marker.
        fs::remove_file(handed).unwrap();
        let incomplete = files_for_intent(&b.home);
        b.vault(&args[..9], "locked", 1);
        assert!(files_for_intent(&b.home) == incomplete);
        for _ in 0..2 {
            let token = answer(&b.vault(&args, kind, 1), 0, "restore");
            let retry = b.without_budget(||b.vault(&[&args[..], &["--confirm", &token]].concat(), kind, 0));
            assert!(retry["data"]["targetThreadId"] == *target);
            assert!(retry["data"]["operationId"] == done["data"]["operationId"]);
            assert_eq!(retry["data"]["reused"], true);
            assert_eq!(retry["data"]["association"], "verified");
            assert!(files_for_intent(&b.home) == committed);
            b.verify_handoff(&done);
        }
        let read = [
            "thread",
            "read",
            text(&id),
            "--snapshot",
            snap,
            "--replica",
            replica.to_str().unwrap(),
            "--unlock",
        ];
        assert!(b.vault(&read, kind, 0).to_string().contains("FIRST_RST"));
        assert!(!b
            .vault(&read[..7], "locked", 1)
            .to_string()
            .contains("FIRST_RST"));

        let mut restarted = b.start();
        let details = rpc(
            &mut restarted,
            10,
            "thread/read",
            json!({"threadId":target,"includeTurns":true}),
        );
        assert_eq!(details["thread"]["projectId"], dest);
        let resumed = rpc(
            &mut restarted,
            11,
            "thread/resume",
            json!({"threadId":target,"projectId":dest,"cwd":b.root.join("nested"),"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
        );
        assert_eq!(resumed["thread"]["id"], *target);
        turn(&mut restarted, 12, target, "NEW_RST");
        let request = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        let input = request["input"].to_string();
        assert_eq!(input.matches("FIRST_RST").count(), 1);
        assert_eq!(input.matches("NEW_RST").count(), 1);
        drop(restarted);
        assert!(expected.insert((false, text(target).to_owned())));
        assert!(b.host_threads() == expected);
        assert!(files(&replica) == before);
        // Model an existing intent whose final acknowledgement is missing.
        let ready = files_for_intent(&b.home)
            .into_keys()
            .find(|p| p.extension().is_some_and(|x| x == "ready"))
            .unwrap();
        fs::remove_file(ready).unwrap();
        let frozen = files_for_intent(&b.home);
        let locked = b.vault(&args[..9], "locked", 1);
        assert_eq!(locked["data"]["frozen"], true);
        let revoke = answer(&locked, 0, "revoke");
        b.vault(&[&args[..9], &["--confirm", &revoke]].concat(), "locked", 0);
        b.vault(&read, kind, 1);
        assert_eq!(b.vault(&apply, kind, 1)["data"]["frozen"], true);
        assert!(files_for_intent(&b.home) == frozen);
        assert!(b.host_threads() == expected);
    }
}

// Same on macOS, Linux, Windows. Only synthetic RPC threads and temporary stores.
#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn representation_orders() {
    for original_first in [false, true] {
        let tmp = Temp(
            env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(Uuid::new_v4().to_string()),
        );
        let (a, mut host, p, sync) = Machine::new(&tmp.0.join("source"));
        let (b, server, target, _) = Machine::new(&tmp.0.join("dest"));
        drop(server);
        let endpoint = responder();
        let id=rpc(&mut host,2,"thread/start",json!({"cwd":a.root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
        turn(&mut host, 3, &id, "password=RISK_TEST_VALUE");
        let mask = &["backup", "--project", &sync][..];
        let original = &[mask, &["--redaction", "original"]].concat()[..];
        let before = files(&a.store);
        let q = a.run(original, 1);
        assert!(!q.to_string().contains("RISK_TEST_VALUE"));
        a.run(
            &[original, &["--confirm", &answer(&q, 0, "cancel")]].concat(),
            1,
        );
        a.run(
            &[original, &["--confirm", &answer(&q, 0, "original")]].concat(),
            1,
        );
        assert!(before == files(&a.store));
        let (m, o) = if original_first {
            let o = a.confirm(original, "original");
            (a.confirm(mask, "mask"), o)
        } else {
            (a.confirm(mask, "mask"), a.confirm(original, "original"))
        };
        assert_ne!(o["data"]["snapshotId"], m["data"]["snapshotId"]);
        assert_eq!(m["results"][0]["queryOnly"], true);
        assert_eq!(o["results"][0]["originalVerified"], true);
        let before = files(&a.store);
        for _ in 0..2 {
            for (args, saved) in [(original, &o), (mask, &m)] {
                let r = a.run(args, 0);
                assert_eq!(r["data"]["published"], false);
                assert_eq!(r["data"]["snapshotId"], saved["data"]["snapshotId"]);
                assert!(files(&a.store) == before);
            }
        }
        b.configure(&a.store);
        b.confirm(
            &["project", "bind", text(&target), b.root.to_str().unwrap()],
            "bind",
        );
        let preview = [
            "restore",
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
            "--dry-run",
        ];
        let read = b.run(&preview, 1);
        assert_eq!(read["data"]["snapshotId"], o["data"]["snapshotId"]);
        assert_eq!(read["results"][0]["decision"], "risk");
        let exact = b.run(
            &[
                &preview[..],
                &["--snapshot", text(&m["data"]["snapshotId"])],
            ]
            .concat(),
            1,
        );
        assert_eq!(exact["results"][0]["decision"], "queryOnly");
        turn(&mut host, 4, &id, "SECOND");
        let stale = answer(&a.run(original, 1), 0, "original");
        turn(&mut host, 5, &id, "THIRD");
        a.run(&[original, &["--confirm", &stale]].concat(), 1);
        assert!(before == files(&a.store));
        let fresh = a.confirm(mask, "mask");
        let read = b.run(&preview, 1);
        assert_eq!(read["data"]["snapshotId"], fresh["data"]["snapshotId"]);
        assert_eq!(read["results"][0]["decision"], "queryOnly");
        assert!(b.host_threads().is_empty() && files_for_intent(&b.home).is_empty());
    }
}

#[test]
#[ignore = "LA03_CODEX 0.180.0"]
fn representation_sealed() {
    let tmp = Temp(
        env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string()),
    );
    let (a, mut host, p, _) = Machine::new(&tmp.0.join("source"));
    let repo = tmp.0.join("vault");
    private_dir(&repo);
    a.encrypted(&repo, "create");
    let sync = a.rebind(&p, "recovery");
    let endpoint = responder();
    let id=rpc(&mut host,2,"thread/start",json!({"cwd":a.root,"projectId":p,"ephemeral":false,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":endpoint,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}))["thread"]["id"].clone();
    turn(&mut host, 3, &id, "SEALED_SYNTHETIC");
    let first = tmp.0.join("first");
    let masked = tmp.0.join("masked");
    let risky = tmp.0.join("risky");
    let mut snapshots = vec![];
    for (path, choice) in [
        (&first, "original"),
        (&masked, "mask"),
        (&risky, "original"),
    ] {
        if path == &masked {
            turn(&mut host, 4, &id, "password=RISK_TEST_VALUE");
        }
        let mut args = vec!["backup", "--project", &sync, "--unlock"];
        if choice == "original" {
            args.extend(["--redaction", "original"]);
        }
        let before = files(&repo);
        let q = a.vault(&args, "recovery", 1);
        assert!(q["confirmations"][0]["question"]
            .as_str()
            .unwrap()
            .contains("加密"));
        assert!(!q.to_string().contains("RISK_TEST_VALUE"));
        assert!(before == files(&repo));
        let permit = answer(&q, 0, choice);
        let saved = a.vault(
            &[&args[..], &["--confirm", &permit]].concat(),
            "recovery",
            0,
        );
        let snap = text(&saved["data"]["snapshotId"]);
        snapshots.push(snap.to_owned());
        assert_eq!(saved["results"][0]["publication"], choice);
        assert_eq!(saved["results"][0]["encrypted"], true);
        let before = files(&repo);
        if path == &risky {
            let mask = a.vault(&["backup", "--project", &sync, "--unlock"], "recovery", 0);
            assert_eq!(mask["data"]["snapshotId"], snapshots[1]);
            assert_eq!(mask["data"]["published"], false);
            assert!(files(&repo) == before);
        }
        let mut export = vec![
            "backup",
            "--snapshot",
            snap,
            "--thread",
            text(&id),
            "--output",
            path.to_str().unwrap(),
            "--unlock",
        ];
        if choice == "original" {
            export.extend(["--redaction", "original"]);
        }
        a.vault(&export, "recovery", 1);
        export.extend(["--encrypted", "true"]);
        let preview = a.vault(&export, "recovery", 1);
        assert_eq!(preview["data"]["queryOnly"], choice == "mask");
        assert!(!preview.to_string().contains("RISK_TEST_VALUE"));
        if path == &masked {
            assert_eq!(preview["data"]["maskedCount"], 1);
        }
        let permit = answer(&preview, 0, choice);
        assert_eq!(preview["data"]["plaintext"], false);
        let mut swapped = export.clone();
        let other = tmp.0.join("elsewhere");
        swapped[6] = other.to_str().unwrap();
        a.vault(
            &[&swapped[..], &["--confirm", &permit]].concat(),
            "recovery",
            1,
        );
        assert!(!other.exists() && !path.exists());
        let done = a.vault(
            &[&export[..], &["--confirm", &permit]].concat(),
            "recovery",
            0,
        );
        let raw = fs::read(path).unwrap();
        assert_eq!(
            done["data"]["sha256"],
            ObjectRef::seal(&raw)
                .sha256
                .map(|b| format!("{b:02x}"))
                .concat()
        );
        for needle in [
            snap,
            text(&id),
            "SEALED_SYNTHETIC",
            "RISK_TEST_VALUE",
            "synthetic package sample",
        ] {
            assert!(!raw.windows(needle.len()).any(|w| w == needle.as_bytes()));
        }
        assert!(before == files(&repo));
    }
    drop(host);
    for kind in ["package", "rescue"] {
        a.vault(&["snapshot", "list", "--unlock"], kind, 1);
    }
    fs::rename(&repo, tmp.0.join("detached")).unwrap();
    fs::rename(&a.home, tmp.0.join("offline-home")).unwrap();
    let target = tmp.0.join("transfer");
    private_dir(&target);
    let copy = |path: PathBuf| {
        let out = target.join(path.file_name().unwrap());
        fs::copy(&path, &out).unwrap();
        assert!(
            ObjectRef::seal(&fs::read(&out).unwrap()) == ObjectRef::seal(&fs::read(&path).unwrap())
        );
        fs::remove_file(path).unwrap();
        out
    };
    let [first, masked, risky] = [first, masked, risky].map(copy);
    fs::rename(&a.host, tmp.0.join("offline")).unwrap();
    let (b, server, dest, _) = Machine::new(&tmp.0.join("destination"));
    drop(server);
    fs::write(b.host.join("config.toml"),format!("model = \"fixture-model\"\nmodel_context_window = 1000000\nmodel_provider = \"fixture\"\n[model_providers.fixture]\nname = \"fixture\"\nbase_url = {:?}\nwire_api = \"responses\"\nrequest_max_retries = 0\n",responder())).unwrap();
    for (path, snapshot) in [&first, &masked, &risky].into_iter().zip(&snapshots) {
        let name = path.to_str().unwrap();
        let verify = ["verify", "--source", name, "--unlock"];
        b.vault(&verify, "password", 1);
        b.vault(&verify, "recovery", 1);
        let check = b.vault(&verify, "rescue", 0);
        assert_eq!(&check["data"]["snapshotId"], snapshot);
        let read = b.vault(
            &["thread", "read", text(&id), "--source", name, "--unlock"],
            "package",
            0,
        );
        assert!(read.to_string().contains("SEALED_SYNTHETIC"));
        assert_eq!(read.to_string().contains("RISK_TEST_VALUE"), path == &risky);
        if path == &masked {
            assert!(read.to_string().contains("***************"));
        }
    }
    let mut damaged = fs::read(&first).unwrap();
    *damaged.last_mut().unwrap() ^= 1;
    let bad = tmp.0.join("damaged");
    fs::write(&bad, damaged).unwrap();
    mode(&bad, 0o600);
    b.vault(
        &["verify", "--source", bad.to_str().unwrap(), "--unlock"],
        "package",
        1,
    );
    for path in [&bad, &masked, &risky, &first] {
        let restore = [
            "restore",
            "--source",
            path.to_str().unwrap(),
            "--unlock",
            "--map",
            &sync,
            a.root.to_str().unwrap(),
            b.root.to_str().unwrap(),
        ];
        b.vault(&restore, "wrong", 1);
        assert!(b.host_threads().is_empty() && files_for_intent(&b.home).is_empty());
        let q = b.vault(&restore, "package", 1);
        if path == &bad || path == &masked {
            assert!(q["confirmations"].is_null());
        } else {
            let ok = path == &first;
            let done = b.vault(
                &[&restore[..], &["--confirm", &answer(&q, 0, "restore")]].concat(),
                "package",
                u8::from(!ok),
            );
            if ok {
                assert_eq!(done["data"]["prepared"], true);
                let imported = &done["data"]["targetThreadId"];
                let found = rpc(
                    &mut b.start(),
                    50,
                    "thread/read",
                    json!({"threadId":imported,"includeTurns":false}),
                );
                assert_eq!(found["thread"]["id"], *imported);
                assert_eq!(found["thread"]["projectId"], dest);
                let (tx, rx) = std::sync::mpsc::channel();
                let url = observed_fixture(false, Some(tx));
                let mut reopened = b.start();
                rpc(
                    &mut reopened,
                    51,
                    "thread/resume",
                    json!({"threadId":imported,"projectId":dest,"cwd":b.root,"modelProvider":"fixture","config":{"model_providers":{"fixture":{"name":"fixture","base_url":url,"wire_api":"responses","request_max_retries":0,"stream_max_retries":0}}}}),
                );
                turn(&mut reopened, 52, imported, "FOLLOW_UP");
                drop(reopened);
                let request = rx
                    .recv_timeout(std::time::Duration::from_secs(5))
                    .unwrap()
                    .to_string();
                assert_eq!(request.matches("SEALED_SYNTHETIC").count(), 1);
                assert!(!request.contains("RISK_TEST_VALUE"));
                assert!(b
                    .host_threads()
                    .contains(&(false, text(imported).to_owned())));
                return;
            }
            assert!(done["error"].as_str().unwrap().contains("不向模型"));
        }
        assert!(b.host_threads().is_empty() && files_for_intent(&b.home).is_empty());
    }
    panic!("expected clean import");
}

#[test]
#[ignore="LA03_CODEX 0.180.0"]
fn syn01_risk(){
 for encrypted in [false,true]{
    let tmp=Temp(rpc_temp());
    let (a,mut host,p,mut sync)=Machine::new(&tmp.0.join("a"));
    let mut root=a.store.clone();
    if encrypted{
        root=tmp.0.join("vault");private_dir(&root);
        a.encrypted(&root,"create");sync=a.rebind(&p,"recovery");
    }
    let id=scope::add(&mut host,10,&a.root,&p);
    turn(&mut host,14,&id,"password=RISK_TEST_VALUE");
    drop(host);
    let args=["sync","--project",&sync];
    let run=|extra:&[&str],code:u8|{
        let full=[&args[..],extra].concat();
        if encrypted{a.vault(&[&full[..],&["--unlock"]].concat(),"recovery",code)}else{a.run(&full,code.into())}
    };
    let before=files(&root);
    let q=run(&[],1);
    assert!(!q.to_string().contains("RISK_TEST_VALUE"));
    let cancel=answer(&q,0,"cancel");
    let token=answer(&q,0,"original");
    run(&["--confirm",&cancel],1);
    run(&["--confirm",&token],1);
    assert!(before==files(&root));
    let q=run(&[],1);
    let r=run(&["--confirm",&answer(&q,0,"original")],0);
    assert_eq!(r["results"][0]["encrypted"],encrypted);
    assert_eq!(r["results"][0]["originalVerified"],true);
    assert_eq!(r["data"]["commonVersions"][0]["verified"],true);
 }
}
