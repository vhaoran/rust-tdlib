use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::{TDInlineButton, ButtonStyle};
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InlineButton {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(skip_serializing_if = "RichText::_is_default")]
    text: RichText,
    #[serde(skip_serializing_if = "ButtonStyle::_is_default")]
    style: ButtonStyle,
    #[serde(skip_serializing_if = "InlineKeyboardButtonType::_is_default")]
    #[serde(rename(serialize = "type", deserialize = "type"))]
    button_type: InlineKeyboardButtonType,
}

impl RObject for InlineButton {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInlineButton for InlineButton {}

impl InlineButton {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> InlineButtonBuilder {
        let mut inner = InlineButton::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InlineButtonBuilder { inner }
    }
    pub fn text(&self) -> &RichText { &self.text }
    pub fn style(&self) -> &ButtonStyle { &self.style }
    pub fn button_type(&self) -> &InlineKeyboardButtonType { &self.button_type }
}

#[doc(hidden)]
pub struct InlineButtonBuilder { inner: InlineButton }

#[deprecated]
pub type RTDInlineButtonBuilder = InlineButtonBuilder;

impl InlineButtonBuilder {
    pub fn build(&self) -> InlineButton { self.inner.clone() }
    pub fn text<T: AsRef<RichText>>(&mut self, v: T) -> &mut Self {
        self.inner.text = v.as_ref().clone(); self
    }
    pub fn style<T: AsRef<ButtonStyle>>(&mut self, v: T) -> &mut Self {
        self.inner.style = v.as_ref().clone(); self
    }
    pub fn button_type<T: AsRef<InlineKeyboardButtonType>>(&mut self, v: T) -> &mut Self {
        self.inner.button_type = v.as_ref().clone(); self
    }
}

impl AsRef<InlineButton> for InlineButton { fn as_ref(&self) -> &InlineButton { self } }
impl AsRef<InlineButton> for InlineButtonBuilder { fn as_ref(&self) -> &InlineButton { &self.inner } }
