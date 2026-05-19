use web_sys::HtmlInputElement;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::Route;
use crate::User;

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(|| String::new());
    let user = use_context::<User>().expect("No context found.");

    let oninput = {
        let current_username = username.clone();

        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onclick = {
        let username = username.clone();
        let user = user.clone();
        Callback::from(move |_| *user.username.borrow_mut() = (*username).clone())
    };

    html! {
        <div style="display:flex; flex-direction:column; align-items:center;
                justify-content:center; min-height:100vh; width:100%;
                background:#1a1a2e;">
            <div style="text-align:center; margin-bottom:2rem;">
                <h1 style="font-size:3rem; color:#e94560; margin-bottom:0.5rem;">
                    {"🦀 YewChat"}
                </h1>
                <p style="color:#aaa; font-size:1rem;">
                    {"Obrolan realtime berbasis Rust & WebAssembly"}
                </p>
            </div>
            <div style="background:#16213e; padding:2rem; border-radius:16px;
                        box-shadow:0 8px 32px rgba(0,0,0,0.4); width:320px;">
                <p style="color:#ccc; margin-bottom:1rem; font-size:0.9rem;">
                    {"Masukkan username untuk mulai:"}
                </p>
                <input
                    type="text"
                    placeholder="Username kamu..."
                    oninput={oninput}
                    style="width:100%; padding:10px 14px; border-radius:8px;
                       border:2px solid #e94560; background:#0f3460;
                       color:white; font-size:1rem; outline:none;
                       margin-bottom:1rem;"
                />
                <Link<Route> to={Route::Chat}>
                    <button
                        onclick={onclick}
                        disabled={username.len() < 2}
                        style="width:100%; padding:12px; background:#e94560;
                           color:white; border:none; border-radius:8px;
                           font-size:1rem; cursor:pointer; font-weight:bold;"
                    >
                        {"Masuk ke Chat 🚀"}
                    </button>
                </Link<Route>>
            </div>
            <p style="color:#555; margin-top:2rem; font-size:0.8rem;">
                {"Powered by Rust 🦀 + Yew + WebAssembly"}
            </p>
        </div>
    }
}
