use crate::helpers::BoxType;
use leptos::{ev, prelude::*};

use leptos_router::{LazyRoute, lazy_route};

#[derive(Clone, Copy)]
pub(crate) struct AdminLogin;

#[lazy_route]
impl LazyRoute for AdminLogin {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        let user = RwSignal::new("".to_string());
        let password = RwSignal::new("".to_string());
        let (error, set_error) = signal(None::<String>);
        let (redirect, set_redirect) = signal(None::<String>);
        let do_login = move |ev: ev::SubmitEvent| {
            cfg_select! {
                feature = "client-side" => {
                    use js_sys::{Object, Reflect};
                    use wasm_bindgen::JsCast;
                    ev.prevent_default();
                    set_error.set(None);
                    let user = user.get_untracked();
                    let password = password.get_untracked();
                    let req = web_sys::RequestInit::new();
                    let login = Object::new();
                    let _whatever =
                        Reflect::set_str(&login, &"X-login-username".into(), &user.into());
                    let _fail_if_you_want =
                        Reflect::set_str(&login, &"X-login-password".into(), &password.into());
                    req.set_method("GET");
                    req.set_headers(&login);
                    req.set_cache(web_sys::RequestCache::NoCache);
                    let req =
                        web_sys::Request::new_with_str_and_init("/api/login.json", &req).unwrap();
                    let fetch = window().fetch_with_request(&req);

                    leptos::task::spawn_local_scoped_with_cancellation(async move {
                        let response: web_sys::Response = fetch.await.unwrap().unchecked_into();
                        let body_json =
                            Object::from(Reflect::get(&response, &"json".into()).unwrap());
                        let body_json = body_json.dyn_ref::<js_sys::Function>().unwrap();
                        let body = body_json
                            .call0(&response)
                            .unwrap()
                            .dyn_into::<js_sys::Promise>()
                            .unwrap();
                        let body =
                            Object::from(wasm_bindgen_futures::JsFuture::from(body).await.unwrap());
                        if let Ok(error) = Reflect::get_str(&body, &"error".into())
                            && let Some(err) = error.map(|x| x.as_string()).flatten()
                        {
                            set_error.set(Some(err));
                        } else if let Ok(redirect) = Reflect::get_str(&body, &"redirect".into())
                            && let Some(url) = redirect.map(|x| x.as_string()).flatten()
                        {
                            set_redirect.set(Some(url));
                        }
                    });
                }
                _ => {
                    _ = (user, password, ev, set_error, set_redirect);
                }
            }
        };
        let error = move || {
            let err = error.get();
            err.map(|x| view! { <div {..BoxType::Warning.attr()}>{x}</div> })
        };
        let redirect = move || {
            use leptos_router::components::{A, Redirect};
            let url = redirect.get();
            url.map(|x| {
                view! {
                    <Redirect path=x.clone() />
                    "Redirecting... If nothing happens in the next few seconds, click "
                    <A href=x>"here"</A>
                    "..."
                    <br />
                }
            })
        };
        view! {
            <form on:submit=do_login>
                <h1>Admin Console</h1>
                {error}
                {redirect}
                <input type="text" placeholder="username" bind:value=user />
                <br />
                <input type="password" placeholder="password" bind:value=password />
                <br />
                <input type="submit" value="Login" />
            </form>
        }
        .into_any()
    }
}
