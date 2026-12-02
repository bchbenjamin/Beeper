//! Shared session controller for native frontend workers.
use crate::{cache::SessionCache, models::{AttachmentInput, ChatKind, ContactCandidate, Direction}, runtime, transport::{LocalTransport, TransportError}};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::net::SocketAddr;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    Connect { address: SocketAddr, token: String },
    Disconnect, Discover, RuntimeInfo, Accounts, RefreshChats,
    ChatDetails { chat: String },
    RefreshMessages { chat: String },
    OlderChats { cursor: String },
    OlderMessages { chat: String, cursor: String },
    CachedChats, CachedMessages { chat: String },
    SearchChats { query: String }, SearchMessages { query: String },
    SearchContacts { account: String, query: String },
    ListContacts { account: String, cursor: Option<String>, query: Option<String>, limit: u16 },
    UnifiedSearch { query: String },
    SendText { chat: String, text: String, reply_to: Option<String> },
    EditText { chat: String, message: String, text: String },
    Archive { chat: String, archived: bool },
    React { chat: String, message: String, key: String, transaction: Option<String> },
    RemoveReaction { chat: String, message: String, key: String },
    SetReminder { chat: String, at_ms: u64, dismiss_on_incoming: bool },
    ClearReminder { chat: String },
    CreateChat { account: String, group: bool, participants: Vec<String>, title: Option<String>, first_message: Option<String> },
    StartChat { account: String, candidate: ContactCandidate, allow_invite: bool },
    UploadBase64 { content: String, file_name: Option<String>, mime_type: Option<String> },
    SendAttachment { chat: String, attachment: AttachmentInput, text: Option<String>, reply_to: Option<String> },
    DownloadAsset { url: String },
}
#[derive(Default)]
pub struct Session { transport: Option<LocalTransport>, cache: SessionCache }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionError { Disconnected, Transport(TransportError), Serialization }
impl From<TransportError> for SessionError {
    fn from(value: TransportError) -> Self { Self::Transport(value) }
}
fn value<T: Serialize>(data: T) -> Result<Value, SessionError> {
    serde_json::to_value(data).map_err(|_| SessionError::Serialization)
}
impl SessionError {
    pub fn code(self) -> String {
        match self {
            Self::Disconnected => "not_connected".into(),
            Self::Serialization => "serialization_failed".into(),
            Self::Transport(e) => format!("{e}"),
        }
    }
}
impl Session {
    fn transport(&self) -> Result<&LocalTransport,SessionError> {
        self.transport.as_ref().ok_or(SessionError::Disconnected)
    }
    pub fn execute(&mut self, action: Action) -> Result<Value, SessionError> {
        use Action::*;
        match action {
            Connect { address, token } => {
                let t = LocalTransport::new(address,&token)?;
                let info = t.typed_runtime_info()?;
                self.cache.clear();
                self.transport = Some(t);
                value(info)
            }
            Disconnect => { self.transport = None; self.cache.clear(); Ok(Value::Null) }
            Discover => value(runtime::reachable_defaults()),
            RuntimeInfo => value(self.transport()?.typed_runtime_info()?),
            Accounts => value(self.transport()?.typed_accounts()?),
            RefreshChats => {
                let page = self.transport()?.typed_chats(None)?;
                self.cache.replace_chats(page.items.clone());
                value(page)
            }
            ChatDetails { chat } => Ok(self.transport()?.chat_details(&chat)?),
            RefreshMessages { chat } => {
                let page = self.transport()?.typed_messages(&chat,None)?;
                self.cache.replace_messages(&chat,page.items.clone());
                value(page)
            }
            OlderChats { cursor } => value(self.transport()?.typed_chats(Some((&cursor,Direction::Before)))?),
            OlderMessages { chat, cursor } => value(self.transport()?.typed_messages(&chat,Some((&cursor,Direction::Before)))?),
            CachedChats => value(self.cache.chats()),
            CachedMessages { chat } => value(self.cache.messages(&chat)),
            SearchChats { query } => Ok(self.transport()?.search_chats(&query)?),
            SearchMessages { query } => Ok(self.transport()?.search_messages(&query)?),
            SearchContacts { account,query } => Ok(self.transport()?.search_contacts(&account,&query)?),
            ListContacts { account,cursor,query,limit } => value(self.transport()?.list_contacts(&account,cursor.as_deref().map(|s|(s,Direction::Before)),query.as_deref(),limit)?),
            UnifiedSearch { query } => Ok(self.transport()?.unified_search(&query)?),
            SendText { chat,text,reply_to } => {
                let result=self.transport()?.send_text(&chat,&text,reply_to.as_deref())?;
                self.cache.invalidate_chat(&chat); Ok(result)
            }
            EditText { chat,message,text } => {
                let result=self.transport()?.edit_text(&chat,&message,&text)?;
                self.cache.invalidate_chat(&chat); Ok(result)
            }
            Archive { chat,archived } => { self.transport()?.archive_chat(&chat,archived)?; self.cache.clear(); Ok(Value::Null) }
            React { chat,message,key,transaction } => {
                let result=self.transport()?.add_reaction(&chat,&message,&key,transaction.as_deref())?;
                self.cache.invalidate_chat(&chat); Ok(result)
            }
            RemoveReaction { chat,message,key } => {
                self.transport()?.remove_reaction(&chat,&message,&key)?;
                self.cache.invalidate_chat(&chat); Ok(Value::Null)
            }
            SetReminder { chat,at_ms,dismiss_on_incoming } => { self.transport()?.set_reminder(&chat,at_ms,dismiss_on_incoming)?; Ok(Value::Null) }
            ClearReminder { chat } => { self.transport()?.clear_reminder(&chat)?; Ok(Value::Null) }
            CreateChat { account,group,participants,title,first_message } => value(self.transport()?.create_chat(&account,if group {ChatKind::Group} else {ChatKind::Single},&participants,title.as_deref(),first_message.as_deref())?),
            StartChat { account,candidate,allow_invite } => value(self.transport()?.start_chat(&account,&candidate,allow_invite)?),
            UploadBase64 { content,file_name,mime_type } => value(self.transport()?.upload_base64(&content,file_name.as_deref(),mime_type.as_deref())?),
            SendAttachment { chat,attachment,text,reply_to } => {
                let result=self.transport()?.send_attachment(&chat,&attachment,text.as_deref(),reply_to.as_deref())?;
                self.cache.invalidate_chat(&chat); Ok(result)
            }
            DownloadAsset { url } => value(self.transport()?.download_asset(&url)?),
        }
    }
}
pub fn reply(session: &mut Session, request: &[u8]) -> Value {
    let Ok(action) = serde_json::from_slice::<Action>(request) else {
        return json!({"version":1,"ok":false,"error":"invalid_request"});
    };
    match session.execute(action) {
        Ok(data) => json!({"version":1,"ok":true,"data":data}),
        Err(error) => json!({"version":1,"ok":false,"error":error.code()}),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disconnected_and_invalid_requests_are_safe() {
        let mut session=Session::default();
        assert_eq!(reply(&mut session,br#"{"action":"accounts"}"#)["error"],"not_connected");
        assert_eq!(reply(&mut session,br#"{"action":"wrong","token":"private"}"#)["error"],"invalid_request");
        assert_eq!(reply(&mut session,br#"{"action":"disconnect"}"#)["ok"],true);
    }
}
