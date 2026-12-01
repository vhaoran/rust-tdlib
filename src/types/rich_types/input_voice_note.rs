use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDInputVoiceNote;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputVoiceNote {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "InputFile::_is_default")]
    voice_note: InputFile,
    #[serde(default)]
    thumbnail: InputThumbnail,
    #[serde(default)]
    duration: i32,
    #[serde(default)]
    waveform: String,
}

impl RObject for InputVoiceNote {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInputVoiceNote for InputVoiceNote {}

impl InputVoiceNote {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputVoiceNoteBuilder {
        let mut inner = InputVoiceNote::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputVoiceNoteBuilder { inner }
    }
    pub fn voice_note(&self) -> &InputFile { &self.voice_note }
    pub fn thumbnail(&self) -> &InputThumbnail { &self.thumbnail }
    pub fn duration(&self) -> i32 { self.duration }
    pub fn waveform(&self) -> &str { &self.waveform }
}

#[doc(hidden)]
pub struct InputVoiceNoteBuilder { inner: InputVoiceNote }
#[deprecated]
pub type RTDInputVoiceNoteBuilder = InputVoiceNoteBuilder;

impl InputVoiceNoteBuilder {
    pub fn build(&self) -> InputVoiceNote { self.inner.clone() }
    pub fn voice_note<T: AsRef<InputFile>>(&mut self, voice_note: T) -> &mut Self { self.inner.voice_note = voice_note.as_ref().clone(); self }
    pub fn thumbnail<T: AsRef<InputThumbnail>>(&mut self, thumbnail: T) -> &mut Self { self.inner.thumbnail = thumbnail.as_ref().clone(); self }
    pub fn duration(&mut self, duration: i32) -> &mut Self { self.inner.duration = duration; self }
    pub fn waveform(&mut self, waveform: &str) -> &mut Self { self.inner.waveform = waveform.to_string(); self }
}

impl AsRef<InputVoiceNote> for InputVoiceNote { fn as_ref(&self) -> &InputVoiceNote { self } }
impl AsRef<InputVoiceNote> for InputVoiceNoteBuilder { fn as_ref(&self) -> &InputVoiceNote { &self.inner } }
