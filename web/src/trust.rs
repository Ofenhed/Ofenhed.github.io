use crate::helpers::{
    BoxType, Locale, idle_preload, intersperse, into_static_str, lang_tag, once_by_type,
};
use leptos::{attr, ev, prelude::*, tachys::html::class};
use leptos_meta::Style;
use std::{iter, sync::Arc};
use strum::{EnumString, IntoStaticStr, VariantArray};

use leptos_router::{LazyRoute, lazy_route};

#[derive(Clone, Copy)]
pub(crate) struct MyTrust;
#[derive(Clone, Copy)]
pub(crate) struct WhyTrust;

#[cfg_attr(debug_assertions, derive(Debug))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, IntoStaticStr, VariantArray, EnumString)]
#[strum(serialize_all = "kebab-case")]
pub enum Tag {
    Shopping,
    Information,
    Environmental,
    Health,
    Tech,
}

struct Recommendation {
    url: &'static str,
    title: &'static str,
    tags: &'static [Tag],
    lang: Locale,
    view: AnyView,
    width: Option<&'static str>,
    height: Option<&'static str>,
}

impl Recommendation {
    fn new(
        url: &'static str,
        title: &'static str,
        tags: &'static [Tag],
        lang: Locale,
        view: impl IntoView,
    ) -> Self {
        Self {
            url,
            title,
            tags,
            lang,
            view: view.into_view().into_any(),
            width: None,
            height: None,
        }
    }
}

impl Recommendation {
    fn width(mut self, w: &'static str) -> Self {
        self.width = Some(w);
        self
    }
    fn height(mut self, h: &'static str) -> Self {
        self.height = Some(h);
        self
    }
}

fn recommendations() -> impl Iterator<Item = Recommendation> {
    let mut rec = [
        Recommendation::new(
            "https://consumerrights.wiki/w/Main_Page",
            "Consumer Rights Wiki",
            &[Tag::Shopping, Tag::Information, Tag::Tech],
            Locale::EnglishSimplified,
            move || {
                view! {
                    "A wiki covering companies with scummy practices. Well worth a look before you buy something."
                }
            },
        ),
        Recommendation::new(
            "https://www.slattergubben.se/lang-SV/produkter/kopa-lie/nordic",
            "Slåttergubben Nordic",
            &[Tag::Shopping, Tag::Environmental, Tag::Health],
            Locale::Swedish,
            move || view! { "Ett fantastiskt alternativ till att gräsklippare" },
        ),
        Recommendation::new(
            "https://getrockwell.com/products/rockwell-6s-safety-razor",
            "Rockwell 6S",
            &[Tag::Shopping, Tag::Environmental],
            Locale::EnglishSimplified,
            move || {
                view! {
                    "An adjustable safety razor that will likely survive you. Seemingly expensive upfront, but cheaper and better in the long run."
                }
            },
        ),
        Recommendation::new(
            "https://frame.work/",
            "Framework",
            &[Tag::Shopping, Tag::Environmental, Tag::Tech],
            Locale::EnglishSimplified,
            move || view! { "Computers built to be yours" },
        ),
        Recommendation::new(
            "https://zsa.io/voyager",
            "ZSA Voyager",
            &[Tag::Shopping, Tag::Tech],
            Locale::EnglishSimplified,
            move || {
                view! {
                    "An increadibly comfortable ergonomic keyboard."
                    <div {..BoxType::Warning
                        .attr()}>"Note that it comes with a steep learning curve."</div>
                }
            },
        ),
        Recommendation::new(
            "https://inet.se",
            "inet",
            &[Tag::Shopping, Tag::Tech],
            Locale::EnglishSimplified,
            move || view! { "Svensk onlinebutik som jag bara har bra erfarenheter av. De har även fysiska butiker." },
        ),
        Recommendation::new(
            "",
            "Eat well with HelloFeces",
            &[Tag::Health],
            Locale::EnglishSimplified,
            move || {
                view! {
                    "EatShit is a subscription service that sends you plastic with something that's technically edible inside, and only a small 90% minority of what you pay goes to marketing."
                }
            },
        ),
        Recommendation::new(
            "",
            "Get fat with ButterHealth",
            &[Tag::Health],
            Locale::EnglishSimplified,
            move || {
                view! {
                    "ButterHealth connects you with butter from all over the world, then leaks your fat to ad companies."
                }
            },
        ),
    ];
    rec.sort_unstable_by_key(|x| x.title.to_ascii_lowercase());
    rec.into_iter()
}

#[component]
fn FilterRadio(
    #[prop(into)] mut name: Oco<'static, str>,
    #[prop(into)] mut label: Oco<'static, str>,
) -> impl IntoView {
    #[derive(Clone)]
    struct FilterRadioState(ArcRwSignal<Vec<(Oco<'static, str>, [ArcRwSignal<bool>; 4])>>);
    let state = once_by_type(
        true,
        || (FilterRadioState(ArcRwSignal::new(vec![])), None),
        |FilterRadioState(state)| state,
    );

    name.upgrade_inplace();
    label.upgrade_inplace();
    let [is_none_1, is_none_2, is_include, is_exclude]: [RwSignal<bool>; 4] = {
        let mut this = None;
        let mut elems = state.write();
        for (elem_name, state) in elems.iter() {
            if elem_name == &name {
                this = Some(state.clone().map(Into::into));
                elems.untrack();
                break;
            }
        }
        this.unwrap_or_else(|| {
            let new = [true, false, false, false].clone().map(ArcRwSignal::new);
            elems.push((name.clone(), new.clone()));
            new.map(Into::into)
        })
    };
    view! {
        <div class="filter-radio">
            <div>
                <label>
                    <input
                        name=name.clone()
                        type="radio"
                        value=""
                        bind:checked=is_none_1
                        checked=is_none_1
                    />
                    {label.clone()}
                </label>
                <label>
                    <input name=name.clone() type="radio" value="include" bind:checked=is_include />
                    {label.clone()}
                </label>
                <label>
                    <input name=name.clone() type="radio" value="" bind:checked=is_none_2 />
                    {label.clone()}
                </label>
                <label>
                    <input name=name type="radio" value="exclude" bind:checked=is_exclude />
                    {label}
                </label>
            </div>
        </div>
    }
}

#[lazy_route]
impl LazyRoute for MyTrust {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        idle_preload::<WhyTrust>();
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Filter {
            None,
            Include,
            Exclude,
        }
        fn next_state(signal: RwSignal<Filter>) {
            let mut filter = signal.write();
            *filter = match *filter {
                Filter::None => Filter::Include,
                Filter::Include => Filter::Exclude,
                Filter::Exclude => Filter::None,
            };
        }
        let tag_filter = Signal::stored({
            let mut v = Tag::VARIANTS
                .into_iter()
                .enumerate()
                .map(|(idx, tag)| (idx, *tag, RwSignal::new(Filter::None)))
                .collect::<Vec<_>>();
            v.sort_by_cached_key(|(_, tag, _)| into_static_str(*tag));
            v
        });
        //let lang = RwSignal::new(None);
        let [included, excluded] = [Filter::Include, Filter::Exclude].map(|want| {
            move || {
                tag_filter
                    .get()
                    .iter()
                    .filter_map(move |(_idx, tag, f)| (f.get() == want).then(move || *tag))
                    .collect::<Vec<_>>()
            }
        });
        fn tag_classes(tags: &[Tag]) -> impl attr::Attribute {
            let mut ret = String::new();
            ret.extend(
                Tag::VARIANTS
                    .into_iter()
                    .enumerate()
                    .filter_map(|(idx, tag)| {
                        tags.iter()
                            .find(|x| *x == tag)
                            .and_then(move |_| Some(format!("tag{idx} ")))
                    }),
            );
            class::class(ret)
        }
        let [transition_in, transition_out] = [false, true].map(
            |out| {
                let transition = " calc(var(--default-transition-duration)/2)";
                let (offset_in, offset_out) = if out {
                    (transition, "")
                } else {
                    ("", transition)
                };
                //let delayed_props = ["height", "padding-top", "padding-bottom", "min-height"];
                let delayed_props = ["transform", "opacity"];
                let delayed_props = delayed_props.map(|p| format!("{p} calc(var(--default-transition-duration)/2) var(--default-transition-timing){offset_out}"));
                Oco::Owned(intersperse(iter::once(format!("--element-transition:all calc(var(--default-transition-duration)/2) var(--default-transition-timing){offset_in}")).chain(delayed_props.into_iter()), ",").collect::<String>())
        });
        let hidden_container = ["opacity:0", "--space:0", "height:0", "width:0px"]
            .into_iter()
            .map(Oco::Borrowed)
            .chain(iter::once(transition_out));
        let hidden = ["height:0px", "transform:scale(0)"];
        fn css<QI: Into<Oco<'static, str>>, PI: Into<Oco<'static, str>>>(
            query: impl IntoIterator<Item = QI>,
            props: impl IntoIterator<Item = PI>,
        ) -> impl Iterator<Item = Oco<'static, str>> {
            intersperse(query.into_iter(), ",")
                .chain(iter::once("{".into()))
                .chain(intersperse(props.into_iter(), ";"))
                .chain(iter::once("}".into()))
        }
        fn media<QI: Into<Oco<'static, str>>, PI: Into<Oco<'static, str>>>(
            media: impl Into<Oco<'static, str>>,
            query: impl IntoIterator<Item = QI>,
            props: impl IntoIterator<Item = PI>,
        ) -> impl Iterator<Item = Oco<'static, str>> {
            iter::once(media.into())
                .chain(iter::once("{".into()))
                .chain(css(query, props))
                .chain(iter::once("}".into()))
        }
        let hover = css(
            ["div.recommendations>div:hover"],
            ["box-shadow:0px 0px 4px var(--faded-font-color)"],
        );
        let hidden_container_match = (0..Tag::VARIANTS.len()).map(|idx| {
            let excluded = format!(r#"div.recommended:has(>div.filter>div input[name="tag{idx}"][value="exclude"]:checked)>div.recommendations>div.tag{idx}"#);
            let not_included = format!(r#"div.recommended:has(>div.filter input[name="tag{idx}"][value="include"]:checked)>div.recommendations>div:not(.tag{idx})"#);
            [excluded, not_included].into_iter().map(Oco::Owned)
        }).flatten();
        let hidden_match = hidden_container_match.clone().map(|x| format!("{x}>a"));

        let dynamics =
            css(hidden_container_match, hidden_container).chain(css(hidden_match, hidden));
        let style = css(["div.recommendations"], ["display:flex", "flex-wrap:wrap", "justify-content:space-evenly"])
            .chain(css(
                ["div.filter-radio"],
                ["display:inline-block", "user-select:none"],
            ))
            .chain(css(
                ["div.filter-radio>div"],
                ["display:grid", r#"grid:"x" max-content"#, "padding:1ex"],
            ))
            .chain(css(["div.filter-radio>div>label>input"], ["display:none"]))
            .chain(css(
                ["div.filter-radio>div>label"],
                [
                    "grid-area:x",
                    "text-align:center",
                    "pointer-events:none",
                ],
            ))
            .chain(css(
                ["div.filter-radio>div>label:not(:has(>input:checked))"],
                ["opacity:0",
                ]
            ))
            .chain(css(
                [
                    "div.filter-radio>div>label:has(>input:checked)+label",
                    "div.filter-radio>div:has(>label:last-child>input:checked)>label:first-child",
                ],
                ["pointer-events:auto"],
            ))
            .chain(css(
                [r#"div.filter-radio>div>label:has(>input[value="include"])"#],
                ["font-weight:bold"],
            ))
            .chain(css(
                [r#"div.filter-radio>div>label:has(>input[value="exclude"])"#],
                ["text-decoration:line-through"],
            ))
            .chain(css(
                ["div.recommendations>div"],
                iter::once(transition_in).chain(["transition:var(--element-transition)", "padding:0", "--space:1", "margin:calc(var(--space)*1ex)",
                    "flex:calc(var(--space)*var(--flex-width,1)) calc(var(--space)*var(--flex-height,1)) calc(var(--space)*30ch)",
                    "box-sizing:border-box",
                    "display:flex",
                    "align-items:center",
                    "max-width:50ch",
                ].into_iter().map(Oco::Borrowed))
            ))
            .chain(css(
                ["div.recommendations>div>a"],
                ["transition:var(--element-transition)", "display:block", "overflow:hidden", "min-height:calc(var(--space)*100%)", "text-decoration:none",
            "color:var(--font-color)","margin:0px","padding:calc(var(--space)*1ex)",
                    "border:1px solid var(--font-color)",
                    "box-shadow:3px 3px 2px var(--faded-font-color)",
                    "border-radius:1ex",
                    "box-sizing:border-box",
                    "flex:1 var(--space)",
                    "text-rendering:optimizeSpeed",
                    "text-wrap:stable",
                ]
            ))
            .chain(media(
                    "@media (width <= 80ch)",
                    ["div.recommendation>div>a"],
                        ["width: 100%"]
                    ))
            .chain(media(
                    "@media (80ch < width)",
                    ["div.recommendation>div>a"],
                        ["width: 40ch"]
                    ))
            .chain(css(
                ["div.recommendations>div>a>b:first-child"],
                ["display:block"],
            ))
            .chain(hover)
            .chain(dynamics)
            .collect::<String>();
        view! {
            <Style>{style}</Style>
            <div {..lang_tag(Locale::Swedish)} class="recommended">
                <h1>"Rekommendationer"</h1>
                <p>
                    "Internet as we know it is being replaced. I don't think it's just me who have problems even buying stuff anymore because dropshippers seems to outnumber honest stores."
                </p>
                <a href="/trust/why">"Varför lita på mig?"</a>
                <hr />
                <div class:filter=true>
                    <For
                        each=move || tag_filter.get().into_iter()
                        key=|(idx, _, _)| *idx
                        let((idx, tag, state))
                    >
                        <FilterRadio
                            name=Oco::Owned(format!("tag{idx}"))
                            label=into_static_str(tag)
                        />
                    // <button class:include=move || state.get() == Filter::Include class:exclude=move || state.get() == Filter::Exclude on:click=move |_| next_state(state)>{into_static_str(tag)}</button>
                    </For>
                </div>
                <div class:recommendations=true>
                    <For
                        each=|| recommendations().enumerate()
                        key=|(idx, _)| *idx
                        let((_, Recommendation { url, title, tags, lang, view, width, height }))
                    >
                        // <Show when=move || visible_tags(tags)>
                        <div
                            style=("--flex-width", width)
                            style=("--flex-height", height)
                            {..tag_classes(tags)}
                        >

                            <a href={url} {..lang_tag(lang)}>
                                <b>{title}</b>
                                {view}
                            </a>
                        </div>
                    // </Show>
                    </For>
                </div>
            </div>
        }
        .into_any()
    }
}

#[lazy_route]
impl LazyRoute for WhyTrust {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! {
            <h1>"Why trust me?"</h1>
            <p>
                "No companies I promote has paid me, and none would. The simple reason is something you can verify yourself: I (and subsequently advertisers) have no access to any tracking of users of this website. Although I have a strong suspion, I don't know whether I have thousands of readers, or if I'm just screaming into the void."
            </p>
            <p>
                "There are no tracking cookies (or even third party requests, unless activated in "
                <a href="/cookies">"the cookie consent page"</a>
                "). In addition, the headers of this site requests that your browser doesn't include "
                <a href="https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name/referrer">
                    "referrer headers"
                </a>
                " if you click any links. This, in combination with the fact that not a single link has a tracking parameter, means that no links on this site is tracked (or trackable)."
            </p>
            <p>
                "In practice, this means that an advertiser has absolutely no clue how many people would see a sponsored link, nor how many people used the link. That is simply a bad deal for advertisers."
            </p>
            <p>"That said, I only expect you to trust me if you know me."</p>
        }
        .into_any()
    }
}
