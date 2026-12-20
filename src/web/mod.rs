use golem_rust::agentic::{Config, HttpRouter};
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
