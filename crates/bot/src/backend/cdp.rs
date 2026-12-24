//! The only DevTools surface the bot uses. Methods are checked against an allowlist before anything is sent:
//! the page's script, DOM and debugger domains are never reachable from here.

use crate::Res;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};
use tungstenite::{WebSocket, stream::MaybeTlsStream};

/// Methods the bot may call. Anything else is refused before it reaches the browser.
pub const ALLOWED: &[&str] = &[
    "Page.enable",
    "Page.navigate",
    "Page.captureScreenshot",
    "Page.bringToFront",
    "Page.setWebLifecycleState",
    "Emulation.setDeviceMetricsOverride",
    "Emulation.setTouchEmulationEnabled",
    "Emulation.setScreenOrientationOverride",
    "Emulation.setFocusEmulationEnabled",
    "Input.dispatchTouchEvent",
    "Browser.close",
];

/// Domains that are refused outright, even if someone later adds a method to the allowlist by mistake.
pub const FORBIDDEN_DOMAINS: &[&str] = &[
    "Runtime", "DOM", "Debugger", "Target", "Console", "Log", "Storage",
];

pub fn check_allowed(method: &str) -> Res<()> {
    let domain = method.split('.').next().unwrap_or("");
    if FORBIDDEN_DOMAINS.contains(&domain) {
        return Err(format!("refused: the {domain} domain is not available to the bot ({method})").into());
    }
    if !ALLOWED.contains(&method) {
        return Err(format!("refused: {method} is not on the bot's DevTools allowlist").into());
    }
    Ok(())
}

pub struct Cdp {
    ws: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
    /// Load events seen while waiting for replies.
    pub loaded: u32,
}

/// Fetches the list of debuggable pages over plain HTTP and returns the first page's websocket URL.
pub fn page_socket_url(port: u16, timeout: Duration) -> Res<String> {
    let until = Instant::now() + timeout;
    loop {
        if let Ok(body) = http_get(port, "/json/list")
            && let Ok(list) = serde_json::from_str::<Value>(&body)
            && let Some(url) = list
                .as_array()
                .and_then(|a| a.iter().find(|t| t["type"] == "page"))
                .and_then(|t| t["webSocketDebuggerUrl"].as_str())
        {
            return Ok(url.to_string());
        }
        if Instant::now() >= until {
            return Err(format!("browser did not expose a page on port {port}").into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn http_get(port: u16, path: &str) -> Res<String> {
    let addr = ("127.0.0.1", port)
        .to_socket_addrs()?
        .next()
        .ok_or("no address")?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(500))?;
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    write!(
        s,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )?;
    // Read until the server closes, or until the time limit passes once some of the reply has arrived.
    let mut raw = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match s.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => raw.extend_from_slice(&chunk[..n]),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) && !raw.is_empty() =>
            {
                break;
            }
            Err(e) => return Err(e.into()),
        }
    }
    let raw = String::from_utf8_lossy(&raw).to_string();
    raw.split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .ok_or_else(|| "bad HTTP reply".into())
}

impl Cdp {
    pub fn connect(url: &str) -> Res<Cdp> {
        let (ws, _) = tungstenite::connect(url).map_err(|e| format!("websocket: {e}"))?;
        if let MaybeTlsStream::Plain(s) = ws.get_ref() {
            s.set_read_timeout(Some(Duration::from_millis(200)))?;
        }
        Ok(Cdp {
            ws,
            next_id: 1,
            loaded: 0,
        })
    }

    /// Sends a command and waits for its reply, handling events on the way. Refused methods never leave the bot.
    pub fn call(&mut self, method: &str, params: Value) -> Res<Value> {
        check_allowed(method)?;
        let id = self.next_id;
        self.next_id += 1;
        self.ws.send(tungstenite::Message::Text(
            json!({"id": id, "method": method, "params": params})
                .to_string()
                .into(),
        ))?;
        // A software-rendered frame on a loaded machine can take many seconds.
        let until = Instant::now() + Duration::from_secs(150);
        loop {
            if Instant::now() > until {
                return Err(format!("no reply to {method}").into());
            }
            let msg = match self.ws.read() {
                Ok(m) => m,
                Err(tungstenite::Error::Io(e))
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    continue;
                }
                Err(e) => return Err(format!("websocket read: {e}").into()),
            };
            let tungstenite::Message::Text(text) = msg else {
                continue;
            };
            let v: Value = serde_json::from_str(text.as_str())?;
            if v["method"] == "Page.loadEventFired" {
                self.loaded += 1;
            }
            if v["id"].as_u64() == Some(id) {
                if let Some(err) = v.get("error") {
                    return Err(format!("{method} failed: {err}").into());
                }
                return Ok(v["result"].clone());
            }
        }
    }

    /// Waits until a page load has finished after `since` loads were already counted.
    pub fn wait_for_load(&mut self, since: u32, timeout: Duration) -> Res<()> {
        let until = Instant::now() + timeout;
        while self.loaded <= since {
            if Instant::now() > until {
                return Err("page did not finish loading".into());
            }
            match self.ws.read() {
                Ok(tungstenite::Message::Text(text)) => {
                    let v: Value = serde_json::from_str(text.as_str())?;
                    if v["method"] == "Page.loadEventFired" {
                        self.loaded += 1;
                    }
                }
                Ok(_) => {}
                Err(tungstenite::Error::Io(e))
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(e) => return Err(format!("websocket read: {e}").into()),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_dom_and_debugger_are_refused() {
        for m in [
            "Runtime.evaluate",
            "DOM.getDocument",
            "Debugger.enable",
            "Target.attachToTarget",
            "Page.addScriptToEvaluateOnNewDocument",
        ] {
            assert!(check_allowed(m).is_err(), "{m} must be refused");
        }
    }

    #[test]
    fn input_and_navigation_are_allowed() {
        for m in [
            "Page.navigate",
            "Page.captureScreenshot",
            "Input.dispatchTouchEvent",
            "Emulation.setTouchEmulationEnabled",
        ] {
            assert!(check_allowed(m).is_ok(), "{m} must be allowed");
        }
    }
}
