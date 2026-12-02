//! Wire models for the published desktop API. Private fields are not Debug-printed.
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub username: Option<String>,
    pub phone_number: Option<String>,
    pub email: Option<String>,
    pub full_name: Option<String>,
    #[serde(rename = "imgURL")]
    pub img_url: Option<String>,
    pub cannot_message: Option<bool>,
    pub is_self: Option<bool>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Account {
    #[serde(rename = "accountID")]
    pub account_id: String,
    pub user: User,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Participants {
    pub items: Vec<User>,
    pub has_more: bool,
    pub total: u64,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Chat {
    pub id: String,
    #[serde(rename = "localChatID")]
    pub local_chat_id: Option<String>,
    #[serde(rename = "accountID")]
    pub account_id: String,
    pub title: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub participants: Participants,
    pub last_activity: Option<String>,
    pub unread_count: u64,
    pub last_read_message_sort_key: Option<String>,
    pub is_archived: Option<bool>,
    pub is_muted: Option<bool>,
    pub is_pinned: Option<bool>,
    pub preview: Option<Message>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: String,
    #[serde(rename = "chatID")]
    pub chat_id: String,
    #[serde(rename = "accountID")]
    pub account_id: String,
    #[serde(rename = "senderID")]
    pub sender_id: String,
    pub sender_name: Option<String>,
    pub timestamp: String,
    pub sort_key: String,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub text: Option<String>,
    pub is_sender: Option<bool>,
    pub is_unread: Option<bool>,
    #[serde(rename = "linkedMessageID")]
    pub linked_message_id: Option<String>,
    pub attachments: Option<Vec<Attachment>>,
    pub reactions: Option<Vec<Reaction>>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Dimensions {
    pub width: Option<f64>,
    pub height: Option<f64>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub id: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "srcURL")]
    pub src_url: Option<String>,
    pub mime_type: Option<String>,
    pub file_name: Option<String>,
    pub file_size: Option<f64>,
    pub is_gif: Option<bool>,
    pub is_sticker: Option<bool>,
    pub is_voice_note: Option<bool>,
    pub duration: Option<f64>,
    pub poster_img: Option<String>,
    pub size: Option<Dimensions>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Reaction {
    pub id: String,
    pub reaction_key: String,
    #[serde(rename = "participantID")]
    pub participant_id: String,
    #[serde(rename = "imgURL")]
    pub img_url: Option<String>,
    pub emoji: Option<bool>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatPage {
    pub items: Vec<Chat>,
    pub has_more: bool,
    pub oldest_cursor: Option<String>,
    pub newest_cursor: Option<String>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MessagePage {
    pub items: Vec<Message>,
    pub has_more: bool,
}
#[derive(Clone, Copy)]
pub enum Direction { Before, After }
impl Direction {
    pub fn as_str(self) -> &'static str {
        match self { Self::Before => "before", Self::After => "after" }
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ContactPage {
    pub items: Vec<User>,
    pub has_more: bool,
    pub oldest_cursor: Option<String>,
    pub newest_cursor: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct CreatedChat {
    #[serde(rename = "chatID")]
    pub chat_id: String,
    pub status: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UploadedAsset {
    #[serde(rename = "uploadID")]
    pub upload_id: Option<String>,
    #[serde(rename = "srcURL")]
    pub src_url: Option<String>,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub file_size: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub duration: Option<f64>,
    pub error: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct DownloadedAsset {
    #[serde(rename = "srcURL")]
    pub src_url: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum AttachmentKind { Gif, VoiceNote, Sticker }

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentInput {
    #[serde(rename = "uploadID")]
    pub upload_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<AttachmentDimensions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<AttachmentKind>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct AttachmentDimensions { pub width: f64, pub height: f64 }

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChatKind { Single, Group }

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ContactCandidate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
}
