# golem-shopping-rust

## Overview
This is an e-commerce application built with an agent-based architecture, leveraging Golem Cloud for distributed, stateful agents and first-class platform tools. The application provides a complete online shopping experience with product browsing, cart management, two-phase checkout with saga-coordinated inventory reservations, order lifecycle management, an AI-powered shopping assistant, a store operations manager, and native Model Context Protocol (MCP) integration.

![Architecture Diagram](architecture.png)

*Figure 1: Golem Shopping Application Architecture*

## Architecture Components

### Agents
- **Product Agent**: Manages the product catalog, details, and product metadata.
- **Pricing Agent**: Handles product pricing, currency conversions, volume discounts, and promotions.
- **Inventory Agent**: Manages regional product stock levels, time-bounded checkout reservations (TTL holds), and order allocations, ensuring consistency during checkout and post-checkout order modifications.
- **Cart Agent**: Stateful per-user shopping carts that manage item additions, quantities, two-phase checkout (`prepare_checkout` → `confirm_checkout`) with locked reservation drafts, and cart-to-order conversions.
- **Order Agent**: Manages the end-to-end order lifecycle from checkout to fulfillment.
- **Product Search Agent**: Provides catalog search with flexible query filtering (keywords, brands, tags).
- **Order Search Agent**: Provides system-wide order search, filtering by status, user ID, or free-text query, and date sorting.
- **Shopping Assistant Agent**: Autonomous AI assistant that plans and executes multi-turn tool calling across domain agents using durable execution.
- **Shopping Recommendation Agent**: Generates and stores personalized product and brand recommendations asynchronously based on user order history and catalog trends.
- **Manager Agent**: Autonomous AI assistant for store managers to search, modify, ship, and cancel orders, and inspect catalog/inventory.

### First-Class Golem Tools (`src/tools/`)
The application defines strongly typed Golem platform tools (`#[tool_definition]`) that serve as the **single source of truth** for both the internal AI assistants and external MCP clients:
- **`catalog-tools`**: Product catalog keyword/brand search and product detail lookups.
- **`inventory-tools`**: Regional stock availability and inventory checks.
- **`cart-tools`**: Cart inspection, item additions, quantity updates, item removals, contact details, and two-phase checkout (`prepare_checkout`, `confirm_checkout`, `cancel_checkout`).
- **`customer-order-tools`**: Customer-scoped order history and order tracking.
- **`manager-order-tools`**: Store operations order search, recent order listings, fulfillment shipping, cancellations, item edits, and address updates.

### Key Features
- **Two-Phase Checkout & Saga Inventory Reservations**: Multi-item inventory reservations coordinated via Golem's native saga pattern (`fallible_transaction`), ensuring automatic reverse-order compensation (release) if any item is out of stock, paired with a time-bounded hold window (10-minute TTL) during checkout preparation to prevent race conditions and cart modifications until confirmation or cancellation.
- **Model Context Protocol (MCP) Integration**: Built-in Streamable HTTP MCP server on port `9007` exposing isolated, role-segregated endpoints for customer shopping (`shop-mcp`) and operations management (`manager-mcp`).
- **First-Class Tools & Direct In-Process Execution**: Assistants mount tools declaratively using `register_tools!`, with seamless support for both ambient client RPC and direct in-process execution (`use_impl: true`).
- **First-Class Tools & Declarative Mounting**: Assistants mount tools declaratively using `register_tools!`, backed by Golem tool client RPC with automatically derived schemas and doc comments.
- **RESTful HTTP API**: All agents expose HTTP endpoints declared in `golem.yaml` and mapped directly to agent methods.
- **Built-in Web Interfaces**: Zero-setup web clients served directly by Golem:
  - `/`: Full Vue 3 e-commerce storefront (`WebFrontend`) for product browsing, cart, checkout, and in-app AI assistant (`/aiassistant`).
  - `/assistant`: Standalone customer shopping assistant with real-time SSE streaming, collapsible tool inspection, and dynamic recommendations.
  - `/manager`: Store operations dashboard for searching, inspecting, modifying, shipping, and cancelling orders, plus inventory checks.
- **Durable Execution & State**: State persistence, retries, and crash recovery are managed automatically by Golem Cloud.
- **Agent-to-Agent RPC**: Zero-boilerplate, type-safe RPC between agents with ambient context propagation.

---

## Quick Start

### 1. Prerequisites
- [Golem CLI](https://learn.golem.cloud/cli) (version 1.6.5+)
- Running Golem environment (local or cloud). See [Golem Quickstart](https://learn.golem.cloud/quickstart) for more information.

### 2. LLM Configuration
The Shopping Assistant and Store Manager require an LLM provider configured in `golem.yaml` under `secretDefaults.local.llm`:

#### Option A: Google Gemini (Default)
Export your Gemini API key:
```bash
export GEMINI_API_KEY="your-gemini-api-key"
```
In `golem.yaml`:
```yaml
secretDefaults:
  local:
    llm:
      apiKey: '{{ GEMINI_API_KEY }}'
      model: "gemini-3.1-flash-lite"
      apiUrl: "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"
```

#### Option B: OpenRouter
Export your OpenRouter API key:
```bash
export OPENROUTER_KEY="your-openrouter-key"
```
In `golem.yaml`:
```yaml
secretDefaults:
  local:
    llm:
      apiKey: '{{ OPENROUTER_KEY }}'
      model: "openrouter/anthropic/claude-3.5-sonnet"
      apiUrl: "https://openrouter.ai/api/v1"
```

### 3. Build and Deploy
```bash
# Build WASM components
golem build --yes

# Deploy to local Golem environment
golem deploy --yes
```

### 4. Import Sample Data
To populate the product catalog, pricing, and regional inventory, see the [Data README](./data/README.md).

From the `data/` directory:
```bash
HOST=http://localhost:9006 API_HOST=localhost:9006 drill --benchmark import.yaml --stats
```

### 5. Launch the Web Assistant Interface
The web client is hosted directly by Golem (no separate frontend server required). Open your browser and navigate to:
```
http://localhost:9006/assistant
```
Supports live SSE streaming, collapsible tool execution details, prompt reuse (`🔄`), error retry, dynamic product recommendations, and multi-user switching.

### 6. Launch the Store Manager Interface
The store management interface is hosted directly by Golem at `/manager`:
```
http://localhost:9006/manager
```
Empowers store managers to search, inspect, modify, cancel, and ship orders, and inspect catalog/inventory allocations with live SSE streaming and collapsible tool execution details.

### 7. Storefront Frontend (Vue 3)
The Vue 3 e-commerce storefront (`frontend/`) is built automatically during `golem build` / `golem deploy` and hosted directly by Golem at:
```
http://localhost:9006/
```
(Its in-app AI assistant route is `/aiassistant`, keeping `/assistant` reserved for the standalone assistant UI.)

For local hot-reload development against the running Golem backend, you can still run the Vite dev server:
```bash
cd frontend
npm install
npm run dev
```
The dev server will be available at `http://localhost:3000`. See the [Frontend README](./frontend/README.md) for more details.

### 8. Model Context Protocol (MCP) Server Access
Golem provides two role-isolated MCP endpoints using the **Streamable HTTP** transport on port **9007**:

| Endpoint | Subdomain URL | Included Tools |
|---|---|---|
| **Customer Shopping** | `http://shop-mcp.localhost:9007/mcp` | `cart_tools_*`, `catalog_tools_*`, `customer_order_tools_*`, `inventory_tools_*` |
| **Store Manager** | `http://manager-mcp.localhost:9007/mcp` | `catalog_tools_*`, `inventory_tools_*`, `manager_order_tools_*` |

