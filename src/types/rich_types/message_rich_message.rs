use crate::errors::Result;
use crate::types::*;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MessageRichMessage {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    message: RichMessage,
}

impl RObject for MessageRichMessage {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDMessageContent for MessageRichMessage {}

impl MessageRichMessage {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> MessageRichMessageBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        MessageRichMessageBuilder { inner }
    }
    pub fn message(&self) -> &RichMessage { &self.message }
}

#[doc(hidden)]
pub struct MessageRichMessageBuilder { inner: MessageRichMessage }

#[deprecated]
pub type RTDMessageRichMessageBuilder = MessageRichMessageBuilder;

impl MessageRichMessageBuilder {
    pub fn build(&self) -> MessageRichMessage { self.inner.clone() }
    pub fn message<T: AsRef<RichMessage>>(&mut self, v: T) -> &mut Self {
        self.inner.message = v.as_ref().clone(); self
    }
}

impl AsRef<MessageRichMessage> for MessageRichMessage { fn as_ref(&self) -> &Self { self } }
impl AsRef<MessageRichMessage> for MessageRichMessageBuilder { fn as_ref(&self) -> &MessageRichMessage { &self.inner } }