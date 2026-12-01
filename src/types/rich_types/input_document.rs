use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDInputDocument;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputDocument {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "InputFile::_is_default")]
    document: InputFile,
    #[serde(default)]
    thumbnail: InputThumbnail,
}

impl RObject for InputDocument {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInputDocument for InputDocument {}

impl InputDocument {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputDocumentBuilder {
        let mut inner = InputDocument::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputDocumentBuilder { inner }
    }
    pub fn document(&self) -> &InputFile { &self.document }
    pub fn thumbnail(&self) -> &InputThumbnail { &self.thumbnail }
}

#[doc(hidden)]
pub struct InputDocumentBuilder { inner: InputDocument }
#[deprecated]
pub type RTDInputDocumentBuilder = InputDocumentBuilder;

impl InputDocumentBuilder {
    pub fn build(&self) -> InputDocument { self.inner.clone() }
    pub fn document<T: AsRef<InputFile>>(&mut self, document: T) -> &mut Self { self.inner.document = document.as_ref().clone(); self }
    pub fn thumbnail<T: AsRef<InputThumbnail>>(&mut self, thumbnail: T) -> &mut Self { self.inner.thumbnail = thumbnail.as_ref().clone(); self }
}

impl AsRef<InputDocument> for InputDocument { fn as_ref(&self) -> &InputDocument { self } }
impl AsRef<InputDocument> for InputDocumentBuilder { fn as_ref(&self) -> &InputDocument { &self.inner } }
