use std::fmt::Debug;

use crate::types::_common::RObject;

pub trait TDInputPageBlock: Debug + RObject {}
pub trait TDRichMessageSource: Debug + RObject {}
pub trait TDInputRichMessage: Debug + RObject {}
pub trait TDRichMessage: Debug + RObject {}
pub trait TDInputRichMessageMedia: Debug + RObject {}
pub trait TDInputPageBlockListItem: Debug + RObject {}
pub trait TDInputAnimation: Debug + RObject {}
pub trait TDInputAudio: Debug + RObject {}
pub trait TDInputDocument: Debug + RObject {}
pub trait TDInputPhoto: Debug + RObject {}
pub trait TDInputVideo: Debug + RObject {}
pub trait TDInputVoiceNote: Debug + RObject {}
pub trait TDButtonStyle: Debug + RObject {}
pub trait TDInlineButton: Debug + RObject {}

impl<'a, T: TDInputPageBlock> TDInputPageBlock for &'a T {}
impl<'a, T: TDInputPageBlock> TDInputPageBlock for &'a mut T {}
impl<'a, T: TDRichMessageSource> TDRichMessageSource for &'a T {}
impl<'a, T: TDRichMessageSource> TDRichMessageSource for &'a mut T {}
impl<'a, T: TDInputRichMessage> TDInputRichMessage for &'a T {}
impl<'a, T: TDInputRichMessage> TDInputRichMessage for &'a mut T {}
impl<'a, T: TDRichMessage> TDRichMessage for &'a T {}
impl<'a, T: TDRichMessage> TDRichMessage for &'a mut T {}
impl<'a, T: TDInputRichMessageMedia> TDInputRichMessageMedia for &'a T {}
impl<'a, T: TDInputRichMessageMedia> TDInputRichMessageMedia for &'a mut T {}
impl<'a, T: TDInputPageBlockListItem> TDInputPageBlockListItem for &'a T {}
impl<'a, T: TDInputPageBlockListItem> TDInputPageBlockListItem for &'a mut T {}
impl<'a, T: TDInputAnimation> TDInputAnimation for &'a T {}
impl<'a, T: TDInputAnimation> TDInputAnimation for &'a mut T {}
impl<'a, T: TDInputAudio> TDInputAudio for &'a T {}
impl<'a, T: TDInputAudio> TDInputAudio for &'a mut T {}
impl<'a, T: TDInputDocument> TDInputDocument for &'a T {}
impl<'a, T: TDInputDocument> TDInputDocument for &'a mut T {}
impl<'a, T: TDInputPhoto> TDInputPhoto for &'a T {}
impl<'a, T: TDInputPhoto> TDInputPhoto for &'a mut T {}
impl<'a, T: TDInputVideo> TDInputVideo for &'a T {}
impl<'a, T: TDInputVideo> TDInputVideo for &'a mut T {}
impl<'a, T: TDInputVoiceNote> TDInputVoiceNote for &'a T {}
impl<'a, T: TDInputVoiceNote> TDInputVoiceNote for &'a mut T {}
impl<'a, T: TDButtonStyle> TDButtonStyle for &'a T {}
impl<'a, T: TDButtonStyle> TDButtonStyle for &'a mut T {}
impl<'a, T: TDInlineButton> TDInlineButton for &'a T {}
impl<'a, T: TDInlineButton> TDInlineButton for &'a mut T {}

mod input_animation;
mod input_audio;
mod input_document;
mod input_photo;
mod input_video;
mod input_voice_note;
mod button_style;
mod inline_button;
mod input_page_block_list_item;
mod input_page_block;
mod rich_message_source;
mod input_rich_message_media;
mod input_rich_message;
mod rich_message;
mod input_message_rich_message;
mod message_rich_message;

pub use input_animation::*;
pub use input_audio::*;
pub use input_document::*;
pub use input_photo::*;
pub use input_video::*;
pub use input_voice_note::*;
pub use button_style::*;
pub use inline_button::*;
pub use input_page_block_list_item::*;
pub use input_page_block::*;
pub use rich_message_source::*;
pub use input_rich_message_media::*;
pub use input_rich_message::*;
pub use rich_message::*;
pub use input_message_rich_message::*;
pub use message_rich_message::*;