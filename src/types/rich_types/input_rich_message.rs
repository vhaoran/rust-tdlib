use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::{TDInputRichMessage, RichMessageSource};
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputRichMessage {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichMessageSource::_is_default")]
    source: RichMessageSource,
    #[serde(default)]
    is_rtl: bool,
    #[serde(default)]
    detect_automatic_blocks: bool,
}

impl RObject for InputRichMessage {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInputRichMessage for InputRichMessage {}

impl InputRichMessage {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> InputRichMessageBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputRichMessageBuilder { inner }
    }
    pub fn source(&self) -> &RichMessageSource { &self.source }
    pub fn is_rtl(&self) -> bool { self.is_rtl }
    pub fn detect_automatic_blocks(&self) -> bool { self.detect_automatic_blocks }
}

#[doc(hidden)]
pub struct InputRichMessageBuilder { inner: InputRichMessage }

#[deprecated]
pub type RTDInputRichMessageBuilder = InputRichMessageBuilder;

impl InputRichMessageBuilder {
    pub fn build(&self) -> InputRichMessage { self.inner.clone() }
    pub fn source<T: AsRef<RichMessageSource>>(&mut self, v: T) -> &mut Self {
        self.inner.source = v.as_ref().clone(); self
    }
    pub fn is_rtl(&mut self, v: bool) -> &mut Self { self.inner.is_rtl = v; self }
    pub fn detect_automatic_blocks(&mut self, v: bool) -> &mut Self { self.inner.detect_automatic_blocks = v; self }
}

impl AsRef<InputRichMessage> for InputRichMessage { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputRichMessage> for InputRichMessageBuilder { fn as_ref(&self) -> &InputRichMessage { &self.inner } }
