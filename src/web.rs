//! Dans le navigateur, quand Elvryn est ouvert dans une page qui l'accueille (le bureau du
//! portfolio) : les croquis passent par elle. Elle ouvre un croquis dans Elvryn, garde ceux
//! qu'il enregistre, et lui demande de se fermer ; Elvryn pose alors la même question que sur
//! Windows avant de perdre un dessin.

use std::cell::RefCell;
use std::collections::VecDeque;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

/// Ce que la page d'accueil demande.
pub enum Msg {
    /// Ouvrir ce croquis.
    Open { name: String, text: String },
    /// La fenêtre de la page se ferme.
    Close,
}

thread_local! {
    static INBOX: RefCell<VecDeque<Msg>> = const { RefCell::new(VecDeque::new()) };
}

/// La page qui accueille Elvryn, s'il y en a une.
fn host() -> Option<web_sys::Window> {
    let me = web_sys::window()?;
    let parent = me.parent().ok()??;
    (!js_sys::Object::is(&parent, &me)).then_some(parent)
}

pub fn embedded() -> bool {
    host().is_some()
}

fn origin() -> String {
    web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default()
}

/// Envoie un message à la page d'accueil : `{ elvryn: kind, … }`.
pub fn post(kind: &str, fields: &[(&str, wasm_bindgen::JsValue)]) -> bool {
    let Some(parent) = host() else { return false };
    let msg = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&msg, &"elvryn".into(), &kind.into());
    for (k, v) in fields {
        let _ = js_sys::Reflect::set(&msg, &(*k).into(), v);
    }
    parent.post_message(&msg, &origin()).is_ok()
}

/// Écoute la page d'accueil. Les messages attendent dans une file que l'application relève.
pub fn listen() {
    let Some(me) = web_sys::window() else { return };
    let own = origin();
    let on_message =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
            // seule la page du même site parle à Elvryn
            if e.origin() != own {
                return;
            }
            let data = e.data();
            let get = |k: &str| {
                js_sys::Reflect::get(&data, &k.into())
                    .ok()
                    .and_then(|v| v.as_string())
            };
            let msg = match get("elvryn").as_deref() {
                Some("open") => match (get("name"), get("text")) {
                    (Some(name), Some(text)) => Msg::Open { name, text },
                    _ => return,
                },
                Some("close") => Msg::Close,
                _ => return,
            };
            INBOX.with(|q| q.borrow_mut().push_back(msg));
        });
    let _ = me.add_event_listener_with_callback("message", on_message.as_ref().unchecked_ref());
    on_message.forget();
    post("ready", &[]);
}

pub fn next() -> Option<Msg> {
    INBOX.with(|q| q.borrow_mut().pop_front())
}
