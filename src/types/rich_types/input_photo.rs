use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDInputPhoto;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPhoto {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "InputFile::_is_default")]
    photo: InputFile,
    #[serde(default)]
    thumbnail: InputThumbnail,
}

impl RObject for InputPhoto {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInputPhoto for InputPhoto {}

impl InputPhoto {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPhotoBuilder {
        let mut inner = InputPhoto::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPhotoBuilder { inner }
    }
    pub fn photo(&self) -> &InputFile { &self.photo }
    pub fn thumbnail(&self) -> &InputThumbnail { &self.thumbnail }
}

#[doc(hidden)]
pub struct InputPhotoBuilder { inner: InputPhoto }
#[deprecated]
pub type RTDInputPhotoBuilder = InputPhotoBuilder;

impl InputPhotoBuilder {
    pub fn build(&self) -> InputPhoto { self.inner.clone() }
    pub fn photo<T: AsRef<InputFile>>(&mut self, photo: T) -> &mut Self { self.inner.photo = photo.as_ref().clone(); self }
    pub fn thumbnail<T: AsRef<InputThumbnail>>(&mut self, thumbnail: T) -> &mut Self { self.inner.thumbnail = thumbnail.as_ref().clone(); self }
}

impl AsRef<InputPhoto> for InputPhoto { fn as_ref(&self) -> &InputPhoto { self } }
impl AsRef<InputPhoto> for InputPhotoBuilder { fn as_ref(&self) -> &InputPhoto { &self.inner } }
