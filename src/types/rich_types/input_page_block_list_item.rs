use crate::errors::Result;
use crate::types::*;
use crate::types::rich_types::TDInputPageBlockListItem;
use uuid::Uuid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputPageBlockListItem {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    #[serde(default)]
    blocks: Vec<InputPageBlock>,
    #[serde(default)]
    has_checkbox: bool,
    #[serde(default)]
    is_checked: bool,
    #[serde(default)]
    value: i32,
    #[serde(default)]
    #[serde(rename(serialize = "type", deserialize = "type"))]
    item_type: String,
}

impl RObject for InputPageBlockListItem {
    #[doc(hidden)] fn extra(&self) -> Option<&str> { self.extra.as_deref() }
    #[doc(hidden)] fn client_id(&self) -> Option<i32> { self.client_id }
}

impl TDInputPageBlockListItem for InputPageBlockListItem {}

impl InputPageBlockListItem {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> InputPageBlockListItemBuilder {
        let mut inner = Self::default();
        inner.extra = Some(Uuid::new_v4().to_string());
        InputPageBlockListItemBuilder { inner }
    }
    pub fn blocks(&self) -> &Vec<InputPageBlock> { &self.blocks }
    pub fn has_checkbox(&self) -> bool { self.has_checkbox }
    pub fn is_checked(&self) -> bool { self.is_checked }
    pub fn value(&self) -> i32 { self.value }
    pub fn item_type(&self) -> &String { &self.item_type }
}

#[doc(hidden)]
pub struct InputPageBlockListItemBuilder { inner: InputPageBlockListItem }

#[deprecated]
pub type RTDInputPageBlockListItemBuilder = InputPageBlockListItemBuilder;

impl InputPageBlockListItemBuilder {
    pub fn build(&self) -> InputPageBlockListItem { self.inner.clone() }
    pub fn blocks(&mut self, v: Vec<InputPageBlock>) -> &mut Self { self.inner.blocks = v; self }
    pub fn has_checkbox(&mut self, v: bool) -> &mut Self { self.inner.has_checkbox = v; self }
    pub fn is_checked(&mut self, v: bool) -> &mut Self { self.inner.is_checked = v; self }
    pub fn value(&mut self, v: i32) -> &mut Self { self.inner.value = v; self }
    pub fn item_type<T: AsRef<str>>(&mut self, v: T) -> &mut Self {
        self.inner.item_type = v.as_ref().to_string(); self
    }
}

impl AsRef<InputPageBlockListItem> for InputPageBlockListItem { fn as_ref(&self) -> &Self { self } }
impl AsRef<InputPageBlockListItem> for InputPageBlockListItemBuilder { fn as_ref(&self) -> &InputPageBlockListItem { &self.inner } }
