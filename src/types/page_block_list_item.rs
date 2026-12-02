use crate::errors::Result;
use crate::types::*;
use uuid::Uuid;

/// Describes an item of a list page block
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PageBlockListItem {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// Item label

    #[serde(default)]
    label: String,
    /// Item blocks

    #[serde(default)]
    blocks: Vec<PageBlock>,
    /// True, if the item has a checkbox

    #[serde(default)]
    has_checkbox: bool,
    /// True, if the checkbox is checked. Ignored if has_checkbox is false

    #[serde(default)]
    is_checked: bool,
    /// The value of the checkbox or item number, depending on the page block type

    #[serde(default)]
    value: i32,
    /// Type of the list item, e.g., "bullet", "number", "checkbox", "unchecked", "checked"

    #[serde(default, rename(serialize = "type", deserialize = "type"))]
    type_: String,
}

impl RObject for PageBlockListItem {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl PageBlockListItem {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> PageBlockListItemBuilder {
        let mut inner = PageBlockListItem::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        PageBlockListItemBuilder { inner }
    }

    pub fn label(&self) -> &String {
        &self.label
    }

    pub fn blocks(&self) -> &Vec<PageBlock> {
        &self.blocks
    }

    pub fn has_checkbox(&self) -> bool {
        self.has_checkbox
    }

    pub fn is_checked(&self) -> bool {
        self.is_checked
    }

    pub fn value(&self) -> i32 {
        self.value
    }

    pub fn type_(&self) -> &String {
        &self.type_
    }
}

#[doc(hidden)]
pub struct PageBlockListItemBuilder {
    inner: PageBlockListItem,
}

#[deprecated]
pub type RTDPageBlockListItemBuilder = PageBlockListItemBuilder;

impl PageBlockListItemBuilder {
    pub fn build(&self) -> PageBlockListItem {
        self.inner.clone()
    }

    pub fn label<T: AsRef<str>>(&mut self, label: T) -> &mut Self {
        self.inner.label = label.as_ref().to_string();
        self
    }

    pub fn blocks(&mut self, blocks: Vec<PageBlock>) -> &mut Self {
        self.inner.blocks = blocks;
        self
    }

    pub fn has_checkbox(&mut self, has_checkbox: bool) -> &mut Self {
        self.inner.has_checkbox = has_checkbox;
        self
    }

    pub fn is_checked(&mut self, is_checked: bool) -> &mut Self {
        self.inner.is_checked = is_checked;
        self
    }

    pub fn value(&mut self, value: i32) -> &mut Self {
        self.inner.value = value;
        self
    }

    pub fn type_<T: AsRef<str>>(&mut self, type_: T) -> &mut Self {
        self.inner.type_ = type_.as_ref().to_string();
        self
    }
}

impl AsRef<PageBlockListItem> for PageBlockListItem {
    fn as_ref(&self) -> &PageBlockListItem {
        self
    }
}

impl AsRef<PageBlockListItem> for PageBlockListItemBuilder {
    fn as_ref(&self) -> &PageBlockListItem {
        &self.inner
    }
}