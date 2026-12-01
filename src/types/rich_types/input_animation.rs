use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDInputAnimation;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputAnimation {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "InputFile::_is_default")]
    animation: InputFile,
    #[serde(default)]
    thumbnail: InputThumbnail,
    #[serde(default)]
    added_sticker_file_ids: Vec<i32>,
    #[serde(default)]
    duration: i32,
    #[serde(default)]
    width: i32,
    #[serde(default)]
    height: i32,
}

impl RObject for InputAnimation {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDInputAnimation for InputAnimation {}

impl InputAnimation {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> InputAnimationBuilder {
        let mut inner = InputAnimation::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputAnimationBuilder { inner }
    }
    pub fn animation(&self) -> &InputFile { &self.animation }
    pub fn thumbnail(&self) -> &InputThumbnail { &self.thumbnail }
    pub fn added_sticker_file_ids(&self) -> &Vec<i32> { &self.added_sticker_file_ids }
    pub fn duration(&self) -> i32 { self.duration }
    pub fn width(&self) -> i32 { self.width }
    pub fn height(&self) -> i32 { self.height }
}

#[doc(hidden)]
pub struct InputAnimationBuilder { inner: InputAnimation }

#[deprecated]
pub type RTDInputAnimationBuilder = InputAnimationBuilder;

impl InputAnimationBuilder {
    pub fn build(&self) -> InputAnimation { self.inner.clone() }
    pub fn animation<T: AsRef<InputFile>>(&mut self, animation: T) -> &mut Self {
        self.inner.animation = animation.as_ref().clone();
        self
    }
    pub fn thumbnail<T: AsRef<InputThumbnail>>(&mut self, thumbnail: T) -> &mut Self {
        self.inner.thumbnail = thumbnail.as_ref().clone();
        self
    }
    pub fn added_sticker_file_ids(&mut self, added_sticker_file_ids: Vec<i32>) -> &mut Self {
        self.inner.added_sticker_file_ids = added_sticker_file_ids;
        self
    }
    pub fn duration(&mut self, duration: i32) -> &mut Self {
        self.inner.duration = duration;
        self
    }
    pub fn width(&mut self, width: i32) -> &mut Self {
        self.inner.width = width;
        self
    }
    pub fn height(&mut self, height: i32) -> &mut Self {
        self.inner.height = height;
        self
    }
}

impl AsRef<InputAnimation> for InputAnimation { fn as_ref(&self) -> &InputAnimation { self } }
impl AsRef<InputAnimation> for InputAnimationBuilder { fn as_ref(&self) -> &InputAnimation { &self.inner } }
