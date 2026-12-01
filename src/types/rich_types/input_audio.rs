use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDInputAudio;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputAudio {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "InputFile::_is_default")]
    audio: InputFile,
    #[serde(default)]
    album_cover_thumbnail: InputThumbnail,
    #[serde(default)]
    duration: i32,
    #[serde(default)]
    title: String,
    #[serde(default)]
    performer: String,
}

impl RObject for InputAudio {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInputAudio for InputAudio {}

impl InputAudio {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputAudioBuilder {
        let mut inner = InputAudio::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputAudioBuilder { inner }
    }
    pub fn audio(&self) -> &InputFile { &self.audio }
    pub fn album_cover_thumbnail(&self) -> &InputThumbnail { &self.album_cover_thumbnail }
    pub fn duration(&self) -> i32 { self.duration }
    pub fn title(&self) -> &str { &self.title }
    pub fn performer(&self) -> &str { &self.performer }
}

#[doc(hidden)]
pub struct InputAudioBuilder { inner: InputAudio }
#[deprecated]
pub type RTDInputAudioBuilder = InputAudioBuilder;

impl InputAudioBuilder {
    pub fn build(&self) -> InputAudio { self.inner.clone() }
    pub fn audio<T: AsRef<InputFile>>(&mut self, audio: T) -> &mut Self { self.inner.audio = audio.as_ref().clone(); self }
    pub fn album_cover_thumbnail<T: AsRef<InputThumbnail>>(&mut self, t: T) -> &mut Self { self.inner.album_cover_thumbnail = t.as_ref().clone(); self }
    pub fn duration(&mut self, duration: i32) -> &mut Self { self.inner.duration = duration; self }
    pub fn title(&mut self, title: &str) -> &mut Self { self.inner.title = title.to_string(); self }
    pub fn performer(&mut self, performer: &str) -> &mut Self { self.inner.performer = performer.to_string(); self }
}

impl AsRef<InputAudio> for InputAudio { fn as_ref(&self) -> &InputAudio { self } }
impl AsRef<InputAudio> for InputAudioBuilder { fn as_ref(&self) -> &InputAudio { &self.inner } }
