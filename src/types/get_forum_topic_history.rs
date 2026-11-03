use crate::errors::Result;
use crate::types::*;
use uuid::Uuid;

/// Returns information about a message
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetForumTopicHistory {
    #[doc(hidden)]
    #[serde(rename(serialize = "@extra", deserialize = "@extra"))]
    extra: Option<String>,
    #[serde(rename(serialize = "@client_id", deserialize = "@client_id"))]
    client_id: Option<i32>,

    #[serde(default)]
    chat_id: i64,
    #[serde(default)]
    forum_topic_id: i64,

    /// int53 	from_message_id_
    /// Identifier of the message starting from which history must be fetched;
    /// use 0 to get results from the last message.
    #[serde(default)]
    from_message_id: i64,
    /// int32 	offset_
    //  Specify 0 to get results from exactly the message from_message_id or a negative number from -99 to -1 to get additionally -offset newer messages.int32 	offset_
    //
    #[serde(default)]
    offset: i32,

    /// int32 	limit_
    /// The maximum number of messages to be returned; must be positive and can't be greater than 100. If the offset is negative, then the limit must be greater than or equal to -offset. For optimal performance, the number of returned messages is chosen by TDLib and can be smaller than the specified limit.
    #[serde(default)]
    limit: i32,

    #[serde(rename(serialize = "@type"))]
    td_type: String,
}

impl RObject for GetForumTopicHistory {
    #[doc(hidden)]
    fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }
    #[doc(hidden)]
    fn client_id(&self) -> Option<i32> {
        self.client_id
    }
}

impl RFunction for GetForumTopicHistory {}

impl GetForumTopicHistory {
    pub fn from_json<S: AsRef<str>>(json: S) -> Result<Self> {
        Ok(serde_json::from_str(json.as_ref())?)
    }
    pub fn builder() -> GetForumTopicHistoryBuilder {
        let mut inner = GetForumTopicHistory::default();
        inner.extra = Some(Uuid::new_v4().to_string());

        inner.td_type = "GetForumTopicHistory".to_string();

        GetForumTopicHistoryBuilder { inner }
    }

    pub fn chat_id(&self) -> i64 {
        self.chat_id
    }

    pub fn forum_topic_id(&self) -> i64 {
        self.forum_topic_id
    }
    pub fn from_message_id(&self) -> i64 {
        self.from_message_id
    }
    pub fn offset(&self) -> i32 {
        self.offset
    }
}

#[doc(hidden)]
pub struct GetForumTopicHistoryBuilder {
    inner: GetForumTopicHistory,
}

#[deprecated]
pub type RTDGetForumTopicHistoryBuilder = GetForumTopicHistoryBuilder;

impl GetForumTopicHistoryBuilder {
    pub fn build(&self) -> GetForumTopicHistory {
        self.inner.clone()
    }

    pub fn chat_id(&mut self, chat_id: i64) -> &mut Self {
        self.inner.chat_id = chat_id;
        self
    }

    pub fn forum_topic_id(&mut self, forum_topic_id: i64) -> &mut Self {
        self.inner.forum_topic_id = forum_topic_id;
        self
    }
    pub fn from_message_id(&mut self, from_message_id: i64) -> &mut Self {
        self.inner.from_message_id = from_message_id;
        self
    }
    pub fn offset(&mut self, offset: i32) -> &mut Self {
        self.inner.offset = offset;
        self
    }
    pub fn limit(&mut self, limit: i32) -> &mut Self {
        self.inner.limit = limit;
        self
    }
}

impl AsRef<GetForumTopicHistory> for GetForumTopicHistory {
    fn as_ref(&self) -> &GetForumTopicHistory {
        self
    }
}

impl AsRef<GetForumTopicHistory> for GetForumTopicHistoryBuilder {
    fn as_ref(&self) -> &GetForumTopicHistory {
        &self.inner
    }
}
