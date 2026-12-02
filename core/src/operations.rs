//! Typed reads and documented write operations. No automatic write retries.
use crate::{api::{Operation, RequestTarget}, models::*, transport::{LocalTransport, TransportError}};
use serde_json::{json, Value};

fn page(mut target: RequestTarget, cursor: Option<(&str, Direction)>) -> Result<RequestTarget, TransportError> {
    if let Some((cursor, direction)) = cursor {
        target = target.with_query("cursor", cursor)?.with_query("direction", direction.as_str())?;
    }
    Ok(target)
}
fn nonempty(value: &str) -> Result<(), TransportError> {
    if value.is_empty() { Err(TransportError::InvalidRequest) } else { Ok(()) }
}
impl LocalTransport {
    pub fn typed_accounts(&self) -> Result<Vec<Account>, TransportError> {
        self.json(&Operation::Accounts.target()?, None)
    }
    pub fn typed_chats(&self, cursor: Option<(&str, Direction)>) -> Result<ChatPage, TransportError> {
        self.json(&page(Operation::Chats.target()?, cursor)?, None)
    }
    pub fn typed_messages(&self, chat: &str, cursor: Option<(&str, Direction)>) -> Result<MessagePage, TransportError> {
        self.json(&page(Operation::Messages(chat).target()?, cursor)?, None)
    }
    pub fn chat_details(&self, chat: &str) -> Result<Value, TransportError> {
        self.json(&Operation::Chat(chat).target()?, None)
    }
    pub fn search_chats(&self, query: &str) -> Result<Value, TransportError> {
        nonempty(query)?;
        self.json(&Operation::SearchChats.target()?.with_query("query", query)?, None)
    }
    pub fn search_messages(&self, query: &str) -> Result<Value, TransportError> {
        nonempty(query)?;
        self.json(&Operation::SearchMessages.target()?.with_query("query", query)?, None)
    }
    pub fn search_contacts(&self, account: &str, query: &str) -> Result<Value, TransportError> {
        nonempty(query)?;
        self.json(&Operation::SearchContacts(account).target()?.with_query("query", query)?, None)
    }
    pub fn edit_text(&self, chat: &str, message: &str, text: &str) -> Result<Value, TransportError> {
        nonempty(text)?;
        self.json(&Operation::EditMessage(chat, message).target()?, Some(&json!({"text": text})))
    }
    pub fn archive_chat(&self, chat: &str, archived: bool) -> Result<(), TransportError> {
        let body = serde_json::to_vec(&json!({"archived": archived})).map_err(|_| TransportError::InvalidJson)?;
        self.execute(&Operation::ArchiveChat(chat).target()?, Some(&body))?;
        Ok(())
    }
    pub fn add_reaction(&self, chat: &str, message: &str, key: &str, transaction: Option<&str>) -> Result<Value, TransportError> {
        nonempty(key)?;
        let mut body = json!({"reactionKey": key});
        if let Some(id) = transaction { body["transactionID"] = json!(id); }
        self.json(&Operation::AddReaction(chat, message).target()?, Some(&body))
    }
    pub fn remove_reaction(&self, chat: &str, message: &str, key: &str) -> Result<(), TransportError> {
        nonempty(key)?;
        self.execute(&Operation::RemoveReaction(chat, message).target()?.with_query("reactionKey", key)?, None)?;
        Ok(())
    }
    pub fn set_reminder(&self, chat: &str, at_ms: u64, dismiss_on_incoming: bool) -> Result<(), TransportError> {
        let body = serde_json::to_vec(&json!({"reminder": {"remindAtMs": at_ms, "dismissOnIncomingMessage": dismiss_on_incoming}})).map_err(|_| TransportError::InvalidJson)?;
        self.execute(&Operation::SetReminder(chat).target()?, Some(&body))?;
        Ok(())
    }
    pub fn clear_reminder(&self, chat: &str) -> Result<(), TransportError> {
        self.execute(&Operation::ClearReminder(chat).target()?, None)?;
        Ok(())
    }
}

impl LocalTransport {
    pub fn list_contacts(&self, account: &str, cursor: Option<(&str, Direction)>, query: Option<&str>, limit: u16) -> Result<ContactPage, TransportError> {
        if !(1..=200).contains(&limit) { return Err(TransportError::InvalidRequest); }
        let mut target = page(Operation::ListContacts(account).target()?, cursor)?
            .with_query("limit", &limit.to_string())?;
        if let Some(q) = query { nonempty(q)?; target = target.with_query("query", q)?; }
        self.json(&target, None)
    }

    pub fn create_chat(&self, account: &str, kind: ChatKind, participants: &[String], title: Option<&str>, first_message: Option<&str>) -> Result<CreatedChat, TransportError> {
        nonempty(account)?;
        if participants.is_empty() || participants.iter().any(|id| id.is_empty())
            || (kind == ChatKind::Single && participants.len() != 1) {
            return Err(TransportError::InvalidRequest);
        }
        let mut body = json!({"accountID": account, "mode": "create", "type": match kind { ChatKind::Single => "single", ChatKind::Group => "group" }, "participantIDs": participants});
        if let Some(title) = title { body["title"] = json!(title); }
        if let Some(text) = first_message { body["messageText"] = json!(text); }
        self.json(&Operation::CreateChat.target()?, Some(&body))
    }

    pub fn start_chat(&self, account: &str, candidate: &ContactCandidate, allow_invite: bool) -> Result<CreatedChat, TransportError> {
        nonempty(account)?;
        if [&candidate.id, &candidate.username, &candidate.phone_number, &candidate.email].iter().all(|v| v.as_deref().map_or(true, str::is_empty)) {
            return Err(TransportError::InvalidRequest);
        }
        self.json(&Operation::CreateChat.target()?, Some(&json!({"accountID": account, "mode": "start", "user": candidate, "allowInvite": allow_invite})))
    }

    /// Base64 input is bounded by the transport's request cap; large files need a future streaming implementation.
    pub fn upload_base64(&self, content: &str, file_name: Option<&str>, mime_type: Option<&str>) -> Result<UploadedAsset, TransportError> {
        nonempty(content)?;
        if content.len() > 8 * 1024 * 1024 { return Err(TransportError::RequestTooLarge); }
        let mut body = json!({"content": content});
        if let Some(name) = file_name { body["fileName"] = json!(name); }
        if let Some(mime) = mime_type { body["mimeType"] = json!(mime); }
        self.json(&Operation::UploadAssetBase64.target()?, Some(&body))
    }

    pub fn send_attachment(&self, chat: &str, attachment: &AttachmentInput, text: Option<&str>, reply_to: Option<&str>) -> Result<Value, TransportError> {
        nonempty(&attachment.upload_id)?;
        let mut body = json!({"attachment": attachment});
        if let Some(text) = text { body["text"] = json!(text); }
        if let Some(id) = reply_to { body["replyToMessageID"] = json!(id); }
        self.json(&Operation::SendMessage(chat).target()?, Some(&body))
    }

    pub fn download_asset(&self, url: &str) -> Result<DownloadedAsset, TransportError> {
        if !url.starts_with("mxc://") && !url.starts_with("localmxc://") { return Err(TransportError::InvalidRequest); }
        self.json(&Operation::DownloadAsset.target()?, Some(&json!({"url": url})))
    }

    /// Restrict serving to Matrix media identifiers; arbitrary file:// paths are not accepted.
    pub fn serve_asset(&self, url: &str) -> Result<Vec<u8>, TransportError> {
        if !url.starts_with("mxc://") && !url.starts_with("localmxc://") { return Err(TransportError::InvalidRequest); }
        self.execute(&Operation::ServeAsset.target()?.with_query("url", url)?, None)
    }

    pub fn unified_search(&self, query: &str) -> Result<Value, TransportError> {
        nonempty(query)?;
        self.json(&Operation::Search.target()?.with_query("query", query)?, None)
    }

    pub fn runtime_info(&self) -> Result<Value, TransportError> {
        self.json(&Operation::Info.target()?, None)
    }
}
