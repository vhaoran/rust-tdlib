use crate::errors::Result;
use crate::types::*;
use crate::types::TDInputMessageContent;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputMessageRichMessage {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    message: InputRichMessage,
    #[serde(default)]
    clear_draft: bool,
}

impl RObject for InputMessageRichMessage {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInputMessageContent for InputMessageRichMessage {}

impl InputMessageRichMessage {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> InputMessageRichMessageBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputMessageRichMessageBuilder { inner }
    }
    pub fn message(&self) -> &InputRichMessage { &self.message }
    pub fn clear_draft(&self) -> bool { self.clear_draft }
}

#[doc(hidden)]
pub struct InputMessageRichMessageBuilder { inner: InputMessageRichMessage }

#[deprecated]
pub type RTDInputMessageRichMessageBuilder = InputMessageRichMessageBuilder;

impl InputMessageRichMessageBuilder {
    pub fn build(&self) -> InputMessageRichMessage { self.inner.clone() }
    pub fn message<T: AsRef<InputRichMessage>>(&mut self, v: T) -> &mut Self {
        self.inner.message = v.as_ref().clone(); self
    }
    pub fn clear_draft(&mut self, v: bool) -> &mut Self { self.inner.clear_draft = v; self }
}

impl AsRef<InputMessageRichMessage> for InputMessageRichMessage { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputMessageRichMessage> for InputMessageRichMessageBuilder { fn as_ref(&self) -> &InputMessageRichMessage { &self.inner } }