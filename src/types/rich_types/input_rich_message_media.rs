use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDInputRichMessageMedia;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputRichMessageMedia {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    id: String,
    #[serde(skip_serializing_if = "InputMessageContent::_is_default")]
    media: InputMessageContent,
}

impl RObject for InputRichMessageMedia {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInputRichMessageMedia for InputRichMessageMedia {}

impl InputRichMessageMedia {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> InputRichMessageMediaBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputRichMessageMediaBuilder { inner }
    }
    pub fn id(&self) -> &String { &self.id }
    pub fn media(&self) -> &InputMessageContent { &self.media }
}

#[doc(hidden)]
pub struct InputRichMessageMediaBuilder { inner: InputRichMessageMedia }

#[deprecated]
pub type RTDInputRichMessageMediaBuilder = InputRichMessageMediaBuilder;

impl InputRichMessageMediaBuilder {
    pub fn build(&self) -> InputRichMessageMedia { self.inner.clone() }
    pub fn id<T: AsRef<str>>(&mut self, v: T) -> &mut Self {
        self.inner.id = v.as_ref().to_string(); self
    }
    pub fn media<T: AsRef<InputMessageContent>>(&mut self, v: T) -> &mut Self {
        self.inner.media = v.as_ref().clone(); self
    }
}

impl AsRef<InputRichMessageMedia> for InputRichMessageMedia { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputRichMessageMedia> for InputRichMessageMediaBuilder { fn as_ref(&self) -> &InputRichMessageMedia { &self.inner } }
