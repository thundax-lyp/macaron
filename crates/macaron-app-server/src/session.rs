//! Established local HTTP sessions. The transport supplies the socket peer
//! and rejects duplicate headers before constructing a request.
use std::net::{IpAddr, SocketAddr};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Configuration,
    Service,
}

/// Server-side route keys independent of wire names.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Handshake,
    Doctor,
    OfflineStatus,
    ListProjects,
    Capacity,
    SelectProject,
    TestStorage,
    PreviewConfig,
    SaveConfig,
    CancelConfig,
    Decide,
    ReadHistory,
    RunTask,
}

pub struct Session {
    host: String,
    origin: String,
    token: String,
    scope: Scope,
    grants: Vec<Operation>,
}

pub struct Request<'a> {
    pub peer: IpAddr,
    pub host: &'a str,
    pub origin: &'a str,
    pub token: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Denied;

impl Session {
    /// Use the actual listener address and server-issued grants.
    pub fn new(
        local: SocketAddr,
        token: String,
        scope: Scope,
        grants: Vec<Operation>,
    ) -> Result<Self, Denied> {
        if !local.ip().is_loopback() || local.port() == 0 || token.trim().is_empty() {
            return Err(Denied);
        }
        let host = if local.port() == 80 {
            match local.ip() {
                IpAddr::V4(ip) => ip.to_string(),
                IpAddr::V6(ip) => format!("[{ip}]"),
            }
        } else {
            local.to_string()
        };
        Ok(Self {
            origin: format!("http://{host}"),
            host,
            token,
            scope,
            grants,
        })
    }

    fn permits(&self, operation: Operation) -> bool {
        use Operation::*;
        let in_scope = self.scope == Scope::Service
            || matches!(
                operation,
                TestStorage | PreviewConfig | SaveConfig | CancelConfig
            );
        in_scope && self.grants.contains(&operation)
    }

    /// Resolve the operation on the server and pass the checked key to the handler.
    pub fn dispatch<T>(
        &self,
        request: &Request<'_>,
        operation: Operation,
        handler: impl FnOnce(Operation) -> T,
    ) -> Result<T, Denied> {
        if !request.peer.is_loopback()
            || request.host != self.host
            || request.origin != self.origin
            || request.token != self.token
            || !self.permits(operation)
        {
            return Err(Denied);
        }
        Ok(handler(operation))
    }
}
