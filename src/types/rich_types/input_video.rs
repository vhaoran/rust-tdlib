use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDInputVideo;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputVideo {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "InputFile::_is_default")]
    video: InputFile,
    #[serde(default)]
    thumbnail: InputThumbnail,
    #[serde(default)]
    duration: i32,
    #[serde(default)]
    width: i32,
    #[serde(default)]
    height: i32,
    #[serde(default)]
    supports_streaming: bool,
    #[serde(default)]
    alternative_videos: Vec<InputFile>,
}

impl RObject for InputVideo {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInputVideo for InputVideo {}

impl InputVideo {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputVideoBuilder {
        let mut inner = InputVideo::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputVideoBuilder { inner }
    }
    pub fn video(&self) -> &InputFile { &self.video }
    pub fn thumbnail(&self) -> &InputThumbnail { &self.thumbnail }
    pub fn duration(&self) -> i32 { self.duration }
    pub fn width(&self) -> i32 { self.width }
    pub fn height(&self) -> i32 { self.height }
    pub fn supports_streaming(&self) -> bool { self.supports_streaming }
    pub fn alternative_videos(&self) -> &Vec<InputFile> { &self.alternative_videos }
}

#[doc(hidden)]
pub struct InputVideoBuilder { inner: InputVideo }
#[deprecated]
pub type RTDInputVideoBuilder = InputVideoBuilder;

impl InputVideoBuilder {
    pub fn build(&self) -> InputVideo { self.inner.clone() }
    pub fn video<T: AsRef<InputFile>>(&mut self, video: T) -> &mut Self { self.inner.video = video.as_ref().clone(); self }
    pub fn thumbnail<T: AsRef<InputThumbnail>>(&mut self, thumbnail: T) -> &mut Self { self.inner.thumbnail = thumbnail.as_ref().clone(); self }
    pub fn duration(&mut self, duration: i32) -> &mut Self { self.inner.duration = duration; self }
    pub fn width(&mut self, width: i32) -> &mut Self { self.inner.width = width; self }
    pub fn height(&mut self, height: i32) -> &mut Self { self.inner.height = height; self }
    pub fn supports_streaming(&mut self, supports_streaming: bool) -> &mut Self { self.inner.supports_streaming = supports_streaming; self }
    pub fn alternative_videos(&mut self, alternative_videos: Vec<InputFile>) -> &mut Self { self.inner.alternative_videos = alternative_videos; self }
}

impl AsRef<InputVideo> for InputVideo { fn as_ref(&self) -> &InputVideo { self } }
impl AsRef<InputVideo> for InputVideoBuilder { fn as_ref(&self) -> &InputVideo { &self.inner } }