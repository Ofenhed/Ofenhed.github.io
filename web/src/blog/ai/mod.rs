pub mod not_even_stupid;
pub mod videos;
pub mod what_are_llms;

pub(crate) use not_even_stupid::*;
pub(crate) use videos::*;
pub(crate) use what_are_llms::*;

use crate::blog::BlogEntryHandler;

pub(crate) fn with_ai_blogs<B: BlogEntryHandler>(mut b: B) -> (impl Iterator<Item = B::Result>, B) {
    let entries = [b.with_blog::<NotEvenStupid>(), b.with_blog::<WhatAreLLMs>()].into_iter();
    let (videos, b) = with_video_blogs(b);
    (entries.chain(videos), b)
}
