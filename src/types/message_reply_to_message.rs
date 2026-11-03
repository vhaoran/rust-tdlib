use crate::errors::Result;
use crate::types::*;
use uuid::Uuid;

/// Describes an MessageReplyToMessage
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MessageReplyToMessage {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// A two-letter ISO 3166-1 alpha-2 country code

    /// int53 	chat_id_
    /// The identifier of the chat to which the message belongs; may be 0 if the replied message is in unknown chat.
    #[serde(default)]
    chat_id: i64,
    /// int53 	message_id_
    /// The identifier of the message; may be 0 if the replied message is in unknown chat.
    message_id: i64,
    // todo
    // object_ptr< textQuote > 	quote_
    // Chosen quote from the replied message; may be null if none.
    //-------------------------------------
    /// int32 	checklist_task_id_
    /// Identifier of the checklist task in the original message that was replied; 0 if none.
    #[serde(default)]
    checklist_task_id: i32,
    //todo
    // object_ptr< MessageOrigin > 	origin_
    // Information about origin of the message if the message was from another chat or topic; may be null for messages from the same chat.
    //-------------------------------------
    // int32 	origin_send_date_
    // Point in time (Unix timestamp) when the message was sent if the message was from another chat or topic; 0 for messages from the same chat.
    #[serde(default)]
    origin_send_date: i32,
    //todo
    // object_ptr< MessageContent > 	content_
    // Media content of the message if the message was from another chat or topic; may be null for messages from the same chat and messages without media. Can be only one of the following types: messageAnimation, messageAudio, messageChecklist, messageContact, messageDice, messageDocument, messageGame, messageGiveaway, messageGiveawayWinners, messageInvoice, messageLocation, messagePaidMedia, messagePhoto, messagePoll, messageStakeDice, messageSticker, messageStory, messageText (for link preview), messageVenue, messageVideo, messageVideoNote, or messageVoiceNote.
    //-------------------------------------
}

impl RObject for MessageReplyToMessage {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl MessageReplyToMessage {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> MessageReplyToMessageBuilder {
        let mut inner = MessageReplyToMessage::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        MessageReplyToMessageBuilder { inner }
    }
    pub fn chat_id(&self) -> i64 { self.chat_id }
    pub fn message_id(&self) -> i64 { self.message_id }
    pub fn checklist_task_id(&self) -> i32 { self.checklist_task_id }
    pub fn origin_send_date(&self) -> i32 { self.origin_send_date }
}

#[doc(hidden)]
pub struct MessageReplyToMessageBuilder {
    inner: MessageReplyToMessage,
}

#[deprecated]
pub type RTDMessageReplyToMessageBuilder = MessageReplyToMessageBuilder;

impl MessageReplyToMessageBuilder {
    pub fn build(&self) -> MessageReplyToMessage {
        self.inner.clone()
    }

    pub fn chat_id(&mut self, chat_id: i64) -> &mut Self {
        self.inner.chat_id = chat_id;
        self
    }
    pub fn message_id(&mut self, message_id: i64) -> &mut Self {
        self.inner.message_id = message_id;
        self
    }
    pub fn checklist_task_id(&mut self, checklist_task_id: i32) -> &mut Self {
        self.inner.checklist_task_id = checklist_task_id;
        self
    }
    pub fn origin_send_date(&mut self, origin_send_date: i32) -> &mut Self {
        self.inner.origin_send_date = origin_send_date;
        self
    }
}

impl AsRef<MessageReplyToMessage> for MessageReplyToMessage {
    fn as_ref(&self) -> &MessageReplyToMessage {
        self
    }
}

impl AsRef<MessageReplyToMessage> for MessageReplyToMessageBuilder {
    fn as_ref(&self) -> &MessageReplyToMessage {
        &self.inner
    }
}
