use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDRichMessage;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichMessage {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    blocks: Vec<PageBlock>,
    #[serde(default)]
    is_rtl: bool,
    #[serde(default)]
    is_full: bool,
}

impl RObject for RichMessage {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDRichMessage for RichMessage {}

impl RichMessage {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichMessageBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichMessageBuilder { inner }
    }
    pub fn blocks(&self) -> &Vec<PageBlock> { &self.blocks }
    pub fn is_rtl(&self) -> bool { self.is_rtl }
    pub fn is_full(&self) -> bool { self.is_full }
}

#[doc(hidden)]
pub struct RichMessageBuilder { inner: RichMessage }

#[deprecated]
pub type RTDRichMessageBuilder = RichMessageBuilder;

impl RichMessageBuilder {
    pub fn build(&self) -> RichMessage { self.inner.clone() }
    pub fn blocks(&mut self, v: Vec<PageBlock>) -> &mut Self { self.inner.blocks = v; self }
    pub fn is_rtl(&mut self, v: bool) -> &mut Self { self.inner.is_rtl = v; self }
    pub fn is_full(&mut self, v: bool) -> &mut Self { self.inner.is_full = v; self }
}

impl AsRef<RichMessage> for RichMessage { fn as_ref(&self) -> &Self { self } }
impl AsRef<RichMessage> for RichMessageBuilder { fn as_ref(&self) -> &RichMessage { &self.inner } }
