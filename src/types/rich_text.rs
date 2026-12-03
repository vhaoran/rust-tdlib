use crate::errors::Result;
use crate::types::*;
use uuid::Uuid;

use std::fmt::Debug;

/// Describes a text object inside an instant-view web page
pub trait TDRichText: Debug + RObject {}

/// Describes a text object inside an instant-view web page
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "@type")]
pub enum RichText {
    #[doc(hidden)]
    _Default,
    /// An anchor
    #[serde(rename = "richTextAnchor")]
    Anchor(RichTextAnchor),
    /// A link to an anchor on the same web page
    #[serde(rename = "richTextAnchorLink")]
    AnchorLink(RichTextAnchorLink),
    /// A bank card number
    #[serde(rename = "richTextBankCardNumber")]
    BankCardNumber(RichTextBankCardNumber),
    /// A bot command
    #[serde(rename = "richTextBotCommand")]
    BotCommand(RichTextBotCommand),
    /// A button
    #[serde(rename = "richTextButton")]
    Button(RichTextButton),
    /// A bold rich text
    #[serde(rename = "richTextBold")]
    Bold(RichTextBold),
    /// A cashtag
    #[serde(rename = "richTextCashtag")]
    Cashtag(RichTextCashtag),
    /// A custom emoji
    #[serde(rename = "richTextCustomEmoji")]
    CustomEmoji(RichTextCustomEmoji),
    /// A date time
    #[serde(rename = "richTextDateTime")]
    DateTime(RichTextDateTime),
    /// A diff of two rich texts
    #[serde(rename = "richTextDiff")]
    Diff(RichTextDiff),
    /// A rich text email link
    #[serde(rename = "richTextEmailAddress")]
    EmailAddress(RichTextEmailAddress),
    /// A fixed-width rich text
    #[serde(rename = "richTextFixed")]
    Fixed(RichTextFixed),
    /// A hashtag
    #[serde(rename = "richTextHashtag")]
    Hashtag(RichTextHashtag),
    /// A small image inside the text
    #[serde(rename = "richTextIcon")]
    Icon(Box<RichTextIcon>),
    /// An italicized rich text
    #[serde(rename = "richTextItalic")]
    Italic(RichTextItalic),
    /// A marked rich text
    #[serde(rename = "richTextMarked")]
    Marked(RichTextMarked),
    /// A mathematical expression
    #[serde(rename = "richTextMathematicalExpression")]
    MathematicalExpression(RichTextMathematicalExpression),
    /// A mention
    #[serde(rename = "richTextMention")]
    Mention(RichTextMention),
    /// A mention of a user by name
    #[serde(rename = "richTextMentionName")]
    MentionName(RichTextMentionName),
    /// A rich text phone number
    #[serde(rename = "richTextPhoneNumber")]
    PhoneNumber(RichTextPhoneNumber),
    /// A plain text
    #[serde(rename = "richTextPlain")]
    Plain(RichTextPlain),
    /// A reference to a richTexts object on the same web page
    #[serde(rename = "richTextReference")]
    Reference(RichTextReference),
    /// A link to a richTexts object on the same web page
    #[serde(rename = "richTextReferenceLink")]
    ReferenceLink(RichTextReferenceLink),
    /// A strikethrough rich text
    #[serde(rename = "richTextStrikethrough")]
    Strikethrough(RichTextStrikethrough),
    /// A spoiler rich text
    #[serde(rename = "richTextSpoiler")]
    Spoiler(RichTextSpoiler),
    /// A subscript rich text
    #[serde(rename = "richTextSubscript")]
    Subscript(RichTextSubscript),
    /// A superscript rich text
    #[serde(rename = "richTextSuperscript")]
    Superscript(RichTextSuperscript),
    /// A ton address
    #[serde(rename = "richTextTonAddress")]
    TonAddress(RichTextTonAddress),
    /// An underlined rich text
    #[serde(rename = "richTextUnderline")]
    Underline(RichTextUnderline),
    /// A rich text URL link
    #[serde(rename = "richTextUrl")]
    Url(RichTextUrl),
    /// A concatenation of rich texts
    #[serde(rename = "richTexts")]
    RichTexts(RichTexts),
}

impl Default for RichText {
    fn default() -> Self {
        RichText::_Default
    }
}

impl RObject for RichText {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        match self {
            RichText::Anchor(t) => t.extra(),
            RichText::AnchorLink(t) => t.extra(),
            RichText::BankCardNumber(t) => t.extra(),
            RichText::BotCommand(t) => t.extra(),
            RichText::Button(t) => t.extra(),
            RichText::Bold(t) => t.extra(),
            RichText::Cashtag(t) => t.extra(),
            RichText::CustomEmoji(t) => t.extra(),
            RichText::DateTime(t) => t.extra(),
            RichText::Diff(t) => t.extra(),
            RichText::EmailAddress(t) => t.extra(),
            RichText::Fixed(t) => t.extra(),
            RichText::Hashtag(t) => t.extra(),
            RichText::Icon(t) => t.extra(),
            RichText::Italic(t) => t.extra(),
            RichText::Marked(t) => t.extra(),
            RichText::MathematicalExpression(t) => t.extra(),
            RichText::Mention(t) => t.extra(),
            RichText::MentionName(t) => t.extra(),
            RichText::PhoneNumber(t) => t.extra(),
            RichText::Plain(t) => t.extra(),
            RichText::Reference(t) => t.extra(),
            RichText::ReferenceLink(t) => t.extra(),
            RichText::Strikethrough(t) => t.extra(),
            RichText::Spoiler(t) => t.extra(),
            RichText::Subscript(t) => t.extra(),
            RichText::Superscript(t) => t.extra(),
            RichText::TonAddress(t) => t.extra(),
            RichText::Underline(t) => t.extra(),
            RichText::Url(t) => t.extra(),
            RichText::RichTexts(t) => t.extra(),

            _ => None,
        }
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        match self {
            RichText::Anchor(t) => t.client_id(),
            RichText::AnchorLink(t) => t.client_id(),
            RichText::BankCardNumber(t) => t.client_id(),
            RichText::BotCommand(t) => t.client_id(),
            RichText::Button(t) => t.client_id(),
            RichText::Bold(t) => t.client_id(),
            RichText::Cashtag(t) => t.client_id(),
            RichText::CustomEmoji(t) => t.client_id(),
            RichText::DateTime(t) => t.client_id(),
            RichText::Diff(t) => t.client_id(),
            RichText::EmailAddress(t) => t.client_id(),
            RichText::Fixed(t) => t.client_id(),
            RichText::Hashtag(t) => t.client_id(),
            RichText::Icon(t) => t.client_id(),
            RichText::Italic(t) => t.client_id(),
            RichText::Marked(t) => t.client_id(),
            RichText::MathematicalExpression(t) => t.client_id(),
            RichText::Mention(t) => t.client_id(),
            RichText::MentionName(t) => t.client_id(),
            RichText::PhoneNumber(t) => t.client_id(),
            RichText::Plain(t) => t.client_id(),
            RichText::Reference(t) => t.client_id(),
            RichText::ReferenceLink(t) => t.client_id(),
            RichText::Strikethrough(t) => t.client_id(),
            RichText::Spoiler(t) => t.client_id(),
            RichText::Subscript(t) => t.client_id(),
            RichText::Superscript(t) => t.client_id(),
            RichText::TonAddress(t) => t.client_id(),
            RichText::Underline(t) => t.client_id(),
            RichText::Url(t) => t.client_id(),
            RichText::RichTexts(t) => t.client_id(),

            _ => None,
        }
    }
}

impl RichText {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    #[doc(hidden)]
    pub fn _is_default(&self) -> bool {
        matches!(self, RichText::_Default)
    }
}

impl AsRef<RichText> for RichText {
    fn as_ref(&self) -> &RichText {
        self
    }
}

/// An anchor
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextAnchor {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Anchor name

    #[serde(default)]
    name: String,
}

impl RObject for RichTextAnchor {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextAnchor {}

impl RichTextAnchor {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextAnchorBuilder {
        let mut inner = RichTextAnchor::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextAnchorBuilder { inner }
    }

    pub fn name(&self) -> &String {
        &self.name
    }
}

#[doc(hidden)]
pub struct RichTextAnchorBuilder {
    inner: RichTextAnchor,
}

#[deprecated]
pub type RTDRichTextAnchorBuilder = RichTextAnchorBuilder;

impl RichTextAnchorBuilder {
    pub fn build(&self) -> RichTextAnchor {
        self.inner.clone()
    }

    pub fn name<T: AsRef<str>>(&mut self, name: T) -> &mut Self {
        self.inner.name = name.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextAnchor> for RichTextAnchor {
    fn as_ref(&self) -> &RichTextAnchor {
        self
    }
}

impl AsRef<RichTextAnchor> for RichTextAnchorBuilder {
    fn as_ref(&self) -> &RichTextAnchor {
        &self.inner
    }
}

/// A link to an anchor on the same web page
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextAnchorLink {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// The link text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// The anchor name. If the name is empty, the link must bring back to top

    #[serde(default)]
    anchor_name: String,
    /// An HTTP URL, opening the anchor

    #[serde(default)]
    url: String,
}

impl RObject for RichTextAnchorLink {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextAnchorLink {}

impl RichTextAnchorLink {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextAnchorLinkBuilder {
        let mut inner = RichTextAnchorLink::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextAnchorLinkBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }

    pub fn anchor_name(&self) -> &String {
        &self.anchor_name
    }

    pub fn url(&self) -> &String {
        &self.url
    }
}

#[doc(hidden)]
pub struct RichTextAnchorLinkBuilder {
    inner: RichTextAnchorLink,
}

#[deprecated]
pub type RTDRichTextAnchorLinkBuilder = RichTextAnchorLinkBuilder;

impl RichTextAnchorLinkBuilder {
    pub fn build(&self) -> RichTextAnchorLink {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }

    pub fn anchor_name<T: AsRef<str>>(&mut self, anchor_name: T) -> &mut Self {
        self.inner.anchor_name = anchor_name.as_ref().to_string();
        self
    }

    pub fn url<T: AsRef<str>>(&mut self, url: T) -> &mut Self {
        self.inner.url = url.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextAnchorLink> for RichTextAnchorLink {
    fn as_ref(&self) -> &RichTextAnchorLink {
        self
    }
}

impl AsRef<RichTextAnchorLink> for RichTextAnchorLinkBuilder {
    fn as_ref(&self) -> &RichTextAnchorLink {
        &self.inner
    }
}

/// A bold rich text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextBold {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
}

impl RObject for RichTextBold {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextBold {}

impl RichTextBold {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextBoldBuilder {
        let mut inner = RichTextBold::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextBoldBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextBoldBuilder {
    inner: RichTextBold,
}

#[deprecated]
pub type RTDRichTextBoldBuilder = RichTextBoldBuilder;

impl RichTextBoldBuilder {
    pub fn build(&self) -> RichTextBold {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextBold> for RichTextBold {
    fn as_ref(&self) -> &RichTextBold {
        self
    }
}

impl AsRef<RichTextBold> for RichTextBoldBuilder {
    fn as_ref(&self) -> &RichTextBold {
        &self.inner
    }
}

/// A rich text email link
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextEmailAddress {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Email address

    #[serde(default)]
    email_address: String,
}

impl RObject for RichTextEmailAddress {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextEmailAddress {}

impl RichTextEmailAddress {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextEmailAddressBuilder {
        let mut inner = RichTextEmailAddress::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextEmailAddressBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }

    pub fn email_address(&self) -> &String {
        &self.email_address
    }
}

#[doc(hidden)]
pub struct RichTextEmailAddressBuilder {
    inner: RichTextEmailAddress,
}

#[deprecated]
pub type RTDRichTextEmailAddressBuilder = RichTextEmailAddressBuilder;

impl RichTextEmailAddressBuilder {
    pub fn build(&self) -> RichTextEmailAddress {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }

    pub fn email_address<T: AsRef<str>>(&mut self, email_address: T) -> &mut Self {
        self.inner.email_address = email_address.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextEmailAddress> for RichTextEmailAddress {
    fn as_ref(&self) -> &RichTextEmailAddress {
        self
    }
}

impl AsRef<RichTextEmailAddress> for RichTextEmailAddressBuilder {
    fn as_ref(&self) -> &RichTextEmailAddress {
        &self.inner
    }
}

/// A fixed-width rich text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextFixed {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
}

impl RObject for RichTextFixed {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextFixed {}

impl RichTextFixed {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextFixedBuilder {
        let mut inner = RichTextFixed::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextFixedBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextFixedBuilder {
    inner: RichTextFixed,
}

#[deprecated]
pub type RTDRichTextFixedBuilder = RichTextFixedBuilder;

impl RichTextFixedBuilder {
    pub fn build(&self) -> RichTextFixed {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextFixed> for RichTextFixed {
    fn as_ref(&self) -> &RichTextFixed {
        self
    }
}

impl AsRef<RichTextFixed> for RichTextFixedBuilder {
    fn as_ref(&self) -> &RichTextFixed {
        &self.inner
    }
}

/// A small image inside the text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextIcon {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// The image represented as a document. The image can be in GIF, JPEG or PNG format
    document: Document,
    /// Width of a bounding box in which the image must be shown; 0 if unknown

    #[serde(default)]
    width: i32,
    /// Height of a bounding box in which the image must be shown; 0 if unknown

    #[serde(default)]
    height: i32,
}

impl RObject for RichTextIcon {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextIcon {}

impl RichTextIcon {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextIconBuilder {
        let mut inner = RichTextIcon::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextIconBuilder { inner }
    }

    pub fn document(&self) -> &Document {
        &self.document
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }
}

#[doc(hidden)]
pub struct RichTextIconBuilder {
    inner: RichTextIcon,
}

#[deprecated]
pub type RTDRichTextIconBuilder = RichTextIconBuilder;

impl RichTextIconBuilder {
    pub fn build(&self) -> RichTextIcon {
        self.inner.clone()
    }

    pub fn document<T: AsRef<Document>>(&mut self, document: T) -> &mut Self {
        self.inner.document = document.as_ref().clone();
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

impl AsRef<RichTextIcon> for RichTextIcon {
    fn as_ref(&self) -> &RichTextIcon {
        self
    }
}

impl AsRef<RichTextIcon> for RichTextIconBuilder {
    fn as_ref(&self) -> &RichTextIcon {
        &self.inner
    }
}

/// An italicized rich text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextItalic {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
}

impl RObject for RichTextItalic {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextItalic {}

impl RichTextItalic {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextItalicBuilder {
        let mut inner = RichTextItalic::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextItalicBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextItalicBuilder {
    inner: RichTextItalic,
}

#[deprecated]
pub type RTDRichTextItalicBuilder = RichTextItalicBuilder;

impl RichTextItalicBuilder {
    pub fn build(&self) -> RichTextItalic {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextItalic> for RichTextItalic {
    fn as_ref(&self) -> &RichTextItalic {
        self
    }
}

impl AsRef<RichTextItalic> for RichTextItalicBuilder {
    fn as_ref(&self) -> &RichTextItalic {
        &self.inner
    }
}

/// A marked rich text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextMarked {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
}

impl RObject for RichTextMarked {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextMarked {}

impl RichTextMarked {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextMarkedBuilder {
        let mut inner = RichTextMarked::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextMarkedBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextMarkedBuilder {
    inner: RichTextMarked,
}

#[deprecated]
pub type RTDRichTextMarkedBuilder = RichTextMarkedBuilder;

impl RichTextMarkedBuilder {
    pub fn build(&self) -> RichTextMarked {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextMarked> for RichTextMarked {
    fn as_ref(&self) -> &RichTextMarked {
        self
    }
}

impl AsRef<RichTextMarked> for RichTextMarkedBuilder {
    fn as_ref(&self) -> &RichTextMarked {
        &self.inner
    }
}

/// A rich text phone number
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextPhoneNumber {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Phone number

    #[serde(default)]
    phone_number: String,
}

impl RObject for RichTextPhoneNumber {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextPhoneNumber {}

impl RichTextPhoneNumber {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextPhoneNumberBuilder {
        let mut inner = RichTextPhoneNumber::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextPhoneNumberBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }

    pub fn phone_number(&self) -> &String {
        &self.phone_number
    }
}

#[doc(hidden)]
pub struct RichTextPhoneNumberBuilder {
    inner: RichTextPhoneNumber,
}

#[deprecated]
pub type RTDRichTextPhoneNumberBuilder = RichTextPhoneNumberBuilder;

impl RichTextPhoneNumberBuilder {
    pub fn build(&self) -> RichTextPhoneNumber {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }

    pub fn phone_number<T: AsRef<str>>(&mut self, phone_number: T) -> &mut Self {
        self.inner.phone_number = phone_number.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextPhoneNumber> for RichTextPhoneNumber {
    fn as_ref(&self) -> &RichTextPhoneNumber {
        self
    }
}

impl AsRef<RichTextPhoneNumber> for RichTextPhoneNumberBuilder {
    fn as_ref(&self) -> &RichTextPhoneNumber {
        &self.inner
    }
}

/// A plain text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextPlain {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(default)]
    text: String,
}

impl RObject for RichTextPlain {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextPlain {}

impl RichTextPlain {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextPlainBuilder {
        let mut inner = RichTextPlain::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextPlainBuilder { inner }
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextPlainBuilder {
    inner: RichTextPlain,
}

#[deprecated]
pub type RTDRichTextPlainBuilder = RichTextPlainBuilder;

impl RichTextPlainBuilder {
    pub fn build(&self) -> RichTextPlain {
        self.inner.clone()
    }

    pub fn text<T: AsRef<str>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextPlain> for RichTextPlain {
    fn as_ref(&self) -> &RichTextPlain {
        self
    }
}

impl AsRef<RichTextPlain> for RichTextPlainBuilder {
    fn as_ref(&self) -> &RichTextPlain {
        &self.inner
    }
}

/// A reference to a richTexts object on the same web page
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextReference {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// The text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// The name of a richTextAnchor object, which is the first element of the target richTexts object

    #[serde(default)]
    anchor_name: String,
    /// An HTTP URL, opening the reference

    #[serde(default)]
    url: String,
}

impl RObject for RichTextReference {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextReference {}

impl RichTextReference {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextReferenceBuilder {
        let mut inner = RichTextReference::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextReferenceBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }

    pub fn anchor_name(&self) -> &String {
        &self.anchor_name
    }

    pub fn url(&self) -> &String {
        &self.url
    }
}

#[doc(hidden)]
pub struct RichTextReferenceBuilder {
    inner: RichTextReference,
}

#[deprecated]
pub type RTDRichTextReferenceBuilder = RichTextReferenceBuilder;

impl RichTextReferenceBuilder {
    pub fn build(&self) -> RichTextReference {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }

    pub fn anchor_name<T: AsRef<str>>(&mut self, anchor_name: T) -> &mut Self {
        self.inner.anchor_name = anchor_name.as_ref().to_string();
        self
    }

    pub fn url<T: AsRef<str>>(&mut self, url: T) -> &mut Self {
        self.inner.url = url.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextReference> for RichTextReference {
    fn as_ref(&self) -> &RichTextReference {
        self
    }
}

impl AsRef<RichTextReference> for RichTextReferenceBuilder {
    fn as_ref(&self) -> &RichTextReference {
        &self.inner
    }
}

/// A strikethrough rich text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextStrikethrough {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
}

impl RObject for RichTextStrikethrough {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextStrikethrough {}

impl RichTextStrikethrough {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextStrikethroughBuilder {
        let mut inner = RichTextStrikethrough::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextStrikethroughBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextStrikethroughBuilder {
    inner: RichTextStrikethrough,
}

#[deprecated]
pub type RTDRichTextStrikethroughBuilder = RichTextStrikethroughBuilder;

impl RichTextStrikethroughBuilder {
    pub fn build(&self) -> RichTextStrikethrough {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextStrikethrough> for RichTextStrikethrough {
    fn as_ref(&self) -> &RichTextStrikethrough {
        self
    }
}

impl AsRef<RichTextStrikethrough> for RichTextStrikethroughBuilder {
    fn as_ref(&self) -> &RichTextStrikethrough {
        &self.inner
    }
}

/// A subscript rich text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextSubscript {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
}

impl RObject for RichTextSubscript {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextSubscript {}

impl RichTextSubscript {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextSubscriptBuilder {
        let mut inner = RichTextSubscript::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextSubscriptBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextSubscriptBuilder {
    inner: RichTextSubscript,
}

#[deprecated]
pub type RTDRichTextSubscriptBuilder = RichTextSubscriptBuilder;

impl RichTextSubscriptBuilder {
    pub fn build(&self) -> RichTextSubscript {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextSubscript> for RichTextSubscript {
    fn as_ref(&self) -> &RichTextSubscript {
        self
    }
}

impl AsRef<RichTextSubscript> for RichTextSubscriptBuilder {
    fn as_ref(&self) -> &RichTextSubscript {
        &self.inner
    }
}

/// A superscript rich text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextSuperscript {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
}

impl RObject for RichTextSuperscript {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextSuperscript {}

impl RichTextSuperscript {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextSuperscriptBuilder {
        let mut inner = RichTextSuperscript::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextSuperscriptBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextSuperscriptBuilder {
    inner: RichTextSuperscript,
}

#[deprecated]
pub type RTDRichTextSuperscriptBuilder = RichTextSuperscriptBuilder;

impl RichTextSuperscriptBuilder {
    pub fn build(&self) -> RichTextSuperscript {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextSuperscript> for RichTextSuperscript {
    fn as_ref(&self) -> &RichTextSuperscript {
        self
    }
}

impl AsRef<RichTextSuperscript> for RichTextSuperscriptBuilder {
    fn as_ref(&self) -> &RichTextSuperscript {
        &self.inner
    }
}

/// An underlined rich text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextUnderline {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
}

impl RObject for RichTextUnderline {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextUnderline {}

impl RichTextUnderline {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextUnderlineBuilder {
        let mut inner = RichTextUnderline::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextUnderlineBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextUnderlineBuilder {
    inner: RichTextUnderline,
}

#[deprecated]
pub type RTDRichTextUnderlineBuilder = RichTextUnderlineBuilder;

impl RichTextUnderlineBuilder {
    pub fn build(&self) -> RichTextUnderline {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextUnderline> for RichTextUnderline {
    fn as_ref(&self) -> &RichTextUnderline {
        self
    }
}

impl AsRef<RichTextUnderline> for RichTextUnderlineBuilder {
    fn as_ref(&self) -> &RichTextUnderline {
        &self.inner
    }
}

/// A rich text URL link
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextUrl {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// URL

    #[serde(default)]
    url: String,
    /// True, if the URL has cached instant view server-side

    #[serde(default)]
    is_cached: bool,
}

impl RObject for RichTextUrl {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextUrl {}

impl RichTextUrl {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextUrlBuilder {
        let mut inner = RichTextUrl::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextUrlBuilder { inner }
    }

    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }

    pub fn url(&self) -> &String {
        &self.url
    }

    pub fn is_cached(&self) -> bool {
        self.is_cached
    }
}

#[doc(hidden)]
pub struct RichTextUrlBuilder {
    inner: RichTextUrl,
}

#[deprecated]
pub type RTDRichTextUrlBuilder = RichTextUrlBuilder;

impl RichTextUrlBuilder {
    pub fn build(&self) -> RichTextUrl {
        self.inner.clone()
    }

    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }

    pub fn url<T: AsRef<str>>(&mut self, url: T) -> &mut Self {
        self.inner.url = url.as_ref().to_string();
        self
    }

    pub fn is_cached(&mut self, is_cached: bool) -> &mut Self {
        self.inner.is_cached = is_cached;
        self
    }
}

impl AsRef<RichTextUrl> for RichTextUrl {
    fn as_ref(&self) -> &RichTextUrl {
        self
    }
}

impl AsRef<RichTextUrl> for RichTextUrlBuilder {
    fn as_ref(&self) -> &RichTextUrl {
        &self.inner
    }
}

/// A concatenation of rich texts
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTexts {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Texts

    #[serde(default)]
    texts: Vec<RichText>,
}

impl RObject for RichTexts {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTexts {}

impl RichTexts {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextsBuilder {
        let mut inner = RichTexts::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        RichTextsBuilder { inner }
    }

    pub fn texts(&self) -> &Vec<RichText> {
        &self.texts
    }
}

#[doc(hidden)]
pub struct RichTextsBuilder {
    inner: RichTexts,
}

#[deprecated]
pub type RTDRichTextsBuilder = RichTextsBuilder;

impl RichTextsBuilder {
    pub fn build(&self) -> RichTexts {
        self.inner.clone()
    }

    pub fn texts(&mut self, texts: Vec<RichText>) -> &mut Self {
        self.inner.texts = texts;
        self
    }
}

impl AsRef<RichTexts> for RichTexts {
    fn as_ref(&self) -> &RichTexts {
        self
    }
}

impl AsRef<RichTexts> for RichTextsBuilder {
    fn as_ref(&self) -> &RichTexts {
        &self.inner
    }
}
/// A spoiler rich text
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextSpoiler {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
}

impl RObject for RichTextSpoiler {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextSpoiler {}

impl RichTextSpoiler {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextSpoilerBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextSpoilerBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
}

#[doc(hidden)]
pub struct RichTextSpoilerBuilder {
    inner: RichTextSpoiler,
}
#[deprecated]
pub type RTDRichTextSpoilerBuilder = RichTextSpoilerBuilder;

impl RichTextSpoilerBuilder {
    pub fn build(&self) -> RichTextSpoiler {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextSpoiler> for RichTextSpoiler {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextSpoiler> for RichTextSpoilerBuilder {
    fn as_ref(&self) -> &RichTextSpoiler {
        &self.inner
    }
}

/// A date time
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextDateTime {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Unix time

    #[serde(default)]
    unix_time: i32,
    /// Formatting type
    #[serde(
        default,
        deserialize_with = "super::_common::nullable_object_or_default"
    )]
    formatting_type: DateTimeFormattingType,
}

impl RObject for RichTextDateTime {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextDateTime {}

impl RichTextDateTime {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextDateTimeBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextDateTimeBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn unix_time(&self) -> i32 {
        self.unix_time
    }
    pub fn formatting_type(&self) -> &DateTimeFormattingType {
        &self.formatting_type
    }
}

#[doc(hidden)]
pub struct RichTextDateTimeBuilder {
    inner: RichTextDateTime,
}
#[deprecated]
pub type RTDRichTextDateTimeBuilder = RichTextDateTimeBuilder;

impl RichTextDateTimeBuilder {
    pub fn build(&self) -> RichTextDateTime {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn unix_time(&mut self, unix_time: i32) -> &mut Self {
        self.inner.unix_time = unix_time;
        self
    }
    pub fn formatting_type<T: AsRef<DateTimeFormattingType>>(
        &mut self,
        formatting_type: T,
    ) -> &mut Self {
        self.inner.formatting_type = formatting_type.as_ref().clone();
        self
    }
}

impl AsRef<RichTextDateTime> for RichTextDateTime {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextDateTime> for RichTextDateTimeBuilder {
    fn as_ref(&self) -> &RichTextDateTime {
        &self.inner
    }
}

/// A mention
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextMention {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Username

    #[serde(default)]
    username: String,
}

impl RObject for RichTextMention {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextMention {}

impl RichTextMention {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextMentionBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextMentionBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn username(&self) -> &String {
        &self.username
    }
}

#[doc(hidden)]
pub struct RichTextMentionBuilder {
    inner: RichTextMention,
}
#[deprecated]
pub type RTDRichTextMentionBuilder = RichTextMentionBuilder;

impl RichTextMentionBuilder {
    pub fn build(&self) -> RichTextMention {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn username<T: AsRef<str>>(&mut self, username: T) -> &mut Self {
        self.inner.username = username.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextMention> for RichTextMention {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextMention> for RichTextMentionBuilder {
    fn as_ref(&self) -> &RichTextMention {
        &self.inner
    }
}

/// A hashtag
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextHashtag {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Hashtag

    #[serde(default)]
    hashtag: String,
}

impl RObject for RichTextHashtag {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextHashtag {}

impl RichTextHashtag {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextHashtagBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextHashtagBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn hashtag(&self) -> &String {
        &self.hashtag
    }
}

#[doc(hidden)]
pub struct RichTextHashtagBuilder {
    inner: RichTextHashtag,
}
#[deprecated]
pub type RTDRichTextHashtagBuilder = RichTextHashtagBuilder;

impl RichTextHashtagBuilder {
    pub fn build(&self) -> RichTextHashtag {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn hashtag<T: AsRef<str>>(&mut self, hashtag: T) -> &mut Self {
        self.inner.hashtag = hashtag.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextHashtag> for RichTextHashtag {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextHashtag> for RichTextHashtagBuilder {
    fn as_ref(&self) -> &RichTextHashtag {
        &self.inner
    }
}

/// A cashtag
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextCashtag {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Cashtag

    #[serde(default)]
    cashtag: String,
}

impl RObject for RichTextCashtag {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextCashtag {}

impl RichTextCashtag {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextCashtagBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextCashtagBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn cashtag(&self) -> &String {
        &self.cashtag
    }
}

#[doc(hidden)]
pub struct RichTextCashtagBuilder {
    inner: RichTextCashtag,
}
#[deprecated]
pub type RTDRichTextCashtagBuilder = RichTextCashtagBuilder;

impl RichTextCashtagBuilder {
    pub fn build(&self) -> RichTextCashtag {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn cashtag<T: AsRef<str>>(&mut self, cashtag: T) -> &mut Self {
        self.inner.cashtag = cashtag.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextCashtag> for RichTextCashtag {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextCashtag> for RichTextCashtagBuilder {
    fn as_ref(&self) -> &RichTextCashtag {
        &self.inner
    }
}

/// A bank card number
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextBankCardNumber {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Bank card number

    #[serde(default)]
    bank_card_number: String,
}

impl RObject for RichTextBankCardNumber {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextBankCardNumber {}

impl RichTextBankCardNumber {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextBankCardNumberBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextBankCardNumberBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn bank_card_number(&self) -> &String {
        &self.bank_card_number
    }
}

#[doc(hidden)]
pub struct RichTextBankCardNumberBuilder {
    inner: RichTextBankCardNumber,
}
#[deprecated]
pub type RTDRichTextBankCardNumberBuilder = RichTextBankCardNumberBuilder;

impl RichTextBankCardNumberBuilder {
    pub fn build(&self) -> RichTextBankCardNumber {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn bank_card_number<T: AsRef<str>>(&mut self, bank_card_number: T) -> &mut Self {
        self.inner.bank_card_number = bank_card_number.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextBankCardNumber> for RichTextBankCardNumber {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextBankCardNumber> for RichTextBankCardNumberBuilder {
    fn as_ref(&self) -> &RichTextBankCardNumber {
        &self.inner
    }
}

/// A ton address
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextTonAddress {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Address

    #[serde(default)]
    address: String,
}

impl RObject for RichTextTonAddress {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextTonAddress {}

impl RichTextTonAddress {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextTonAddressBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextTonAddressBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn address(&self) -> &String {
        &self.address
    }
}

#[doc(hidden)]
pub struct RichTextTonAddressBuilder {
    inner: RichTextTonAddress,
}
#[deprecated]
pub type RTDRichTextTonAddressBuilder = RichTextTonAddressBuilder;

impl RichTextTonAddressBuilder {
    pub fn build(&self) -> RichTextTonAddress {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn address<T: AsRef<str>>(&mut self, address: T) -> &mut Self {
        self.inner.address = address.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextTonAddress> for RichTextTonAddress {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextTonAddress> for RichTextTonAddressBuilder {
    fn as_ref(&self) -> &RichTextTonAddress {
        &self.inner
    }
}

/// A bot command
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextBotCommand {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Bot command

    #[serde(default)]
    bot_command: String,
}

impl RObject for RichTextBotCommand {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextBotCommand {}

impl RichTextBotCommand {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextBotCommandBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextBotCommandBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn bot_command(&self) -> &String {
        &self.bot_command
    }
}

#[doc(hidden)]
pub struct RichTextBotCommandBuilder {
    inner: RichTextBotCommand,
}
#[deprecated]
pub type RTDRichTextBotCommandBuilder = RichTextBotCommandBuilder;

impl RichTextBotCommandBuilder {
    pub fn build(&self) -> RichTextBotCommand {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn bot_command<T: AsRef<str>>(&mut self, bot_command: T) -> &mut Self {
        self.inner.bot_command = bot_command.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextBotCommand> for RichTextBotCommand {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextBotCommand> for RichTextBotCommandBuilder {
    fn as_ref(&self) -> &RichTextBotCommand {
        &self.inner
    }
}

/// A mention of a user by name
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextMentionName {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// User identifier

    #[serde(default)]
    user_id: i64,
}

impl RObject for RichTextMentionName {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextMentionName {}

impl RichTextMentionName {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextMentionNameBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextMentionNameBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn user_id(&self) -> i64 {
        self.user_id
    }
}

#[doc(hidden)]
pub struct RichTextMentionNameBuilder {
    inner: RichTextMentionName,
}
#[deprecated]
pub type RTDRichTextMentionNameBuilder = RichTextMentionNameBuilder;

impl RichTextMentionNameBuilder {
    pub fn build(&self) -> RichTextMentionName {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn user_id(&mut self, user_id: i64) -> &mut Self {
        self.inner.user_id = user_id;
        self
    }
}

impl AsRef<RichTextMentionName> for RichTextMentionName {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextMentionName> for RichTextMentionNameBuilder {
    fn as_ref(&self) -> &RichTextMentionName {
        &self.inner
    }
}

/// A custom emoji
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextCustomEmoji {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Identifier of the custom emoji

    #[serde(default)]
    custom_emoji_id: String,
    /// Alternative text

    #[serde(default)]
    alternative_text: String,
}

impl RObject for RichTextCustomEmoji {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextCustomEmoji {}

impl RichTextCustomEmoji {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextCustomEmojiBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextCustomEmojiBuilder { inner }
    }
    pub fn custom_emoji_id(&self) -> &String {
        &self.custom_emoji_id
    }
    pub fn alternative_text(&self) -> &String {
        &self.alternative_text
    }
}

#[doc(hidden)]
pub struct RichTextCustomEmojiBuilder {
    inner: RichTextCustomEmoji,
}
#[deprecated]
pub type RTDRichTextCustomEmojiBuilder = RichTextCustomEmojiBuilder;

impl RichTextCustomEmojiBuilder {
    pub fn build(&self) -> RichTextCustomEmoji {
        self.inner.clone()
    }
    pub fn custom_emoji_id(&mut self, custom_emoji_id: &String) -> &mut Self {
        self.inner.custom_emoji_id = custom_emoji_id.to_owned();
        self
    }
    pub fn alternative_text<T: AsRef<str>>(&mut self, alternative_text: T) -> &mut Self {
        self.inner.alternative_text = alternative_text.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextCustomEmoji> for RichTextCustomEmoji {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextCustomEmoji> for RichTextCustomEmojiBuilder {
    fn as_ref(&self) -> &RichTextCustomEmoji {
        &self.inner
    }
}

/// A mathematical expression
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextMathematicalExpression {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Expression

    #[serde(default)]
    expression: String,
}

impl RObject for RichTextMathematicalExpression {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextMathematicalExpression {}

impl RichTextMathematicalExpression {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextMathematicalExpressionBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextMathematicalExpressionBuilder { inner }
    }
    pub fn expression(&self) -> &String {
        &self.expression
    }
}

#[doc(hidden)]
pub struct RichTextMathematicalExpressionBuilder {
    inner: RichTextMathematicalExpression,
}
#[deprecated]
pub type RTDRichTextMathematicalExpressionBuilder = RichTextMathematicalExpressionBuilder;

impl RichTextMathematicalExpressionBuilder {
    pub fn build(&self) -> RichTextMathematicalExpression {
        self.inner.clone()
    }
    pub fn expression<T: AsRef<str>>(&mut self, expression: T) -> &mut Self {
        self.inner.expression = expression.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextMathematicalExpression> for RichTextMathematicalExpression {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextMathematicalExpression> for RichTextMathematicalExpressionBuilder {
    fn as_ref(&self) -> &RichTextMathematicalExpression {
        &self.inner
    }
}

/// A button
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextButton {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Button
    button: Box<InlineButton>,
}

impl RObject for RichTextButton {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextButton {}

impl RichTextButton {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextButtonBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextButtonBuilder { inner }
    }
    pub fn button(&self) -> &InlineButton {
        &self.button
    }
}

#[doc(hidden)]
pub struct RichTextButtonBuilder {
    inner: RichTextButton,
}
#[deprecated]
pub type RTDRichTextButtonBuilder = RichTextButtonBuilder;

impl RichTextButtonBuilder {
    pub fn build(&self) -> RichTextButton {
        self.inner.clone()
    }
    pub fn button<T: AsRef<InlineButton>>(&mut self, button: T) -> &mut Self {
        self.inner.button = Box::new(button.as_ref().clone());
        self
    }
}

impl AsRef<RichTextButton> for RichTextButton {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextButton> for RichTextButtonBuilder {
    fn as_ref(&self) -> &RichTextButton {
        &self.inner
    }
}

/// A diff of two rich texts
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextDiff {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Old text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    old_text: Box<RichText>,
}

impl RObject for RichTextDiff {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextDiff {}

impl RichTextDiff {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextDiffBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextDiffBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn old_text(&self) -> &Box<RichText> {
        &self.old_text
    }
}

#[doc(hidden)]
pub struct RichTextDiffBuilder {
    inner: RichTextDiff,
}
#[deprecated]
pub type RTDRichTextDiffBuilder = RichTextDiffBuilder;

impl RichTextDiffBuilder {
    pub fn build(&self) -> RichTextDiff {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn old_text<T: AsRef<Box<RichText>>>(&mut self, old_text: T) -> &mut Self {
        self.inner.old_text = old_text.as_ref().clone();
        self
    }
}

impl AsRef<RichTextDiff> for RichTextDiff {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextDiff> for RichTextDiffBuilder {
    fn as_ref(&self) -> &RichTextDiff {
        &self.inner
    }
}

/// A link to a richTexts object on the same web page
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RichTextReferenceLink {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Text

    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: Box<RichText>,
    /// Reference name

    #[serde(default)]
    reference_name: String,
    /// URL

    #[serde(default)]
    url: String,
}

impl RObject for RichTextReferenceLink {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl TDRichText for RichTextReferenceLink {}

impl RichTextReferenceLink {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> RichTextReferenceLinkBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        RichTextReferenceLinkBuilder { inner }
    }
    pub fn text(&self) -> &Box<RichText> {
        &self.text
    }
    pub fn reference_name(&self) -> &String {
        &self.reference_name
    }
    pub fn url(&self) -> &String {
        &self.url
    }
}

#[doc(hidden)]
pub struct RichTextReferenceLinkBuilder {
    inner: RichTextReferenceLink,
}
#[deprecated]
pub type RTDRichTextReferenceLinkBuilder = RichTextReferenceLinkBuilder;

impl RichTextReferenceLinkBuilder {
    pub fn build(&self) -> RichTextReferenceLink {
        self.inner.clone()
    }
    pub fn text<T: AsRef<Box<RichText>>>(&mut self, text: T) -> &mut Self {
        self.inner.text = text.as_ref().clone();
        self
    }
    pub fn reference_name<T: AsRef<str>>(&mut self, reference_name: T) -> &mut Self {
        self.inner.reference_name = reference_name.as_ref().to_string();
        self
    }
    pub fn url<T: AsRef<str>>(&mut self, url: T) -> &mut Self {
        self.inner.url = url.as_ref().to_string();
        self
    }
}

impl AsRef<RichTextReferenceLink> for RichTextReferenceLink {
    fn as_ref(&self) -> &Self {
        self
    }
}
impl AsRef<RichTextReferenceLink> for RichTextReferenceLinkBuilder {
    fn as_ref(&self) -> &RichTextReferenceLink {
        &self.inner
    }
}
