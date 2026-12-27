use leptos::{attr::custom::custom_attribute, html, prelude::*};
use leptos_meta::{Title, provide_meta_context};
use leptos_router::{
    Lazy, LazyRoute, MatchNestedRoutes, PossibleRouteMatch, SsrMode,
    components::{A, ParentRoute, Redirect, Route, Router, Routes},
    hooks::use_location,
    lazy_route,
    nested_router::Outlet,
    path,
    static_routes::StaticRoute,
};

use crate::{
    blog::{Blog, BlogListing},
    contact::{Contact, PersistentQrLogo},
    cookie_consent::{
        CookieConsent, provide_cookie_consent_context, should_show_cookie_consent_link,
    },
    error::ReloadErrorHandler,
    helpers::{
        Footnotes, Locale, NoWasm, build_number, idle_preload, lang_tag, preload_mouse_enter,
    },
    local_storage::provide_local_storage_context,
    stoopid::AdminLogin,
    third_party::ThirdPartyConsentDialogs,
};

#[cfg(feature = "ssr")]
#[derive(Clone, Copy)]
struct NoScriptRedirect(WriteSignal<Option<Option<&'static str>>>);

#[inline(always)]
fn noscript_redirect(_url: &'static str) -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(NoScriptRedirect(writer)) = use_context() {
        writer.set(Some(Some(_url)));
    }
}

#[cfg(feature = "ssr")]
pub fn shell(options: LeptosOptions) -> impl IntoView {
    use futures::StreamExt;
    let css_path = options.css_path();
    provide_context(options.clone());
    let (redirect, set_redirect) = signal(None);
    let redirect = move || {
        AsyncDerived::new(move || async move {
            let mut redirects = redirect.to_stream();
            while let Some(redirect) = redirects.next().await {
                if let Some(view) = redirect {
                    return Some(view);
                }
            }
            None
        })
        .into_future()
    };
    let no_redirect = move || {
        set_redirect.update(|x| {
            *x = x.or(Some(None));
        });
    };
    provide_context(NoScriptRedirect(set_redirect));
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <link as="style" rel="preload" href=css_path.clone() />
                <meta charset="utf-8" />
                <meta name="referrer" content="no-referrer" />
                <leptos_meta::MetaTags />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta
                    name="format-detection"
                    content="telephone=no, date=no, address=no, email=no"
                />
                <meta name="color-scheme" content="dark light" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <Transition fallback=|| ()>
                    {move || Suspend::new(async move {
                        redirect()
                            .await
                            .flatten()
                            .map(|url| {
                                view! {
                                    <noscript>
                                        <meta http_equiv="refresh" content=format!("0; {url}") />
                                    </noscript>
                                }
                            })
                    })}
                </Transition>
                <link rel="stylesheet" href=css_path />
            </head>
            <body>
                <App />
                <NoInitTransition />
                {no_redirect}
            </body>
        </html>
    }
}

#[derive(Clone, Copy)]
struct BuildInfo;

#[lazy_route]
impl LazyRoute for BuildInfo {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        use std::option_env;
        let now = cfg_select! {
            feature = "statics" => Oco::Owned(chrono::offset::Utc::now().to_string()),
            _ => Oco::Borrowed("Dynamically generated"),
        };
        let data: [(&str, Option<Oco<'static, str>>); _] = [
            ("Commit", option_env!("GITHUB_SHA").map(Oco::Borrowed)),
            ("Run number", build_number().map(Oco::Borrowed)),
            ("Build OS", option_env!("RUNNER_OS").map(Oco::Borrowed)),
            ("Build timestamp", Some(now)),
        ];
        view! {
            <For each=move || data.clone() key=|x| x.clone() let:(d)>
                <fieldset>
                    <legend>{d.0}</legend>
                    {d.1}
                </fieldset>
            </For>
        }
        .into_any()
    }
}

#[cfg_attr(debug_assertions, derive(Debug))]
#[derive(PartialEq, Eq, Clone, Copy)]
enum EggCounter {
    Counter(u8),
    TriggeredOnce(u8),
    Triggered,
}

#[component]
pub(crate) fn NotFound() -> impl IntoView {
    view! {
        <h1>"404 error"</h1>
        <p>"Something hilarious about trained monkeys. So relatable. No evil here."</p>
    }
}

#[component]
#[inline(always)]
pub(crate) fn AiStrategy(
    path: impl PossibleRouteMatch + Clone + Send + 'static,
    description: &'static str,
    title: &'static str,
) -> impl MatchNestedRoutes + Clone + 'static {
    cfg_select! {
        feature = "ssr" => {
            use leptos_meta::{Meta, Script, ScriptProps, Style};
            let script = js_macro::minify_js! {
                (function() {
                    let wiggle = () => {
                        document.querySelectorAll("body *").forEach((x) => {
                            for (const prop of "xyz") {
                                x.style.setProperty("--vibe-" + prop, (Math.random() - 0.5)*2);
                            }
                        });
                        let intensity = Math.max(window.getComputedStyle(document.body).getPropertyValue("--vibe-tokens"), 1);
                        document.body.style.setProperty("--vibe-tokens", Math.min(10, intensity*1.1));
                    };
                    setInterval(wiggle, 100);
                    let prepareAiStrategy = () => setTimeout(() => {
                            window.location.replace("https://youtube.com/watch?v=Z_mzYS-ET8o");
                        }, 2000);
                    addEventListener("DOMContentLoaded", (event) => prepareAiStrategy());
                    if (window.requestIdleCallback) {
                        window.requestIdleCallback(prepareAiStrategy, {timeout: 1000});
                    } else {
                        setTimeout(prepareAiStrategy(prepareAiStrategy, 1000));
                    }
                })();
            };
            let script = move || {
                Script(
                    ScriptProps::builder()
                        .children(Box::from(move || script.into_any()))
                        .build(),
                )
            };
            view! {
                <Route
                    path=path
                    view=move || {
                        noscript_redirect("https://youtube.com/watch?v=Z_mzYS-ET8o");
                        view! {
                        <NotFound />
                        <Title text=title />
                        <Meta name="description" content=description />
                        <Style>
                            "body *{transform:translate(calc(var(--vibe-x)*var(--vibe-tokens)*5px),calc(var(--vibe-y)*var(--vibe-tokens)*5px)) rotate(calc(var(--vibe-z)*var(--vibe-tokens)*2deg))}"
                        </Style>
                        {script}
                    }
                    }
                    ssr=SsrMode::Static(StaticRoute::new())
                />
            }.into_inner()
        }
        _ => {
            _ = (path, description, title);
            leptos_router::any_nested_route::IntoAnyNestedRoute::into_any_nested_route(())
        }
    }
}

#[derive(Clone)]
pub(crate) struct HamburgerMenu(pub NodeRef<html::Input>);

#[cfg(feature = "ssr")]
#[component]
pub(crate) fn NoInitTransition() -> impl IntoView {
    use leptos::nonce::use_nonce;
    let script = js_macro::minify_js! {
        addEventListener("DOMContentLoaded", (event) => {
            document.body.setAttribute("data-js-loaded", "");
            var testReady = null,
                newTimer = () => {
                if (window.requestIdleCallback) {
                    window.requestIdleCallback(testReady, {timeout: 1000});
                } else {
                    setTimeout(testReady, 200);
                }
            };
            testReady = () => {
                if (window.getComputedStyle(document.body).getPropertyValue("--css-loaded") == "") {
                    newTimer()
                } else {
                    document.body.setAttribute("data-activate-transitions", "");
                }
            };
            testReady();
        }, {once: true, passive: true});
    };
    view! { <script nonce=use_nonce()>{script}</script> }
}

#[component]
pub(crate) fn App() -> impl IntoView {
    provide_meta_context();
    let fallback = || NotFound().into_view();
    let hamburger_toggle = NodeRef::new();
    provide_context(HamburgerMenu(hamburger_toggle));
    const INITIAL_EGG_COUNTER: u8 = 8;
    let (clicks_to_easter, set_clicks_to_easter) = signal(EggCounter::Counter(INITIAL_EGG_COUNTER));
    let (aria_expanded, set_aria_expanded) = signal(false);
    let sub_egg_count = move || {
        let path = use_location().pathname;
        let e = Effect::new(move |_| {
            if !path.with(|path| path == "/") {
                clicks_to_easter.track();
                set_clicks_to_easter.update_untracked(|x| match x {
                    EggCounter::Counter(count) | EggCounter::TriggeredOnce(count) => {
                        *count = INITIAL_EGG_COUNTER;
                    }
                    _ => (),
                });
            }
        });
        move |event: leptos::ev::Event| {
            let _e = e;
            set_aria_expanded.set(event_target_checked(&event));
            set_clicks_to_easter.update(move |c| match c {
                EggCounter::TriggeredOnce(0) => *c = EggCounter::Triggered,
                EggCounter::Counter(0) => *c = EggCounter::TriggeredOnce(INITIAL_EGG_COUNTER),
                EggCounter::Counter(x) | EggCounter::TriggeredOnce(x) => {
                    *x -= 1;
                }
                EggCounter::Triggered => (),
            });
        }
    };
    let (get_logo_status, save_logo_status) = signal(PersistentQrLogo::default());
    provide_context(get_logo_status);
    provide_context(save_logo_status);
    let aria_hidden = Signal::derive(move || if aria_expanded.get() { "false" } else { "true" });
    provide_local_storage_context();
    provide_cookie_consent_context();
    let contact = Lazy::<Contact>::new();
    let cookie_consent = Lazy::<CookieConsent>::new();
    //let trust = Lazy::<crate::trust::MyTrust>::new();
    //let why_trust = Lazy::<crate::trust::WhyTrust>::new();
    let build_info = Lazy::<BuildInfo>::new();
    let admin_login = Lazy::<AdminLogin>::new();
    let should_show_cookie_consent_link = should_show_cookie_consent_link();
    idle_preload::<Contact>();
    idle_preload::<BlogListing>();
    //idle_preload::<crate::trust::MyTrust>();
    let data_path = || {
        let path_name = use_location().pathname;
        custom_attribute("data-path", move || {
            let path = path_name.get();
            path.strip_prefix("/")
                .map(ToOwned::to_owned)
                .unwrap_or(path)
        })
    };
    view! {
        <Title text="Condition Raise" />
        <leptos_meta::Body {..lang_tag(Locale::EnglishSimplified)} />
        <Router>
            <nav id="navigation">
                <input
                    node_ref=hamburger_toggle
                    type="checkbox"
                    id="hamburger-toggle"
                    aria-label="hamburger"
                    aria-controls="menu"
                    aria-expanded=Signal::derive(move || {
                        if aria_expanded.get() { "true" } else { "false" }
                    })
                    on:change=sub_egg_count()
                />
                <label
                    for="hamburger-toggle"
                    id="hamburger"
                    aria-hidden="true"
                    class:inner-conflict=move || {
                        clicks_to_easter.with(|x| *x == EggCounter::Triggered)
                    }
                    class:ultra-realistic=move || {
                        clicks_to_easter.with(|x| !matches!(x, EggCounter::Counter(_)))
                    }
                >
                    <span class:slice=true />
                    <span class:slice=true />
                    <span class:slice=true />
                </label>
                <menu id="menu" aria-hidden=aria_hidden>
                    <li>
                        <A href="/">
                            <span>"Contact"</span>
                        </A>
                    </li>
                    <li>
                        <A href="/clog">
                            <span>"Clog"</span>
                        </A>
                    </li>
                    <Show when=should_show_cookie_consent_link>
                        <li>
                            <A {..preload_mouse_enter::<CookieConsent>()} href="/cookies">
                                <span>"Cookies"</span>
                            </A>
                        </li>
                    </Show>
                </menu>
            </nav>
            <main {..data_path()}>
                <ReloadErrorHandler>
                    <Routes fallback>
                        <Route
                            path=path!("/")
                            view=contact
                            ssr=SsrMode::Static(StaticRoute::new())
                        />
                        <Route
                            path=path!("/build")
                            view=build_info
                            ssr=SsrMode::Static(StaticRoute::new())
                        />
                        <Route
                            path=path!("/cookies")
                            view=cookie_consent
                            ssr=SsrMode::Static(StaticRoute::new())
                        />
                        //<ParentRoute path=path!("/trust") view=Outlet ssr=SsrMode::OutOfOrder>
                        //    <Route
                        //        path=path!("/why")
                        //        view=why_trust
                        //        ssr=SsrMode::Static(StaticRoute::new())
                        //    />
                        //    <Route
                        //        path=path!("/")
                        //        view=trust
                        //        ssr=SsrMode::Static(StaticRoute::new())
                        //    />
                        //</ParentRoute>
                        <Blog />
                        <ParentRoute path=path!("/admin") view=Outlet ssr=SsrMode::OutOfOrder>
                            <Route
                                path=path!("/login")
                                view=admin_login
                                ssr=SsrMode::Static(StaticRoute::new())
                            />
                            <Route
                                path=path!("/")
                                view=|| {
                                    noscript_redirect("/admin/login");
                                    let script = r#"window.location.replace("/admin/login");"#;
                                    view! {
                                        <NoWasm>
                                            <script nonce=use_nonce() child=script />
                                        </NoWasm>
                                        <Redirect path="/admin/login" />
                                    }
                                }
                                ssr=SsrMode::Static(StaticRoute::new())
                            />
                        </ParentRoute>
                        <AiStrategy
                            path=path!("/ai-strategy")
                            description="How Condition Raise will use AI to assert market dominance."
                            title="AI Strategy"
                        />
                        <AiStrategy
                            path=path!("/ai-policy")
                            description="Policies describing how and when Condition Raise responsibly uses AI."
                            title="AI Policy"
                        />
                    </Routes>
                </ReloadErrorHandler>
            </main>
            <Footnotes />
            <ThirdPartyConsentDialogs />
        </Router>
    }
}
