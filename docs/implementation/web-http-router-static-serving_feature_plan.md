# Feature Plan: WebAssistant and WebManager Static Serving via HttpRouter

- **Feature ID / Slug**: `web-http-router-static-serving`
- **Date**: 2026-12-20
- **Status**: Draft

---

## 1. Overview & Goals

Refactor `WebAssistant` and `WebManager` in [`src/web/mod.rs`](../../src/web/mod.rs) from `#[agent_definition]` traits with manual `UnstructuredBinary` / `std::fs::read` / `include_bytes!` handlers to `golem_rust::agentic::HttpRouter` implementations using `#[http_router(..., static_files = [...])]`.

### Goals

- Replace manual static file reading, MIME type detection, and embedded-byte fallback boilerplate in [`src/web/mod.rs`](../../src/web/mod.rs) with declarative `HttpRouter` `static_files` bindings.
- Preserve existing public HTTP mount paths (`/assistant` and `/manager`) and routes (`/` and `/assets/*`) on `localhost:9006`.
- Keep `WebAssistant` and `WebManager` as parameterless ephemeral agents compatible with the existing [`golem.yaml`](../../golem.yaml) `files:` mounts and `httpApi` deployment configuration.

### Non-Goals

- Changing the frontend HTML/CSS/JS assets in `web/` or wiring `frontend/dist/`.
- Adding custom `HttpRouter::handle` dynamic routing or `HttpRouter::openapi` overrides.
- Modifying other domain agents or `golem.yaml` `httpApi` / `files` mappings (unless build/deploy testing reveals an incompatibility).

---

## 2. Architecture & Technical Design

`golem-rust` `3.0.1` provides `golem_rust::agentic::HttpRouter` and the `#[golem_rust::http_router]` macro:

- `#[http_router(name = "...", mount = "...", static_files = [...])]` registers the struct as an `AgentTypeKind::HttpRouter` with `AgentMode::Ephemeral` and `Snapshotting::Disabled`.
- Omitting `HttpRouter::handle` creates a static-only router with zero dummy agent methods.
- `static_files` maps HTTP routes relative to `mount` directly to paths in the agent's virtual filesystem (provisioned via `agents.WebAssistant.files` and `agents.WebManager.files` in [`golem.yaml`](../../golem.yaml)):
  - `WebAssistant` (`mount = "/assistant"`):
    - `"/"` -> `"/web/assistant.html"`
    - `"/assets/*"` -> `"/web/assets/$1"`
  - `WebManager` (`mount = "/manager"`):
    - `"/"` -> `"/web/manager.html"`
    - `"/assets/*"` -> `"/web/assets/$1"`

### Key Decisions

- **Use `HttpRouter` without `handle`**: Eliminates `mime_type_for_path`, `get_embedded_file`, `serve_file`, `WebAssistantImpl`, and `WebManagerImpl`, relying on Golem's native static file serving from the `/web` mount.
- **Keep `type Config = ()`**: Neither web router requires runtime configuration or secrets.
- **No `golem.yaml` changes expected**: `WebAssistant` and `WebManager` names, mounts (`/web`), and `httpApi` entries remain identical.

---

## 3. Proposed Changes & File Impact

| Action | File Path | Description |
| :--- | :--- | :--- |
| `[MODIFY]` | [`src/web/mod.rs`](../../src/web/mod.rs) | Replace `#[agent_definition]` traits and manual file-serving helpers with `#[http_router]` `HttpRouter` implementations for `WebAssistant` and `WebManager` |

### Detailed Changes

#### `src/web/mod.rs`

- **`src/web/mod.rs`**:
  - Remove `mime_type_for_path`, `get_embedded_file`, `serve_file`, `WebAssistant` trait, `WebAssistantImpl`, `WebManager` trait, and `WebManagerImpl`.
  - Define `pub struct WebAssistant;` and `impl HttpRouter for WebAssistant` annotated with `#[http_router(name = "WebAssistant", mount = "/assistant", static_files = [("/", "/web/assistant.html"), ("/assets/*", "/web/assets/$1")])]`.
  - Define `pub struct WebManager;` and `impl HttpRouter for WebManager` annotated with `#[http_router(name = "WebManager", mount = "/manager", static_files = [("/", "/web/manager.html"), ("/assets/*", "/web/assets/$1")])]`.

---

## 4. Verification Plan

### Automated Checks

- **Code Formatting**:
  ```shell
  cargo fmt --check
  ```
- **Compilation & Type Check**:
  ```shell
  cargo check --target wasm32-wasip2
  ```
- **Linter (Clippy)**:
  ```shell
  cargo clippy --target wasm32-wasip2
  ```
- **Golem Component Build**:
  ```shell
  golem build --yes
  ```
- **Automated Unit & Integration Tests**:
  ```shell
  cargo test
  ```

### Manual / Integration Verification

- Deploy locally and verify HTTP responses if a local Golem server is running:
  ```shell
  golem deploy --yes
  curl -i http://localhost:9006/assistant/
  curl -i http://localhost:9006/assistant/assets/assistant.js
  curl -i http://localhost:9006/manager/
  curl -i http://localhost:9006/manager/assets/manager.js
  ```

---

## 5. Risks & Open Questions

- **Removal of `include_bytes!` fallback**: Declarative `static_files` serves exclusively from the agent's `/web` virtual filesystem mount configured in [`golem.yaml`](../../golem.yaml). If `/web` is not mounted or files are missing at runtime, requests will return 404 instead of falling back to embedded bytes.
- **Runtime / Golem CLI compatibility**: Confirm during `golem build --yes` (and `golem deploy --yes` if local server is active) that Golem 1.6.5 handles `AgentTypeKind::HttpRouter` with `static_files` as expected.
