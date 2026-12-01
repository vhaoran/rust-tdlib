use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDRichMessageSource;
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "@type")]
pub enum RichMessageSource {
    #[doc(hidden)]
    _Default,
    /// A rich message defined by blocks
    #[serde(rename = "richMessageSourceBlocks")]
    Blocks(RichMessageSourceBlocks),
    /// A Markdown-formatted rich message; for bots only
    #[serde(rename = "richMessageSourceMarkdown")]
    Markdown(RichMessageSourceMarkdown),
    /// An HTML-formatted rich message; for bots only
    #[serde(rename = "richMessageSourceHtml")]
    Html(RichMessageSourceHtml),
}

impl Default for RichMessageSource {
    fn default() -> Self { RichMessageSource::_Default }
}

impl RichMessageSource {
    pub fn _is_default(&self) -> bool {
        matches!(self, RichMessageSource::_Default)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichMessageSourceBlocks {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    blocks: Vec<InputPageBlock>,
}

impl RObject for RichMessageSourceBlocks {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDRichMessageSource for RichMessageSourceBlocks {}

impl RichMessageSourceBlocks {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> RichMessageSourceBlocksBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichMessageSourceBlocksBuilder { inner }
    }
    pub fn blocks(&self) -> &Vec<InputPageBlock> { &self.blocks }
}
#[doc(hidden)]
pub struct RichMessageSourceBlocksBuilder { inner: RichMessageSourceBlocks }
#[deprecated] pub type RTDRichMessageSourceBlocksBuilder = RichMessageSourceBlocksBuilder;
impl RichMessageSourceBlocksBuilder {
    pub fn build(&self) -> RichMessageSourceBlocks { self.inner.clone() }
    pub fn blocks(&mut self, v: Vec<InputPageBlock>) -> &mut Self { self.inner.blocks = v; self }
}
impl AsRef<RichMessageSourceBlocks> for RichMessageSourceBlocks { fn as_ref(&self) -> &Self { self } }
impl AsRef<RichMessageSourceBlocks> for RichMessageSourceBlocksBuilder { fn as_ref(&self) -> &RichMessageSourceBlocks { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichMessageSourceMarkdown {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    text: String,
    #[serde(default)]
    media: Vec<InputRichMessageMedia>,
}

impl RObject for RichMessageSourceMarkdown {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDRichMessageSource for RichMessageSourceMarkdown {}

impl RichMessageSourceMarkdown {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> RichMessageSourceMarkdownBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichMessageSourceMarkdownBuilder { inner }
    }
    pub fn text(&self) -> &String { &self.text }
    pub fn media(&self) -> &Vec<InputRichMessageMedia> { &self.media }
}
#[doc(hidden)]
pub struct RichMessageSourceMarkdownBuilder { inner: RichMessageSourceMarkdown }
#[deprecated] pub type RTDRichMessageSourceMarkdownBuilder = RichMessageSourceMarkdownBuilder;
impl RichMessageSourceMarkdownBuilder {
    pub fn build(&self) -> RichMessageSourceMarkdown { self.inner.clone() }
    pub fn text<T: AsRef<str>>(&mut self, v: T) -> &mut Self { self.inner.text = v.as_ref().to_string(); self }
    pub fn media(&mut self, v: Vec<InputRichMessageMedia>) -> &mut Self { self.inner.media = v; self }
}
impl AsRef<RichMessageSourceMarkdown> for RichMessageSourceMarkdown { fn as_ref(&self) -> &Self { self } }
impl AsRef<RichMessageSourceMarkdown> for RichMessageSourceMarkdownBuilder { fn as_ref(&self) -> &RichMessageSourceMarkdown { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichMessageSourceHtml {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    text: String,
    #[serde(default)]
    media: Vec<InputRichMessageMedia>,
}

impl RObject for RichMessageSourceHtml {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDRichMessageSource for RichMessageSourceHtml {}

impl RichMessageSourceHtml {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> RichMessageSourceHtmlBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichMessageSourceHtmlBuilder { inner }
    }
    pub fn text(&self) -> &String { &self.text }
    pub fn media(&self) -> &Vec<InputRichMessageMedia> { &self.media }
}
#[doc(hidden)]
pub struct RichMessageSourceHtmlBuilder { inner: RichMessageSourceHtml }
#[deprecated] pub type RTDRichMessageSourceHtmlBuilder = RichMessageSourceHtmlBuilder;
impl RichMessageSourceHtmlBuilder {
    pub fn build(&self) -> RichMessageSourceHtml { self.inner.clone() }
    pub fn text<T: AsRef<str>>(&mut self, v: T) -> &mut Self { self.inner.text = v.as_ref().to_string(); self }
    pub fn media(&mut self, v: Vec<InputRichMessageMedia>) -> &mut Self { self.inner.media = v; self }
}
impl AsRef<RichMessageSourceHtml> for RichMessageSourceHtml { fn as_ref(&self) -> &Self { self } }
impl AsRef<RichMessageSourceHtml> for RichMessageSourceHtmlBuilder { fn as_ref(&self) -> &RichMessageSourceHtml { &self.inner } }