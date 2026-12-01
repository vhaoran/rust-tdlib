use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDInputPageBlock;
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "@type")]
pub enum InputPageBlock {
    #[doc(hidden)]
    _Default,
    /// A section heading
    #[serde(rename = "inputPageBlockSectionHeading")]
    SectionHeading(InputPageBlockSectionHeading),
    /// A text paragraph
    #[serde(rename = "inputPageBlockParagraph")]
    Paragraph(InputPageBlockParagraph),
    /// A preformatted text paragraph
    #[serde(rename = "inputPageBlockPreformatted")]
    Preformatted(InputPageBlockPreformatted),
    /// The footer of the page
    #[serde(rename = "inputPageBlockFooter")]
    Footer(InputPageBlockFooter),
    /// A Thinking... placeholder; for pending rich messages only; for bots only
    #[serde(rename = "inputPageBlockThinking")]
    Thinking(InputPageBlockThinking),
    /// An empty block separating the page
    #[serde(rename = "inputPageBlockDivider")]
    Divider(InputPageBlockDivider),
    /// A mathematical expression
    #[serde(rename = "inputPageBlockMathematicalExpression")]
    MathematicalExpression(InputPageBlockMathematicalExpression),
    /// An invisible anchor
    #[serde(rename = "inputPageBlockAnchor")]
    Anchor(InputPageBlockAnchor),
    /// A list of data blocks
    #[serde(rename = "inputPageBlockList")]
    List(InputPageBlockList),
    /// A block quote
    #[serde(rename = "inputPageBlockBlockQuote")]
    BlockQuote(InputPageBlockBlockQuote),
    /// An expandable block quote
    #[serde(rename = "inputPageBlockExpandableBlockQuote")]
    ExpandableBlockQuote(InputPageBlockExpandableBlockQuote),
    /// A pull quote
    #[serde(rename = "inputPageBlockPullQuote")]
    PullQuote(InputPageBlockPullQuote),
    /// A table
    #[serde(rename = "inputPageBlockTable")]
    Table(InputPageBlockTable),
    /// A collapsible block
    #[serde(rename = "inputPageBlockDetails")]
    Details(InputPageBlockDetails),
    /// An animation
    #[serde(rename = "inputPageBlockAnimation")]
    Animation(InputPageBlockAnimation),
    /// An audio file
    #[serde(rename = "inputPageBlockAudio")]
    Audio(InputPageBlockAudio),
    /// A general file
    #[serde(rename = "inputPageBlockDocument")]
    Document(InputPageBlockDocument),
    /// A photo
    #[serde(rename = "inputPageBlockPhoto")]
    Photo(InputPageBlockPhoto),
    /// A video
    #[serde(rename = "inputPageBlockVideo")]
    Video(InputPageBlockVideo),
    /// A voice note
    #[serde(rename = "inputPageBlockVoiceNote")]
    VoiceNote(InputPageBlockVoiceNote),
    /// A collage
    #[serde(rename = "inputPageBlockCollage")]
    Collage(InputPageBlockCollage),
    /// A slideshow
    #[serde(rename = "inputPageBlockSlideshow")]
    Slideshow(InputPageBlockSlideshow),
    /// A map
    #[serde(rename = "inputPageBlockMap")]
    Map(InputPageBlockMap),
    /// A list of buttons shown in a row
    #[serde(rename = "inputPageBlockButtonRow")]
    ButtonRow(InputPageBlockButtonRow),
}

impl Default for InputPageBlock {
    fn default() -> Self { InputPageBlock::_Default }
}

impl InputPageBlock {
    pub fn _is_default(&self) -> bool {
        matches!(self, InputPageBlock::_Default)
    }
}

#[macro_export]
macro_rules! impl_input_page_block_simple {
    ($name:ident) => {
        impl RObject for $name {
            #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
            #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
        }
        impl TDInputPageBlock for $name {}
        impl $name {
            pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
            pub fn builder() -> $name {
                let mut inner = Self::default();
                inner.extra = Some(Uuid::new_v4().to_string());
                inner
            }
        }
        impl AsRef<$name> for $name { fn as_ref(&self) -> &Self { self } }
    };
}

// ===== Empty blocks =====

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockDivider {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
}
impl RObject for InputPageBlockDivider {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockDivider {}
impl InputPageBlockDivider {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> Self {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        inner
    }
}

// ===== Text blocks =====

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockSectionHeading {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: RichText,
    #[serde(default)]
    size: i32,
}
impl RObject for InputPageBlockSectionHeading {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockSectionHeading {}
impl InputPageBlockSectionHeading {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockSectionHeadingBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockSectionHeadingBuilder { inner }
    }
    pub fn text(&self) -> &RichText { &self.text }
    pub fn size(&self) -> i32 { self.size }
}
#[doc(hidden)]
pub struct InputPageBlockSectionHeadingBuilder { inner: InputPageBlockSectionHeading }
#[deprecated] pub type RTDInputPageBlockSectionHeadingBuilder = InputPageBlockSectionHeadingBuilder;
impl InputPageBlockSectionHeadingBuilder {
    pub fn build(&self) -> InputPageBlockSectionHeading { self.inner.clone() }
    pub fn text<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.text = v.as_ref().clone(); self }
    pub fn size(&mut self, v: i32) -> &mut Self { self.inner.size = v; self }
}
impl AsRef<InputPageBlockSectionHeading> for InputPageBlockSectionHeading { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockSectionHeading> for InputPageBlockSectionHeadingBuilder { fn as_ref(&self) -> &InputPageBlockSectionHeading { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockParagraph {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: RichText,
}
impl RObject for InputPageBlockParagraph {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockParagraph {}
impl InputPageBlockParagraph {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockParagraphBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockParagraphBuilder { inner }
    }
    pub fn text(&self) -> &RichText { &self.text }
}
#[doc(hidden)]
pub struct InputPageBlockParagraphBuilder { inner: InputPageBlockParagraph }
#[deprecated] pub type RTDInputPageBlockParagraphBuilder = InputPageBlockParagraphBuilder;
impl InputPageBlockParagraphBuilder {
    pub fn build(&self) -> InputPageBlockParagraph { self.inner.clone() }
    pub fn text<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.text = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockParagraph> for InputPageBlockParagraph { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockParagraph> for InputPageBlockParagraphBuilder { fn as_ref(&self) -> &InputPageBlockParagraph { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockPreformatted {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: RichText,
    #[serde(default)]
    language: String,
}
impl RObject for InputPageBlockPreformatted {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockPreformatted {}
impl InputPageBlockPreformatted {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockPreformattedBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockPreformattedBuilder { inner }
    }
    pub fn text(&self) -> &RichText { &self.text }
    pub fn language(&self) -> &String { &self.language }
}
#[doc(hidden)]
pub struct InputPageBlockPreformattedBuilder { inner: InputPageBlockPreformatted }
#[deprecated] pub type RTDInputPageBlockPreformattedBuilder = InputPageBlockPreformattedBuilder;
impl InputPageBlockPreformattedBuilder {
    pub fn build(&self) -> InputPageBlockPreformatted { self.inner.clone() }
    pub fn text<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.text = v.as_ref().clone(); self }
    pub fn language<T: AsRef<str>>(&mut self, v: T) -> &mut Self { self.inner.language = v.as_ref().to_string(); self }
}
impl AsRef<InputPageBlockPreformatted> for InputPageBlockPreformatted { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockPreformatted> for InputPageBlockPreformattedBuilder { fn as_ref(&self) -> &InputPageBlockPreformatted { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockFooter {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    footer: RichText,
}
impl RObject for InputPageBlockFooter {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockFooter {}
impl InputPageBlockFooter {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockFooterBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockFooterBuilder { inner }
    }
    pub fn footer(&self) -> &RichText { &self.footer }
}
#[doc(hidden)]
pub struct InputPageBlockFooterBuilder { inner: InputPageBlockFooter }
#[deprecated] pub type RTDInputPageBlockFooterBuilder = InputPageBlockFooterBuilder;
impl InputPageBlockFooterBuilder {
    pub fn build(&self) -> InputPageBlockFooter { self.inner.clone() }
    pub fn footer<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.footer = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockFooter> for InputPageBlockFooter { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockFooter> for InputPageBlockFooterBuilder { fn as_ref(&self) -> &InputPageBlockFooter { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockThinking {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: RichText,
}
impl RObject for InputPageBlockThinking {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockThinking {}
impl InputPageBlockThinking {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockThinkingBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockThinkingBuilder { inner }
    }
    pub fn text(&self) -> &RichText { &self.text }
}
#[doc(hidden)]
pub struct InputPageBlockThinkingBuilder { inner: InputPageBlockThinking }
#[deprecated] pub type RTDInputPageBlockThinkingBuilder = InputPageBlockThinkingBuilder;
impl InputPageBlockThinkingBuilder {
    pub fn build(&self) -> InputPageBlockThinking { self.inner.clone() }
    pub fn text<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.text = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockThinking> for InputPageBlockThinking { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockThinking> for InputPageBlockThinkingBuilder { fn as_ref(&self) -> &InputPageBlockThinking { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockMathematicalExpression {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    expression: String,
}
impl RObject for InputPageBlockMathematicalExpression {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockMathematicalExpression {}
impl InputPageBlockMathematicalExpression {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockMathematicalExpressionBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockMathematicalExpressionBuilder { inner }
    }
    pub fn expression(&self) -> &String { &self.expression }
}
#[doc(hidden)]
pub struct InputPageBlockMathematicalExpressionBuilder { inner: InputPageBlockMathematicalExpression }
#[deprecated] pub type RTDInputPageBlockMathematicalExpressionBuilder = InputPageBlockMathematicalExpressionBuilder;
impl InputPageBlockMathematicalExpressionBuilder {
    pub fn build(&self) -> InputPageBlockMathematicalExpression { self.inner.clone() }
    pub fn expression<T: AsRef<str>>(&mut self, v: T) -> &mut Self { self.inner.expression = v.as_ref().to_string(); self }
}
impl AsRef<InputPageBlockMathematicalExpression> for InputPageBlockMathematicalExpression { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockMathematicalExpression> for InputPageBlockMathematicalExpressionBuilder { fn as_ref(&self) -> &InputPageBlockMathematicalExpression { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockAnchor {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    name: String,
}
impl RObject for InputPageBlockAnchor {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockAnchor {}
impl InputPageBlockAnchor {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockAnchorBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockAnchorBuilder { inner }
    }
    pub fn name(&self) -> &String { &self.name }
}
#[doc(hidden)]
pub struct InputPageBlockAnchorBuilder { inner: InputPageBlockAnchor }
#[deprecated] pub type RTDInputPageBlockAnchorBuilder = InputPageBlockAnchorBuilder;
impl InputPageBlockAnchorBuilder {
    pub fn build(&self) -> InputPageBlockAnchor { self.inner.clone() }
    pub fn name<T: AsRef<str>>(&mut self, v: T) -> &mut Self { self.inner.name = v.as_ref().to_string(); self }
}
impl AsRef<InputPageBlockAnchor> for InputPageBlockAnchor { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockAnchor> for InputPageBlockAnchorBuilder { fn as_ref(&self) -> &InputPageBlockAnchor { &self.inner } }

// ===== Container blocks =====

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockList {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    items: Vec<InputPageBlockListItem>,
}
impl RObject for InputPageBlockList {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockList {}
impl InputPageBlockList {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockListBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockListBuilder { inner }
    }
    pub fn items(&self) -> &Vec<InputPageBlockListItem> { &self.items }
}
#[doc(hidden)]
pub struct InputPageBlockListBuilder { inner: InputPageBlockList }
#[deprecated] pub type RTDInputPageBlockListBuilder = InputPageBlockListBuilder;
impl InputPageBlockListBuilder {
    pub fn build(&self) -> InputPageBlockList { self.inner.clone() }
    pub fn items(&mut self, v: Vec<InputPageBlockListItem>) -> &mut Self { self.inner.items = v; self }
}
impl AsRef<InputPageBlockList> for InputPageBlockList { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockList> for InputPageBlockListBuilder { fn as_ref(&self) -> &InputPageBlockList { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockBlockQuote {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    blocks: Vec<InputPageBlock>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    credit: RichText,
}
impl RObject for InputPageBlockBlockQuote {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockBlockQuote {}
impl InputPageBlockBlockQuote {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockBlockQuoteBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockBlockQuoteBuilder { inner }
    }
    pub fn blocks(&self) -> &Vec<InputPageBlock> { &self.blocks }
    pub fn credit(&self) -> &RichText { &self.credit }
}
#[doc(hidden)]
pub struct InputPageBlockBlockQuoteBuilder { inner: InputPageBlockBlockQuote }
#[deprecated] pub type RTDInputPageBlockBlockQuoteBuilder = InputPageBlockBlockQuoteBuilder;
impl InputPageBlockBlockQuoteBuilder {
    pub fn build(&self) -> InputPageBlockBlockQuote { self.inner.clone() }
    pub fn blocks(&mut self, v: Vec<InputPageBlock>) -> &mut Self { self.inner.blocks = v; self }
    pub fn credit<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.credit = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockBlockQuote> for InputPageBlockBlockQuote { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockBlockQuote> for InputPageBlockBlockQuoteBuilder { fn as_ref(&self) -> &InputPageBlockBlockQuote { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockExpandableBlockQuote {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    blocks: Vec<InputPageBlock>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    credit: RichText,
}
impl RObject for InputPageBlockExpandableBlockQuote {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockExpandableBlockQuote {}
impl InputPageBlockExpandableBlockQuote {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockExpandableBlockQuoteBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockExpandableBlockQuoteBuilder { inner }
    }
    pub fn blocks(&self) -> &Vec<InputPageBlock> { &self.blocks }
    pub fn credit(&self) -> &RichText { &self.credit }
}
#[doc(hidden)]
pub struct InputPageBlockExpandableBlockQuoteBuilder { inner: InputPageBlockExpandableBlockQuote }
#[deprecated] pub type RTDInputPageBlockExpandableBlockQuoteBuilder = InputPageBlockExpandableBlockQuoteBuilder;
impl InputPageBlockExpandableBlockQuoteBuilder {
    pub fn build(&self) -> InputPageBlockExpandableBlockQuote { self.inner.clone() }
    pub fn blocks(&mut self, v: Vec<InputPageBlock>) -> &mut Self { self.inner.blocks = v; self }
    pub fn credit<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.credit = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockExpandableBlockQuote> for InputPageBlockExpandableBlockQuote { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockExpandableBlockQuote> for InputPageBlockExpandableBlockQuoteBuilder { fn as_ref(&self) -> &InputPageBlockExpandableBlockQuote { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockPullQuote {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: RichText,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    credit: RichText,
}
impl RObject for InputPageBlockPullQuote {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockPullQuote {}
impl InputPageBlockPullQuote {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockPullQuoteBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockPullQuoteBuilder { inner }
    }
    pub fn text(&self) -> &RichText { &self.text }
    pub fn credit(&self) -> &RichText { &self.credit }
}
#[doc(hidden)]
pub struct InputPageBlockPullQuoteBuilder { inner: InputPageBlockPullQuote }
#[deprecated] pub type RTDInputPageBlockPullQuoteBuilder = InputPageBlockPullQuoteBuilder;
impl InputPageBlockPullQuoteBuilder {
    pub fn build(&self) -> InputPageBlockPullQuote { self.inner.clone() }
    pub fn text<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.text = v.as_ref().clone(); self }
    pub fn credit<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.credit = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockPullQuote> for InputPageBlockPullQuote { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockPullQuote> for InputPageBlockPullQuoteBuilder { fn as_ref(&self) -> &InputPageBlockPullQuote { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockDetails {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    header: RichText,
    #[serde(default)]
    blocks: Vec<InputPageBlock>,
    #[serde(default)]
    is_open: bool,
}
impl RObject for InputPageBlockDetails {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockDetails {}
impl InputPageBlockDetails {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockDetailsBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockDetailsBuilder { inner }
    }
    pub fn header(&self) -> &RichText { &self.header }
    pub fn blocks(&self) -> &Vec<InputPageBlock> { &self.blocks }
    pub fn is_open(&self) -> bool { self.is_open }
}
#[doc(hidden)]
pub struct InputPageBlockDetailsBuilder { inner: InputPageBlockDetails }
#[deprecated] pub type RTDInputPageBlockDetailsBuilder = InputPageBlockDetailsBuilder;
impl InputPageBlockDetailsBuilder {
    pub fn build(&self) -> InputPageBlockDetails { self.inner.clone() }
    pub fn header<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.header = v.as_ref().clone(); self }
    pub fn blocks(&mut self, v: Vec<InputPageBlock>) -> &mut Self { self.inner.blocks = v; self }
    pub fn is_open(&mut self, v: bool) -> &mut Self { self.inner.is_open = v; self }
}
impl AsRef<InputPageBlockDetails> for InputPageBlockDetails { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockDetails> for InputPageBlockDetailsBuilder { fn as_ref(&self) -> &InputPageBlockDetails { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockTable {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    caption: RichText,
    #[serde(default)]
    cells: Vec<Vec<PageBlockTableCell>>,
    #[serde(default)]
    is_bordered: bool,
    #[serde(default)]
    is_striped: bool,
    #[serde(default)]
    is_compact: bool,
}
impl RObject for InputPageBlockTable {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockTable {}
impl InputPageBlockTable {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockTableBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockTableBuilder { inner }
    }
    pub fn caption(&self) -> &RichText { &self.caption }
    pub fn cells(&self) -> &Vec<Vec<PageBlockTableCell>> { &self.cells }
    pub fn is_bordered(&self) -> bool { self.is_bordered }
    pub fn is_striped(&self) -> bool { self.is_striped }
    pub fn is_compact(&self) -> bool { self.is_compact }
}
#[doc(hidden)]
pub struct InputPageBlockTableBuilder { inner: InputPageBlockTable }
#[deprecated] pub type RTDInputPageBlockTableBuilder = InputPageBlockTableBuilder;
impl InputPageBlockTableBuilder {
    pub fn build(&self) -> InputPageBlockTable { self.inner.clone() }
    pub fn caption<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
    pub fn cells(&mut self, v: Vec<Vec<PageBlockTableCell>>) -> &mut Self { self.inner.cells = v; self }
    pub fn is_bordered(&mut self, v: bool) -> &mut Self { self.inner.is_bordered = v; self }
    pub fn is_striped(&mut self, v: bool) -> &mut Self { self.inner.is_striped = v; self }
    pub fn is_compact(&mut self, v: bool) -> &mut Self { self.inner.is_compact = v; self }
}
impl AsRef<InputPageBlockTable> for InputPageBlockTable { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockTable> for InputPageBlockTableBuilder { fn as_ref(&self) -> &InputPageBlockTable { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockCollage {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    blocks: Vec<InputPageBlock>,
    caption: PageBlockCaption,
}
impl RObject for InputPageBlockCollage {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockCollage {}
impl InputPageBlockCollage {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockCollageBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockCollageBuilder { inner }
    }
    pub fn blocks(&self) -> &Vec<InputPageBlock> { &self.blocks }
    pub fn caption(&self) -> &PageBlockCaption { &self.caption }
}
#[doc(hidden)]
pub struct InputPageBlockCollageBuilder { inner: InputPageBlockCollage }
#[deprecated] pub type RTDInputPageBlockCollageBuilder = InputPageBlockCollageBuilder;
impl InputPageBlockCollageBuilder {
    pub fn build(&self) -> InputPageBlockCollage { self.inner.clone() }
    pub fn blocks(&mut self, v: Vec<InputPageBlock>) -> &mut Self { self.inner.blocks = v; self }
    pub fn caption<T: AsRef<PageBlockCaption>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockCollage> for InputPageBlockCollage { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockCollage> for InputPageBlockCollageBuilder { fn as_ref(&self) -> &InputPageBlockCollage { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockSlideshow {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    blocks: Vec<InputPageBlock>,
    caption: PageBlockCaption,
}
impl RObject for InputPageBlockSlideshow {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockSlideshow {}
impl InputPageBlockSlideshow {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockSlideshowBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockSlideshowBuilder { inner }
    }
    pub fn blocks(&self) -> &Vec<InputPageBlock> { &self.blocks }
    pub fn caption(&self) -> &PageBlockCaption { &self.caption }
}
#[doc(hidden)]
pub struct InputPageBlockSlideshowBuilder { inner: InputPageBlockSlideshow }
#[deprecated] pub type RTDInputPageBlockSlideshowBuilder = InputPageBlockSlideshowBuilder;
impl InputPageBlockSlideshowBuilder {
    pub fn build(&self) -> InputPageBlockSlideshow { self.inner.clone() }
    pub fn blocks(&mut self, v: Vec<InputPageBlock>) -> &mut Self { self.inner.blocks = v; self }
    pub fn caption<T: AsRef<PageBlockCaption>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockSlideshow> for InputPageBlockSlideshow { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockSlideshow> for InputPageBlockSlideshowBuilder { fn as_ref(&self) -> &InputPageBlockSlideshow { &self.inner } }

// ===== Media blocks =====

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockAnimation {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    animation: crate::types::rich_types::InputAnimation,
    caption: PageBlockCaption,
    #[serde(default)]
    has_spoiler: bool,
}
impl RObject for InputPageBlockAnimation {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockAnimation {}
impl InputPageBlockAnimation {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockAnimationBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockAnimationBuilder { inner }
    }
    pub fn animation(&self) -> &crate::types::rich_types::InputAnimation { &self.animation }
    pub fn caption(&self) -> &PageBlockCaption { &self.caption }
    pub fn has_spoiler(&self) -> bool { self.has_spoiler }
}
#[doc(hidden)]
pub struct InputPageBlockAnimationBuilder { inner: InputPageBlockAnimation }
#[deprecated] pub type RTDInputPageBlockAnimationBuilder = InputPageBlockAnimationBuilder;
impl InputPageBlockAnimationBuilder {
    pub fn build(&self) -> InputPageBlockAnimation { self.inner.clone() }
    pub fn animation<T: AsRef<crate::types::rich_types::InputAnimation>>(&mut self, v: T) -> &mut Self { self.inner.animation = v.as_ref().clone(); self }
    pub fn caption<T: AsRef<PageBlockCaption>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
    pub fn has_spoiler(&mut self, v: bool) -> &mut Self { self.inner.has_spoiler = v; self }
}
impl AsRef<InputPageBlockAnimation> for InputPageBlockAnimation { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockAnimation> for InputPageBlockAnimationBuilder { fn as_ref(&self) -> &InputPageBlockAnimation { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockAudio {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    audio: crate::types::rich_types::InputAudio,
    caption: PageBlockCaption,
}
impl RObject for InputPageBlockAudio {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockAudio {}
impl InputPageBlockAudio {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockAudioBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockAudioBuilder { inner }
    }
    pub fn audio(&self) -> &crate::types::rich_types::InputAudio { &self.audio }
    pub fn caption(&self) -> &PageBlockCaption { &self.caption }
}
#[doc(hidden)]
pub struct InputPageBlockAudioBuilder { inner: InputPageBlockAudio }
#[deprecated] pub type RTDInputPageBlockAudioBuilder = InputPageBlockAudioBuilder;
impl InputPageBlockAudioBuilder {
    pub fn build(&self) -> InputPageBlockAudio { self.inner.clone() }
    pub fn audio<T: AsRef<crate::types::rich_types::InputAudio>>(&mut self, v: T) -> &mut Self { self.inner.audio = v.as_ref().clone(); self }
    pub fn caption<T: AsRef<PageBlockCaption>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockAudio> for InputPageBlockAudio { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockAudio> for InputPageBlockAudioBuilder { fn as_ref(&self) -> &InputPageBlockAudio { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockDocument {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    document: crate::types::rich_types::InputDocument,
    caption: PageBlockCaption,
}
impl RObject for InputPageBlockDocument {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockDocument {}
impl InputPageBlockDocument {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockDocumentBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockDocumentBuilder { inner }
    }
    pub fn document(&self) -> &crate::types::rich_types::InputDocument { &self.document }
    pub fn caption(&self) -> &PageBlockCaption { &self.caption }
}
#[doc(hidden)]
pub struct InputPageBlockDocumentBuilder { inner: InputPageBlockDocument }
#[deprecated] pub type RTDInputPageBlockDocumentBuilder = InputPageBlockDocumentBuilder;
impl InputPageBlockDocumentBuilder {
    pub fn build(&self) -> InputPageBlockDocument { self.inner.clone() }
    pub fn document<T: AsRef<crate::types::rich_types::InputDocument>>(&mut self, v: T) -> &mut Self { self.inner.document = v.as_ref().clone(); self }
    pub fn caption<T: AsRef<PageBlockCaption>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockDocument> for InputPageBlockDocument { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockDocument> for InputPageBlockDocumentBuilder { fn as_ref(&self) -> &InputPageBlockDocument { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockPhoto {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    photo: crate::types::rich_types::InputPhoto,
    caption: PageBlockCaption,
    #[serde(default)]
    has_spoiler: bool,
}
impl RObject for InputPageBlockPhoto {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockPhoto {}
impl InputPageBlockPhoto {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockPhotoBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockPhotoBuilder { inner }
    }
    pub fn photo(&self) -> &crate::types::rich_types::InputPhoto { &self.photo }
    pub fn caption(&self) -> &PageBlockCaption { &self.caption }
    pub fn has_spoiler(&self) -> bool { self.has_spoiler }
}
#[doc(hidden)]
pub struct InputPageBlockPhotoBuilder { inner: InputPageBlockPhoto }
#[deprecated] pub type RTDInputPageBlockPhotoBuilder = InputPageBlockPhotoBuilder;
impl InputPageBlockPhotoBuilder {
    pub fn build(&self) -> InputPageBlockPhoto { self.inner.clone() }
    pub fn photo<T: AsRef<crate::types::rich_types::InputPhoto>>(&mut self, v: T) -> &mut Self { self.inner.photo = v.as_ref().clone(); self }
    pub fn caption<T: AsRef<PageBlockCaption>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
    pub fn has_spoiler(&mut self, v: bool) -> &mut Self { self.inner.has_spoiler = v; self }
}
impl AsRef<InputPageBlockPhoto> for InputPageBlockPhoto { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockPhoto> for InputPageBlockPhotoBuilder { fn as_ref(&self) -> &InputPageBlockPhoto { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockVideo {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    video: crate::types::rich_types::InputVideo,
    caption: PageBlockCaption,
    #[serde(default)]
    has_spoiler: bool,
}
impl RObject for InputPageBlockVideo {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockVideo {}
impl InputPageBlockVideo {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockVideoBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockVideoBuilder { inner }
    }
    pub fn video(&self) -> &crate::types::rich_types::InputVideo { &self.video }
    pub fn caption(&self) -> &PageBlockCaption { &self.caption }
    pub fn has_spoiler(&self) -> bool { self.has_spoiler }
}
#[doc(hidden)]
pub struct InputPageBlockVideoBuilder { inner: InputPageBlockVideo }
#[deprecated] pub type RTDInputPageBlockVideoBuilder = InputPageBlockVideoBuilder;
impl InputPageBlockVideoBuilder {
    pub fn build(&self) -> InputPageBlockVideo { self.inner.clone() }
    pub fn video<T: AsRef<crate::types::rich_types::InputVideo>>(&mut self, v: T) -> &mut Self { self.inner.video = v.as_ref().clone(); self }
    pub fn caption<T: AsRef<PageBlockCaption>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
    pub fn has_spoiler(&mut self, v: bool) -> &mut Self { self.inner.has_spoiler = v; self }
}
impl AsRef<InputPageBlockVideo> for InputPageBlockVideo { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockVideo> for InputPageBlockVideoBuilder { fn as_ref(&self) -> &InputPageBlockVideo { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockVoiceNote {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    voice_note: crate::types::rich_types::InputVoiceNote,
    caption: PageBlockCaption,
}
impl RObject for InputPageBlockVoiceNote {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockVoiceNote {}
impl InputPageBlockVoiceNote {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockVoiceNoteBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockVoiceNoteBuilder { inner }
    }
    pub fn voice_note(&self) -> &crate::types::rich_types::InputVoiceNote { &self.voice_note }
    pub fn caption(&self) -> &PageBlockCaption { &self.caption }
}
#[doc(hidden)]
pub struct InputPageBlockVoiceNoteBuilder { inner: InputPageBlockVoiceNote }
#[deprecated] pub type RTDInputPageBlockVoiceNoteBuilder = InputPageBlockVoiceNoteBuilder;
impl InputPageBlockVoiceNoteBuilder {
    pub fn build(&self) -> InputPageBlockVoiceNote { self.inner.clone() }
    pub fn voice_note<T: AsRef<crate::types::rich_types::InputVoiceNote>>(&mut self, v: T) -> &mut Self { self.inner.voice_note = v.as_ref().clone(); self }
    pub fn caption<T: AsRef<PageBlockCaption>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockVoiceNote> for InputPageBlockVoiceNote { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockVoiceNote> for InputPageBlockVoiceNoteBuilder { fn as_ref(&self) -> &InputPageBlockVoiceNote { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockMap {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    location: Location,
    #[serde(default)]
    zoom: i32,
    #[serde(default)]
    width: i32,
    #[serde(default)]
    height: i32,
    caption: PageBlockCaption,
}
impl RObject for InputPageBlockMap {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockMap {}
impl InputPageBlockMap {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockMapBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockMapBuilder { inner }
    }
    pub fn location(&self) -> &Location { &self.location }
    pub fn zoom(&self) -> i32 { self.zoom }
    pub fn width(&self) -> i32 { self.width }
    pub fn height(&self) -> i32 { self.height }
    pub fn caption(&self) -> &PageBlockCaption { &self.caption }
}
#[doc(hidden)]
pub struct InputPageBlockMapBuilder { inner: InputPageBlockMap }
#[deprecated] pub type RTDInputPageBlockMapBuilder = InputPageBlockMapBuilder;
impl InputPageBlockMapBuilder {
    pub fn build(&self) -> InputPageBlockMap { self.inner.clone() }
    pub fn location<T: AsRef<Location>>(&mut self, v: T) -> &mut Self { self.inner.location = v.as_ref().clone(); self }
    pub fn zoom(&mut self, v: i32) -> &mut Self { self.inner.zoom = v; self }
    pub fn width(&mut self, v: i32) -> &mut Self { self.inner.width = v; self }
    pub fn height(&mut self, v: i32) -> &mut Self { self.inner.height = v; self }
    pub fn caption<T: AsRef<PageBlockCaption>>(&mut self, v: T) -> &mut Self { self.inner.caption = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockMap> for InputPageBlockMap { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockMap> for InputPageBlockMapBuilder { fn as_ref(&self) -> &InputPageBlockMap { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockButtonRow {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    buttons: Vec<crate::types::rich_types::InlineButton>,
    #[serde(skip_serializing_if = "PageBlockHorizontalAlignment::_is_default")]
    align: PageBlockHorizontalAlignment,
}
impl RObject for InputPageBlockButtonRow {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDInputPageBlock for InputPageBlockButtonRow {}
impl InputPageBlockButtonRow {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> InputPageBlockButtonRowBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockButtonRowBuilder { inner }
    }
    pub fn buttons(&self) -> &Vec<crate::types::rich_types::InlineButton> { &self.buttons }
    pub fn align(&self) -> &PageBlockHorizontalAlignment { &self.align }
}
#[doc(hidden)]
pub struct InputPageBlockButtonRowBuilder { inner: InputPageBlockButtonRow }
#[deprecated] pub type RTDInputPageBlockButtonRowBuilder = InputPageBlockButtonRowBuilder;
impl InputPageBlockButtonRowBuilder {
    pub fn build(&self) -> InputPageBlockButtonRow { self.inner.clone() }
    pub fn buttons(&mut self, v: Vec<crate::types::rich_types::InlineButton>) -> &mut Self { self.inner.buttons = v; self }
    pub fn align<T: AsRef<PageBlockHorizontalAlignment>>(&mut self, v: T) -> &mut Self { self.inner.align = v.as_ref().clone(); self }
}
impl AsRef<InputPageBlockButtonRow> for InputPageBlockButtonRow { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockButtonRow> for InputPageBlockButtonRowBuilder { fn as_ref(&self) -> &InputPageBlockButtonRow { &self.inner } }