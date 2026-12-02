//! Bounded, session-only cache. No messages or credentials persisted to disk.
use crate::models::{Chat, Message};
use std::collections::{HashMap, HashSet, VecDeque};
const MAX_CHATS: usize = 500;
const MAX_OPEN_CHATS: usize = 8;
const MAX_MESSAGES: usize = 200;
const MAX_CHAT_BYTES: usize = 4 * 1024 * 1024;
const MAX_MESSAGE_BYTES: usize = 2 * 1024 * 1024;
#[derive(Default)]
pub struct SessionCache {
    chats: Vec<Chat>,
    messages: HashMap<String, Vec<Message>>,
    recency: VecDeque<String>,
}
fn bounded<T: serde::Serialize>(items: impl IntoIterator<Item=T>, count: usize, bytes: usize) -> Vec<T> {
    let mut remaining = bytes;
    let mut out = Vec::new();
    for item in items {
        if out.len() >= count { break; }
        let Ok(encoded) = serde_json::to_vec(&item) else { continue; };
        if encoded.len() > remaining { break; }
        remaining -= encoded.len();
        out.push(item);
    }
    out
}
impl SessionCache {
    pub fn chats(&self) -> &[Chat] { &self.chats }
    pub fn messages(&self, chat: &str) -> &[Message] {
        self.messages.get(chat).map(Vec::as_slice).unwrap_or(&[])
    }
    pub fn replace_chats(&mut self, items: Vec<Chat>) {
        let mut seen = HashSet::new();
        self.chats = bounded(items.into_iter().filter(|c| seen.insert(c.id.clone())), MAX_CHATS, MAX_CHAT_BYTES);
    }
    pub fn replace_messages(&mut self, chat: &str, items: Vec<Message>) {
        let mut seen = HashSet::new();
        let items = bounded(items.into_iter().filter(|m| m.chat_id == chat && seen.insert(m.id.clone())), MAX_MESSAGES, MAX_MESSAGE_BYTES);
        self.recency.retain(|id| id != chat);
        self.recency.push_back(chat.to_owned());
        self.messages.insert(chat.to_owned(), items);
        while self.recency.len() > MAX_OPEN_CHATS {
            if let Some(id) = self.recency.pop_front() { self.messages.remove(&id); }
        }
    }
    pub fn invalidate_chat(&mut self, chat: &str) {
        self.messages.remove(chat);
        self.recency.retain(|id| id != chat);
    }
    pub fn clear(&mut self) {
        self.chats.clear(); self.messages.clear(); self.recency.clear();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn msg(chat: &str, id: &str) -> Message {
        Message { id:id.into(), chat_id:chat.into(), account_id:"a".into(), sender_id:"u".into(),
            sender_name:None, timestamp:"2026-01-01T00:00:00Z".into(), sort_key:"opaque".into(),
            kind:None, text:Some("synthetic".into()), is_sender:None, is_unread:None,
            linked_message_id:None, attachments:None, reactions:None }
    }
    #[test]
    fn deduplicates_and_bounds() {
        let mut c = SessionCache::default();
        c.replace_messages("c",vec![msg("c","1"),msg("c","1"),msg("other","2")]);
        assert_eq!(c.messages("c").len(),1);
        c.replace_messages("c",(0..300).map(|i| msg("c",&i.to_string())).collect());
        assert_eq!(c.messages("c").len(),MAX_MESSAGES);
    }
    #[test]
    fn evicts_old_windows() {
        let mut c = SessionCache::default();
        for i in 0..=MAX_OPEN_CHATS {
            let id=i.to_string(); c.replace_messages(&id,vec![msg(&id,"m")]);
        }
        assert!(c.messages("0").is_empty());
        assert_eq!(c.messages("8").len(),1);
        c.clear(); assert!(c.messages("8").is_empty());
    }
}
