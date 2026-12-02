//! Local Beeper HTTP transport. Intended for a background worker, not the UI thread.
use crate::api::{Method, Operation, RequestError, RequestTarget};
use reqwest::blocking::Client;
use reqwest::header::{HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::de::DeserializeOwned;
use std::{fmt, io::Read, net::SocketAddr, time::Duration};

const RESPONSE_LIMIT: usize = 8 * 1024 * 1024;
const REQUEST_LIMIT: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportError {
    NonLoopback, InvalidToken, InvalidRequest, RequestTooLarge,
    ResponseTooLarge, Timeout, Connection, HttpStatus(u16), InvalidJson,
}
impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HttpStatus(code) => write!(f, "local API returned HTTP {code}"),
            other => write!(f, "{other:?}"),
        }
    }
}
impl std::error::Error for TransportError {}
impl From<RequestError> for TransportError {
    fn from(_: RequestError) -> Self { Self::InvalidRequest }
}
fn classify(err: reqwest::Error) -> TransportError {
    if err.is_timeout() { TransportError::Timeout } else { TransportError::Connection }
}

/// Explicitly scoped to a loopback socket, with no proxy or redirects.
/// Never expose tokens, URLs, response bodies or underlying HTTP errors in diagnostics.
pub struct LocalTransport {
    client: Client,
    address: SocketAddr,
    authorization: HeaderValue,
}
impl LocalTransport {
    pub fn new(address: SocketAddr, token: &str) -> Result<Self, TransportError> {
        if !address.ip().is_loopback() || address.port() == 0 {
            return Err(TransportError::NonLoopback);
        }
        if token.is_empty() || !token.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(TransportError::InvalidToken);
        }
        let mut authorization = HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| TransportError::InvalidToken)?;
        authorization.set_sensitive(true);
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(20))
            .pool_max_idle_per_host(2)
            .build().map_err(classify)?;
        Ok(Self { client, address, authorization })
    }

    pub fn execute(&self, target: &RequestTarget, body: Option<&[u8]>) -> Result<Vec<u8>, TransportError> {
        if body.is_some_and(|b| b.len() > REQUEST_LIMIT) { return Err(TransportError::RequestTooLarge); }
        let method = match target.method() {
            Method::Get => reqwest::Method::GET, Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT, Method::Delete => reqwest::Method::DELETE,
        };
        let mut request = self.client.request(method, format!("http://{}{}", self.address, target.relative_uri()))
            .header(AUTHORIZATION, self.authorization.clone());
        if let Some(bytes) = body {
            request = request.header(CONTENT_TYPE, "application/json").body(bytes.to_vec());
        }
        let response = request.send().map_err(classify)?;
        if !response.status().is_success() { return Err(TransportError::HttpStatus(response.status().as_u16())); }
        if response.content_length().is_some_and(|n| n > RESPONSE_LIMIT as u64) {
            return Err(TransportError::ResponseTooLarge);
        }
        let mut bytes = Vec::new();
        response.take((RESPONSE_LIMIT + 1) as u64).read_to_end(&mut bytes)
            .map_err(|e| if e.kind() == std::io::ErrorKind::TimedOut { TransportError::Timeout } else { TransportError::Connection })?;
        if bytes.len() > RESPONSE_LIMIT { return Err(TransportError::ResponseTooLarge); }
        Ok(bytes)
    }

    pub fn json<T: DeserializeOwned>(&self, target: &RequestTarget, body: Option<&serde_json::Value>) -> Result<T, TransportError> {
        let bytes = body.map(serde_json::to_vec).transpose().map_err(|_| TransportError::InvalidJson)?;
        let response = self.execute(target, bytes.as_deref())?;
        serde_json::from_slice(&response).map_err(|_| TransportError::InvalidJson)
    }

    pub fn accounts(&self) -> Result<serde_json::Value, TransportError> {
        self.json(&Operation::Accounts.target()?, None)
    }
    pub fn chats(&self, cursor: Option<&str>) -> Result<serde_json::Value, TransportError> {
        let mut target = Operation::Chats.target()?;
        if let Some(cursor) = cursor { target = target.with_query("cursor", cursor)?; }
        self.json(&target, None)
    }
    pub fn messages(&self, chat: &str, cursor: Option<&str>) -> Result<serde_json::Value, TransportError> {
        let mut target = Operation::Messages(chat).target()?;
        if let Some(cursor) = cursor { target = target.with_query("cursor", cursor)?; }
        self.json(&target, None)
    }
    pub fn send_text(&self, chat: &str, text: &str, reply_to: Option<&str>) -> Result<serde_json::Value, TransportError> {
        if text.is_empty() { return Err(TransportError::InvalidRequest); }
        let mut body = serde_json::json!({"text": text});
        if let Some(id) = reply_to { body["replyToMessageID"] = serde_json::Value::String(id.to_owned()); }
        self.json(&Operation::SendMessage(chat).target()?, Some(&body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_non_loopback_and_bad_tokens() {
        assert!(matches!(LocalTransport::new("192.0.2.1:23373".parse().unwrap(), "synthetic"), Err(TransportError::NonLoopback)));
        assert!(matches!(LocalTransport::new("127.0.0.1:23373".parse().unwrap(), "bad\nvalue"), Err(TransportError::InvalidToken)));
    }
}
