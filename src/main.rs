use askama::Template;
use axum::{
    Router,
    extract::Query,
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect},
    routing::get,
};
use caox::i18n::I18n;

thread_local! {
    static I18N: I18n = I18n::new("locales");
}

pub struct Context<'a> {
    pub i18n: &'a I18n,
    pub lang: &'a str,
}

impl<'a> Context<'a> {
    pub fn t(&self, key: &str) -> String {
        self.i18n.t(self.lang, key)
    }
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate<'a> {
    pub ctx: Context<'a>,
}

#[derive(serde::Deserialize)]
struct LangQuery {
    lang: String,
}

async fn set_lang(Query(params): Query<LangQuery>) -> impl IntoResponse {
    let redirect = Redirect::to("/");
    let cookie = format!("lang={}; Path=/; HttpOnly", params.lang);

    ([(axum::http::header::SET_COOKIE, cookie)], redirect)
}

fn get_lang_from_request(headers: &HeaderMap) -> &str {
    if let Some(cookie) = headers.get(axum::http::header::COOKIE)
        && let Ok(cookie) = cookie.to_str()
    {
        for kv in cookie.split(';') {
            let kv: Vec<_> = kv.trim().splitn(2, '=').collect();
            if kv.len() == 2 && kv[0] == "lang" {
                return kv[1];
            }
        }
    }
    "en"
}

async fn index(headers: HeaderMap) -> Html<String> {
    let lang = get_lang_from_request(&headers);

    let html = I18N.with(|i18n| {
        let ctx = Context { i18n, lang };
        let page = IndexTemplate { ctx };
        page.render().unwrap()
    });

    Html(html)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/language", get(set_lang));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
