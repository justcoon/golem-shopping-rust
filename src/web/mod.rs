use golem_rust::agentic::{
    AgentStream, Config, Header, HttpRequest, HttpResponse, HttpRouter, spawn_local,
};
use golem_rust::http_router;

pub struct WebAssistant;

#[http_router(
    name = "WebAssistant",
    mount = "/assistant",
    static_files = [
        ("/", "/web/assistant.html"),
        ("/assets/*", "/web/assets/$1"),
    ]
)]
impl HttpRouter for WebAssistant {
    type Config = ();

    fn new(_: Config<()>) -> Self {
        Self
    }
}

pub struct WebManager;

#[http_router(
    name = "WebManager",
    mount = "/manager",
    static_files = [
        ("/", "/web/manager.html"),
        ("/assets/*", "/web/assets/$1"),
    ]
)]
impl HttpRouter for WebManager {
    type Config = ();

    fn new(_: Config<()>) -> Self {
        Self
    }
}

pub struct WebFrontend;

#[http_router(
    name = "WebFrontend",
    mount = "/",
    static_files = [
        ("/", "/frontend/index.html"),
        ("/login", "/frontend/index.html"),
        ("/products", "/frontend/index.html"),
        ("/cart", "/frontend/index.html"),
        ("/checkout", "/frontend/index.html"),
        ("/orders", "/frontend/index.html"),
        ("/aiassistant", "/frontend/index.html"),
        ("/assets/*", "/frontend/assets/$1"),
    ]
)]
impl HttpRouter for WebFrontend {
    type Config = ();

    fn new(_: Config<()>) -> Self {
        Self
    }

    // Workaround: `static_files` only allows `/*` wildcards with a `/$1` target,
    // so dynamic SPA routes (`/products/:id`, `/orders/:id`) fall back to `index.html` here.
    async fn handle(&self, request: HttpRequest) -> HttpResponse {
        if request.method == "GET"
            && (request.path.starts_with("/products/") || request.path.starts_with("/orders/"))
            && let Ok(bytes) = std::fs::read("/frontend/index.html")
        {
            let (mut writer, body) = AgentStream::new();
            spawn_local(async move {
                let _ = writer.write_one(bytes).await;
            });
            return HttpResponse {
                status: 200,
                headers: vec![Header {
                    name: "content-type".to_string(),
                    value: b"text/html; charset=utf-8".to_vec(),
                }],
                body,
            };
        }
        let (writer, body) = AgentStream::new();
        drop(writer);
        HttpResponse {
            status: 404,
            headers: vec![],
            body,
        }
    }
}
