use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDButtonStyle;
use uuid::Uuid;

/// Describes style of a button

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "@type")]
pub enum ButtonStyle {
    #[doc(hidden)]
    _Default,
    /// The button has the default style
    #[serde(rename = "buttonStyleDefault")]
    Default(ButtonStyleDefault),
    /// The button has a dark blue color
    #[serde(rename = "buttonStylePrimary")]
    Primary(ButtonStylePrimary),
    /// The button has a red color
    #[serde(rename = "buttonStyleDanger")]
    Danger(ButtonStyleDanger),
    /// The button has a green color
    #[serde(rename = "buttonStyleSuccess")]
    Success(ButtonStyleSuccess),
    /// The button must be shown as a link
    #[serde(rename = "buttonStyleLink")]
    Link(ButtonStyleLink),
}

impl Default for ButtonStyle {
    fn default() -> Self { ButtonStyle::_Default }
}

impl ButtonStyle {
    pub fn _is_default(&self) -> bool {
        matches!(self, ButtonStyle::_Default)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ButtonStyleDefault {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
}
impl RObject for ButtonStyleDefault {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDButtonStyle for ButtonStyleDefault {}
impl ButtonStyleDefault {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> ButtonStyleDefaultBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        ButtonStyleDefaultBuilder { inner }
    }
}
#[doc(hidden)]
pub struct ButtonStyleDefaultBuilder { inner: ButtonStyleDefault }
#[deprecated] pub type RTDButtonStyleDefaultBuilder = ButtonStyleDefaultBuilder;
impl ButtonStyleDefaultBuilder {
    pub fn build(&self) -> ButtonStyleDefault { self.inner.clone() }
}
impl AsRef<ButtonStyleDefault> for ButtonStyleDefault { fn as_ref(&self) -> &Self { self } }
impl AsRef<ButtonStyleDefault> for ButtonStyleDefaultBuilder { fn as_ref(&self) -> &ButtonStyleDefault { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ButtonStylePrimary {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
}
impl RObject for ButtonStylePrimary {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDButtonStyle for ButtonStylePrimary {}
impl ButtonStylePrimary {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> ButtonStylePrimaryBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        ButtonStylePrimaryBuilder { inner }
    }
}
#[doc(hidden)]
pub struct ButtonStylePrimaryBuilder { inner: ButtonStylePrimary }
#[deprecated] pub type RTDButtonStylePrimaryBuilder = ButtonStylePrimaryBuilder;
impl ButtonStylePrimaryBuilder { pub fn build(&self) -> ButtonStylePrimary { self.inner.clone() } }
impl AsRef<ButtonStylePrimary> for ButtonStylePrimary { fn as_ref(&self) -> &Self { self } }
impl AsRef<ButtonStylePrimary> for ButtonStylePrimaryBuilder { fn as_ref(&self) -> &ButtonStylePrimary { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ButtonStyleDanger {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
}
impl RObject for ButtonStyleDanger {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDButtonStyle for ButtonStyleDanger {}
impl ButtonStyleDanger {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> ButtonStyleDangerBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        ButtonStyleDangerBuilder { inner }
    }
}
#[doc(hidden)]
pub struct ButtonStyleDangerBuilder { inner: ButtonStyleDanger }
#[deprecated] pub type RTDButtonStyleDangerBuilder = ButtonStyleDangerBuilder;
impl ButtonStyleDangerBuilder { pub fn build(&self) -> ButtonStyleDanger { self.inner.clone() } }
impl AsRef<ButtonStyleDanger> for ButtonStyleDanger { fn as_ref(&self) -> &Self { self } }
impl AsRef<ButtonStyleDanger> for ButtonStyleDangerBuilder { fn as_ref(&self) -> &ButtonStyleDanger { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ButtonStyleSuccess {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
}
impl RObject for ButtonStyleSuccess {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDButtonStyle for ButtonStyleSuccess {}
impl ButtonStyleSuccess {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> ButtonStyleSuccessBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        ButtonStyleSuccessBuilder { inner }
    }
}
#[doc(hidden)]
pub struct ButtonStyleSuccessBuilder { inner: ButtonStyleSuccess }
#[deprecated] pub type RTDButtonStyleSuccessBuilder = ButtonStyleSuccessBuilder;
impl ButtonStyleSuccessBuilder { pub fn build(&self) -> ButtonStyleSuccess { self.inner.clone() } }
impl AsRef<ButtonStyleSuccess> for ButtonStyleSuccess { fn as_ref(&self) -> &Self { self } }
impl AsRef<ButtonStyleSuccess> for ButtonStyleSuccessBuilder { fn as_ref(&self) -> &ButtonStyleSuccess { &self.inner } }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ButtonStyleLink {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
}
impl RObject for ButtonStyleLink {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}
impl TDButtonStyle for ButtonStyleLink {}
impl ButtonStyleLink {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> { Ok(serde_json::from_str(json.as_ref())?) }
    pub fn builder() -> ButtonStyleLinkBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        ButtonStyleLinkBuilder { inner }
    }
}
#[doc(hidden)]
pub struct ButtonStyleLinkBuilder { inner: ButtonStyleLink }
#[deprecated] pub type RTDButtonStyleLinkBuilder = ButtonStyleLinkBuilder;
impl ButtonStyleLinkBuilder { pub fn build(&self) -> ButtonStyleLink { self.inner.clone() } }
impl AsRef<ButtonStyleLink> for ButtonStyleLink { fn as_ref(&self) -> &Self { self } }
impl AsRef<ButtonStyleLink> for ButtonStyleLinkBuilder { fn as_ref(&self) -> &ButtonStyleLink { &self.inner } }