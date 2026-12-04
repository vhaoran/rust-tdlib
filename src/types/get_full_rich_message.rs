use crate::errors::Result;
use crate::types::*;
use uuid::Uuid;

/// 返回富消息的完整版本；会向服务器发起真实请求，不是离线方法
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetFullRichMessage {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,
    /// 消息所属的聊天标识

    #[serde(default)]
    chat_id: i64,
    /// 需要获取完整版本的消息标识，必须是服务器消息

    #[serde(default)]
    message_id: i64,

    #[serde(rename(serialize = "@type"))]
    td_type: String,
}

impl RObject for GetFullRichMessage {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl RFunction for GetFullRichMessage {}

impl GetFullRichMessage {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> GetFullRichMessageBuilder {
        let mut inner = GetFullRichMessage::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        inner.td_type = "getFullRichMessage".to_string();

        GetFullRichMessageBuilder { inner }
    }

    pub fn chat_id(&self) -> i64 {
        self.chat_id
    }

    pub fn message_id(&self) -> i64 {
        self.message_id
    }
}

#[doc(hidden)]
pub struct GetFullRichMessageBuilder {
    inner: GetFullRichMessage,
}

#[deprecated]
pub type RTDGetFullRichMessageBuilder = GetFullRichMessageBuilder;

impl GetFullRichMessageBuilder {
    pub fn build(&self) -> GetFullRichMessage {
        self.inner.clone()
    }

    pub fn chat_id(&mut self, chat_id: i64) -> &mut Self {
        self.inner.chat_id = chat_id;
        self
    }

    pub fn message_id(&mut self, message_id: i64) -> &mut Self {
        self.inner.message_id = message_id;
        self
    }
}

impl AsRef<GetFullRichMessage> for GetFullRichMessage {
    fn as_ref(&self) -> &GetFullRichMessage {
        self
    }
}

impl AsRef<GetFullRichMessage> for GetFullRichMessageBuilder {
    fn as_ref(&self) -> &GetFullRichMessage {
        &self.inner
    }
}

mod t {
    // 校验请求体的序列化结果：@type、@extra 必须存在，否则 make_request 无法关联响应
    #[test]
    fn test_get_full_rich_message_builder() {
        use crate::types::_common::RFunction;
        use crate::types::GetFullRichMessage;

        let req = GetFullRichMessage::builder()
            .chat_id(1234567)
            .message_id(89)
            .build();
        let json = req.to_json().unwrap();
        println!("--------request {json} --------");

        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["@type"], "getFullRichMessage");
        assert!(v["@extra"].as_str().is_some_and(|s| !s.is_empty()));
        assert_eq!(v["chat_id"], 1234567);
        assert_eq!(v["message_id"], 89);
    }

    // 回放服务端返回的完整富消息，覆盖表格、思考块与可空字段
    #[test]
    fn test_full_rich_message_deserialize() {
        use crate::types::RichMessage;

        let s = r#"
{
  "@type": "richMessage",
  "blocks": [
    {
      "@type": "pageBlockTitle",
      "title": {"@type": "richTextPlain", "text": "标题"}
    },
    {
      "@type": "pageBlockParagraph",
      "text": {"@type": "richTexts", "texts": [
        {"@type": "richTextPlain", "text": "正文"},
        {"@type": "richTextBold", "text": {"@type": "richTextPlain", "text": "加粗"}}
      ]}
    },
    {
      "@type": "pageBlockThinking",
      "text": {"@type": "richTextPlain", "text": "思考过程"}
    },
    {
      "@type": "pageBlockTable",
      "caption": {"@type": "richTextPlain", "text": "表格"},
      "cells": [[
        {"@type": "pageBlockTableCell", "text": {"@type": "richTextPlain", "text": "A"},
         "is_header": true, "colspan": 1, "rowspan": 1,
         "align": {"@type": "pageBlockHorizontalAlignmentLeft"},
         "valign": {"@type": "pageBlockVerticalAlignmentTop"}},
        {"@type": "pageBlockTableCell", "text": {"@type": "richTextPlain", "text": "B"},
         "is_header": true, "colspan": 1, "rowspan": 1,
         "align": {"@type": "pageBlockHorizontalAlignmentCenter"},
         "valign": {"@type": "pageBlockVerticalAlignmentMiddle"}}
      ]],
      "is_bordered": true,
      "is_striped": false,
      "is_compact": true
    },
    {
      "@type": "pageBlockChatLink",
      "title": "群",
      "photo": null,
      "username": "whr",
      "accent_color_id": 3
    }
  ],
  "is_rtl": false,
  "is_full": true,
  "@extra": "3845d607-421d-475f-b0cb-14f4f10fa64f",
  "@client_id": 1
}
"#;
        let r = RichMessage::from_json(s);
        println!("--------{r:#?}--------");
        let r = r.unwrap();
        assert_eq!(r.blocks().len(), 5);
        assert!(r.is_full());
        assert!(!r.is_rtl());
    }
}
