//! Transport-independent request routing for the published Beeper Desktop API.
//! No credentials, network calls or live-account data are used in this module.
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method { Get, Post, Put, Delete }
impl Method {
    pub const fn as_str(self) -> &'static str {
        match self { Self::Get => "GET", Self::Post => "POST", Self::Put => "PUT", Self::Delete => "DELETE" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation<'a> {
    Accounts, SearchContacts(&'a str), ListContacts(&'a str),
    DownloadAsset, ServeAsset, UploadAsset, UploadAssetBase64,
    Chats, CreateChat, SearchChats, Chat(&'a str), ArchiveChat(&'a str),
    Messages(&'a str), SendMessage(&'a str), EditMessage(&'a str, &'a str),
    RemoveReaction(&'a str, &'a str), AddReaction(&'a str, &'a str),
    ClearReminder(&'a str), SetReminder(&'a str), FocusApp, Info, SearchMessages, Search,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestError { InvalidIdentifier, EmptyQueryKey }
impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidIdentifier => "identifier cannot be empty or a dot segment",
            Self::EmptyQueryKey => "query parameter key cannot be empty",
        })
    }
}
impl std::error::Error for RequestError {}

/// RFC 3986 percent encoding of individual path segments or query components.
fn encode(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut result = String::new();
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            result.push(char::from(b));
        } else {
            result.push('%');
            result.push(char::from(HEX[(b >> 4) as usize]));
            result.push(char::from(HEX[(b & 15) as usize]));
        }
    }
    result
}
fn identifier(value: &str) -> Result<String, RequestError> {
    if value.is_empty() || value == "." || value == ".." {
        Err(RequestError::InvalidIdentifier)
    } else {
        Ok(encode(value))
    }
}

/// A relative request target, constructed without accepting arbitrary URLs.
/// A transport must supply authentication and payload serialization separately.
#[derive(Clone, PartialEq, Eq)]
pub struct RequestTarget {
    method: Method,
    path: String,
    query: Vec<(String, String)>,
}
impl fmt::Debug for RequestTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // IDs and search terms may contain private information.
        f.debug_struct("RequestTarget").field("method", &self.method).finish_non_exhaustive()
    }
}
impl RequestTarget {
    pub fn method(&self) -> Method { self.method }
    pub fn with_query(mut self, key: &str, value: &str) -> Result<Self, RequestError> {
        if key.is_empty() { return Err(RequestError::EmptyQueryKey); }
        self.query.push((encode(key), encode(value)));
        Ok(self)
    }
    pub fn relative_uri(&self) -> String {
        let mut uri = self.path.clone();
        for (index, (key, value)) in self.query.iter().enumerate() {
            uri.push(if index == 0 { '?' } else { '&' });
            uri.push_str(key);
            uri.push('=');
            uri.push_str(value);
        }
        uri
    }
}

impl Operation<'_> {
    pub fn target(self) -> Result<RequestTarget, RequestError> {
        use Method::*;
        use Operation::*;
        let chat = |id| identifier(id).map(|id| format!("/v1/chats/{id}"));
        let message = |c, m| -> Result<String, RequestError> {
            Ok(format!("{}/messages/{}", chat(c)?, identifier(m)?))
        };
        let (method, path) = match self {
            Accounts => (Get, "/v1/accounts".into()),
            SearchContacts(a) => (Get, format!("/v1/accounts/{}/contacts", identifier(a)?)),
            ListContacts(a) => (Get, format!("/v1/accounts/{}/contacts/list", identifier(a)?)),
            DownloadAsset => (Post, "/v1/assets/download".into()),
            ServeAsset => (Get, "/v1/assets/serve".into()),
            UploadAsset => (Post, "/v1/assets/upload".into()),
            UploadAssetBase64 => (Post, "/v1/assets/upload/base64".into()),
            Chats => (Get, "/v1/chats".into()),
            CreateChat => (Post, "/v1/chats".into()),
            SearchChats => (Get, "/v1/chats/search".into()),
            Chat(c) => (Get, chat(c)?),
            ArchiveChat(c) => (Post, format!("{}/archive", chat(c)?)),
            Messages(c) => (Get, format!("{}/messages", chat(c)?)),
            SendMessage(c) => (Post, format!("{}/messages", chat(c)?)),
            EditMessage(c, m) => (Put, message(c, m)?),
            RemoveReaction(c, m) => (Delete, format!("{}/reactions", message(c, m)?)),
            AddReaction(c, m) => (Post, format!("{}/reactions", message(c, m)?)),
            ClearReminder(c) => (Delete, format!("{}/reminders", chat(c)?)),
            SetReminder(c) => (Post, format!("{}/reminders", chat(c)?)),
            FocusApp => (Post, "/v1/focus".into()),
            Info => (Get, "/v1/info".into()),
            SearchMessages => (Get, "/v1/messages/search".into()),
            Search => (Get, "/v1/search".into()),
        };
        Ok(RequestTarget { method, path, query: Vec::new() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Operation::*;

    #[test]
    fn routes_match_checked_in_openapi_inventory() {
        // Replace only the declared path placeholders with synthetic identifiers.
        let expected: std::collections::BTreeSet<_> = include_str!("../../docs/api-inventory.tsv")
            .lines().skip(1).map(|line| {
                let mut fields = line.split('\t');
                (fields.next().unwrap().to_owned(),
                 fields.next().unwrap().replace("{accountID}", "a").replace("{chatID}", "c").replace("{messageID}", "m"))
            }).collect();
        let actual: std::collections::BTreeSet<_> = [
            Accounts, SearchContacts("a"), ListContacts("a"), DownloadAsset, ServeAsset,
            UploadAsset, UploadAssetBase64, Chats, CreateChat, SearchChats, Chat("c"),
            ArchiveChat("c"), Messages("c"), SendMessage("c"), EditMessage("c","m"),
            RemoveReaction("c","m"), AddReaction("c","m"), ClearReminder("c"),
            SetReminder("c"), FocusApp, Info, SearchMessages, Search,
        ].into_iter().map(|op| {
            let target = op.target().unwrap();
            (target.method().as_str().to_owned(), target.relative_uri())
        }).collect();
        assert_eq!(actual.len(), 23);
        assert_eq!(actual, expected);
    }

    #[test]
    fn reserved_and_unicode_characters_are_encoded() {
        let target = Messages("!a/b:example.org?#%").target().unwrap();
        assert_eq!(target.relative_uri(), "/v1/chats/%21a%2Fb%3Aexample.org%3F%23%25/messages");
        let target = Search.target().unwrap().with_query("query", "a & 🦀").unwrap();
        assert_eq!(target.relative_uri(), "/v1/search?query=a%20%26%20%F0%9F%A6%80");
    }

    #[test]
    fn identifiers_reject_empty_and_dot_segments() {
        for id in ["", ".", ".."] {
            assert_eq!(Chat(id).target().unwrap_err(), RequestError::InvalidIdentifier);
            assert_eq!(EditMessage("ok", id).target().unwrap_err(), RequestError::InvalidIdentifier);
        }
    }

    #[test]
    fn queries_preserve_repeated_keys_and_opaque_cursor() {
        let target = Chats.target().unwrap()
            .with_query("accountIDs", "a").unwrap()
            .with_query("accountIDs", "b").unwrap()
            .with_query("cursor", "opaque|+/=").unwrap();
        assert_eq!(target.relative_uri(), "/v1/chats?accountIDs=a&accountIDs=b&cursor=opaque%7C%2B%2F%3D");
        assert_eq!(Chats.target().unwrap().with_query("", "a").unwrap_err(), RequestError::EmptyQueryKey);
    }

    #[test]
    fn debug_does_not_disclose_identifiers_or_search_values() {
        let target = Messages("private-room").target().unwrap().with_query("cursor","private-cursor").unwrap();
        let debug = format!("{target:?}");
        assert!(!debug.contains("private-room"));
        assert!(!debug.contains("private-cursor"));
    }
}
