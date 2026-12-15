use crate::{
    blog::{
        BlogEntryHandler, BlogHolder,
        metadata::{BlogEntry, Tag, date},
    },
    third_party::{YouTube, youtube},
};
use chrono::{DateTime, Utc};
use leptos::prelude::*;
use leptos_router::{LazyRoute, lazy_route};
use std::iter;

#[derive(Clone, Copy)]
pub(crate) struct PersonalAiCost;

pub(super) fn with_video_blogs<B: BlogEntryHandler>(
    mut b: B,
) -> (impl Iterator<Item = B::Result>, B) {
    (iter::once(b.with_blog::<PersonalAiCost>()), b)
}

impl BlogEntry for PersonalAiCost {
    const UID: u32 = 8;

    const PUBLISH_DATE: DateTime<Utc> = date(2026, 12, 15);

    const TITLE: &'static str = "What AI usage will cost you professionally";
    const DESCRIPTION: &'static str =
        "What happens to you when you replace programming with code reviews?";

    const TAGS: &'static [Tag] = &[Tag::Ai, Tag::Skills, Tag::Videos];
}

#[lazy_route]
impl LazyRoute for PersonalAiCost {
    fn data() -> Self {
        Self
    }

    fn view(this: Self) -> AnyView {
        view! {
            <BlogHolder blog=&this>
                <YouTube video=youtube!("tqAangiY0FE") />
                <p>
                    {PersonalAiCost::DESCRIPTION}
                    " We know that our brains physically change with use, in a similar way to muscles, it's a phenomenon called "
                    <a href="https://en.wikipedia.org/wiki/Neuroplasticity">"neuroplasticity"</a>
                    ". Shortly, parts of our brain that we don't use will loose function. When your job transforms from doing to reviewing, what will that do to your understanding? Would you even notice the loss? Whatever you think the answer is, I urge you to watch this video."
                </p>
            </BlogHolder>
        }
        .into_any()
    }
}
