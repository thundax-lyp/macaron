//! Local service authorization only. This does not exercise user decisions.
use macaron_app_server::session::{Denied, Operation, Request, Scope, Session};
use Operation::*;

const SAMPLE: &str = "synthetic-session-f09";

fn request() -> Request<'static> {
    Request {
        peer: "127.0.0.1".parse().unwrap(),
        host: "127.0.0.1:8123",
        origin: "http://127.0.0.1:8123",
        token: SAMPLE,
    }
}

fn session(scope: Scope) -> Session {
    Session::new(
        request().host.parse().unwrap(),
        SAMPLE.into(),
        scope,
        vec![SaveConfig, Decide, RunTask, ReadHistory],
    )
    .unwrap()
}

#[derive(Default)]
struct Probe {
    calls: usize,
    protected: Vec<Operation>,
}

impl Probe {
    fn invoke(&mut self, op: Operation) -> usize {
        self.calls += 1;
        self.protected.push(op);
        self.calls
    }
}

#[test]
fn dispatches_each_authorized_request_once() {
    for (scope, op) in [(Scope::Service, Decide), (Scope::Configuration, SaveConfig)] {
        let service = session(scope);
        let mut probe = Probe::default();
        for count in 1..=2 {
            assert_eq!(
                service.dispatch(&request(), op, |key| probe.invoke(key)),
                Ok(count)
            );
            assert_eq!(probe.calls, count);
            assert!(probe.protected == vec![op; count]);
        }
    }
}

fn rejected(service: &Session, input: Request<'_>, op: Operation) {
    let mut probe = Probe {
        calls: 0,
        protected: vec![SaveConfig],
    };
    for _ in 0..2 {
        let error = service
            .dispatch(&input, op, |key| probe.invoke(key))
            .unwrap_err();
        assert_eq!(error, Denied);
        assert_eq!(format!("{error:?}"), "Denied");
        assert_eq!(probe.calls, 0);
        assert!(probe.protected == [SaveConfig]);
    }
}

#[test]
fn rejects_untrusted_sources_and_invalid_sessions() {
    let service = session(Scope::Service);
    rejected(
        &service,
        Request {
            peer: "192.0.2.1".parse().unwrap(),
            ..request()
        },
        Decide,
    );
    rejected(
        &service,
        Request {
            host: "external.invalid",
            ..request()
        },
        Decide,
    );
    for origin in [
        "",
        "null",
        "http://external.invalid",
        "http://127.0.0.1:8124",
        "http://127.0.0.1:8123@external.invalid",
    ] {
        rejected(
            &service,
            Request {
                origin,
                ..request()
            },
            Decide,
        );
    }
    for token in ["", "synthetic-session-f00"] {
        rejected(&service, Request { token, ..request() }, Decide);
    }
}

#[test]
fn requires_both_scope_and_grant() {
    let temporary = session(Scope::Configuration);
    for op in [Decide, ReadHistory, RunTask, PreviewConfig] {
        rejected(&temporary, request(), op);
    }
    rejected(&session(Scope::Service), request(), PreviewConfig);
}

#[test]
fn refuses_invalid_session_setup() {
    for (address, token) in [
        ("0.0.0.0:8123", SAMPLE),
        ("127.0.0.1:0", SAMPLE),
        ("[::1]:8123", " "),
    ] {
        assert!(Session::new(
            address.parse().unwrap(),
            token.into(),
            Scope::Service,
            vec![Decide]
        )
        .is_err());
    }
}
