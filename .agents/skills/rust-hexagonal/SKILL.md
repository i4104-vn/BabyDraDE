---
name: rust-hexagonal
description: >-
  Structure and implement Rust applications and services using Hexagonal Architecture
  (Ports & Adapters) and Domain-Driven Design (DDD). Use whenever the user asks to
  design, scaffold, refactor, or organize a Rust crate/workspace with hexagonal
  architecture, ports and adapters, DDD, bounded contexts, aggregates, value objects,
  domain events, repository traits, or clean dependency boundaries — even if they only
  mention "clean architecture", "domain layer", "ports", or "DDD" in Rust. Pairs with
  rust-best-practices for idiomatic Rust style.
---

# Rust Hexagonal Architecture & DDD

Organize Rust code so **business rules depend on nothing external**, and **frameworks, databases, UI, and transport protocols plug into the core through traits**.

```text
  Inbound Adapters (HTTP, CLI, IPC, UI)
            │  calls Inbound Ports / Use Cases
            ▼
      Application Layer (Use Cases, Orchestration, Tx boundaries)
            │  uses Domain + calls Outbound Ports
            ▼
       Domain Layer (Aggregates, Value Objects, Events, Port Traits)
            ▲
            │  implements Outbound Ports (Repository, Clock, Notifier)
  Outbound Adapters (Postgres, SQLite, Redis, HTTP Client, D-Bus)
```

**The Dependency Rule:** Source-code dependencies point **inward only**.
- `domain` imports only `std` (and minimal pure-value crates if justified, e.g. `thiserror`, `uuid`, `chrono` — never `sqlx`, `axum`, `tokio`, `gtk4`, or `serde_json`).
- `application` imports `domain` (and async runtime primitives only if needed for orchestration).
- `adapters` import `application` and `domain`, plus their specific I/O crates (`axum`, `sqlx`, `reqwest`, `gtk4`, etc.).
- **Composition Root** (`main.rs` / `bootstrap.rs`) is the only place that knows both concrete adapters and application services.

---

## 1. Project Layout

Choose the lightest layout that enforces the boundary you need. Keep `mod.rs` strictly for module declarations and `pub use` re-exports—never put business logic inside `mod.rs`.

### Option A: Single-crate layout (small to medium services/apps)
```text
src/
├── main.rs                          # Minimal entrypoint: load config, call bootstrap::run()
├── lib.rs                           # Exposes modules for integration tests
├── bootstrap/                       # Composition root (ONLY place knowing concrete adapters)
│   ├── mod.rs
│   ├── config.rs                    # Env/file configuration structs
│   └── container.rs                 # Instantiates adapters & wires Arc<dyn Port> -> use cases
│
├── domain/                          # Pure business core (ZERO I/O, DB, HTTP, or UI deps)
│   ├── mod.rs
│   ├── ports/                       # Outbound port traits split by role
│   │   ├── mod.rs
│   │   ├── repositories.rs          # Persistence traits (OrderRepository, ...)
│   │   ├── gateways.rs              # External service traits (PaymentGateway, Notifier)
│   │   └── event_bus.rs             # DomainEventPublisher trait
│   └── <aggregate>/                 # One folder per aggregate (e.g. order/)
│       ├── mod.rs                   # Re-exports aggregate root + public types
│       ├── aggregate.rs             # Aggregate root, invariants, state transitions
│       ├── entity.rs                # Child entities owned by this aggregate (e.g. OrderLine)
│       ├── value_objects.rs         # Validated newtypes (OrderId, Money, Email)
│       ├── events.rs                # Domain events emitted by state changes
│       ├── service.rs               # Pure cross-entity domain rules (only if needed)
│       └── error.rs                 # Domain rule violation errors
│
├── application/                     # Use cases & orchestration (no business rules)
│   ├── mod.rs
│   ├── error.rs                     # ApplicationError (wraps DomainError + PortError)
│   ├── ports/                       # App-level ports (Clock, IdGenerator, UnitOfWork)
│   │   ├── mod.rs
│   │   └── clock.rs
│   ├── commands/                    # State-changing use cases: 1 use case = 1 file
│   │   ├── mod.rs
│   │   ├── place_order.rs           # PlaceOrderCommand + PlaceOrderHandler
│   │   └── cancel_order.rs
│   └── queries/                     # Read-only use cases (CQRS-lite): 1 query = 1 file
│       ├── mod.rs
│       ├── get_order.rs             # GetOrderQuery + OrderView DTO + Handler
│       └── list_orders.rs
│
└── adapters/                        # All I/O, frameworks, and external schemas live here
    ├── mod.rs
    ├── inbound/                     # Driving adapters (translate external input -> use cases)
    │   ├── mod.rs
    │   └── http/                    # Or cli/, ipc/, ui/
    │       ├── mod.rs
    │       ├── router.rs            # Route registration & middleware
    │       ├── handlers/            # Thin handlers: parse DTO -> call use case -> map response
    │       │   ├── mod.rs
    │       │   └── order.rs
    │       ├── dto.rs               # #[derive(Deserialize, Serialize)] request/response types
    │       └── error_mapper.rs      # Maps ApplicationError -> HTTP status & JSON error
    └── outbound/                    # Driven adapters (implement domain/app port traits)
        ├── mod.rs
        ├── postgres/                # Concrete DB adapter
        │   ├── mod.rs
        │   ├── models.rs            # #[derive(sqlx::FromRow)] DB row structs
        │   ├── mappers.rs           # TryFrom<Row> -> Domain & From<&Domain> -> Row
        │   └── order_repo.rs        # impl OrderRepository for PgOrderRepo
        ├── payment_http/            # Anti-Corruption Layer for external payment API
        │   ├── mod.rs
        │   ├── client.rs
        │   └── dto.rs
        └── in_memory/               # Fast deterministic fakes for unit/app tests
            ├── mod.rs
            └── order_repo.rs
```

### Option B: Multi-context layout (growing monolith with 2+ Bounded Contexts)
When one crate serves multiple distinct business areas (`ordering`, `billing`, `inventory`), group by **Bounded Context first** so contexts stay decoupled and can be extracted into separate crates later:
```text
src/
├── shared_kernel/                   # Minimal shared IDs, Money, Currency, IntegrationEvents
├── contexts/
│   ├── ordering/
│   │   ├── domain/
│   │   ├── application/
│   │   └── adapters/
│   └── billing/
│       ├── domain/
│       ├── application/
│       └── adapters/
└── bootstrap/                       # Cross-context wiring & shared server/runtime
```

### Option C: Multi-crate Cargo workspace (strict compile-time enforcement)
Use a Cargo workspace when you want the compiler to make architectural violations impossible (`domain/Cargo.toml` cannot depend on `sqlx`, `axum`, `tokio`, or `gtk4`):
```text
crates/
├── shared-kernel/                   # Optional shared primitives across contexts
├── domain/                          # Zero I/O or framework dependencies
├── application/                     # Depends only on `domain`
├── adapters-postgres/               # Depends on `domain` (+ `sqlx`)
├── adapters-http/                   # Depends on `application` + `domain` (+ `axum`)
└── app/                             # Binary crate: `bootstrap/` wiring everything together
```

### Maintainability Rules for Layout
- **Follow strict folder caps (aligned with `rust-refactor`):**
  - **≤ 6 `.rs` files** directly in any non-root folder. At 7+ files (e.g., `commands/`, `handlers/`), split into **≥ 2 topic subfolders** (e.g., `commands/order/`, `commands/payment/`).
  - **No single-file folders:** flatten `foo/mod.rs` into `foo.rs` until a second file is genuinely needed.
  - **Subfolders ≥ 2 if any exist:** never leave a lone subfolder inside a parent folder.
  - **Non-leaf `mod.rs` is a pure index:** only `mod` declarations and `pub use` re-exports—zero structs, functions, or business logic.
- **One use case, one file** (`commands/place_order.rs`, `queries/get_order.rs`): prevents `service.rs` from becoming a 2,000-line god module.
- **Co-locate DB/API models and mappers inside the adapter** (`adapters/outbound/postgres/{models.rs, mappers.rs}`): a schema migration only touches that adapter folder.
- **Split `ports/` by role** (`repositories.rs`, `gateways.rs`, `event_bus.rs`) instead of one growing `ports.rs`.
- **Keep `in_memory/` adapters as first-class code** (under `#[cfg(test)]` or `adapters/outbound/in_memory/`): shared across application tests without mocking frameworks.

> **Right-size the pattern:** Do not force multi-crate Hexagonal + full DDD onto a 150-line utility or thin UI/IPC glue. Use full DDD where business invariants and state transitions are non-trivial; for simple read-only queries (CQRS-lite), an application query port can return a read-model DTO directly from a query adapter without hydrating full aggregates.

---

## 2. Uniform File & Code Conventions

Every folder in the same layer **must share the exact same structure, file names, and code shape**. Never invent a different layout or naming style per feature.

### Standard Aggregate Folder (`domain/<aggregate>/`)
Every aggregate uses the same file names (omit files that don't apply; if only 1 file remains, flatten to `<aggregate>.rs`):
- `mod.rs` — `mod` + `pub use` re-exports only
- `aggregate.rs` — Aggregate root struct, private fields, behavior methods
- `entity.rs` — Child entities owned by the aggregate (if any)
- `value_objects.rs` — Validated newtypes (`<Aggregate>Id`, `Money`, etc.)
- `events.rs` — `<Aggregate>Event` enum
- `error.rs` — `<Aggregate>Error` enum
- `service.rs` — Pure cross-entity domain rules (only if needed)

### Standard Use-Case File (`application/commands/<action>.rs` & `queries/<query>.rs`)
Every command and query file follows the exact same 4-part top-to-bottom order:
1. **Input**: `pub struct <Verb><Noun>Command` (or `<Noun>Query`)
2. **Output**: `pub struct <Verb><Noun>Result` (or `<Noun>View`)
3. **Handler**: `pub struct <Verb><Noun>Handler { ... }` with `pub fn new(...)` and `pub async fn execute(&self, input: ...) -> Result<..., ApplicationError>`
4. **Tests**: `#[cfg(test)] mod tests` using `adapters/outbound/in_memory/`

### Standard Adapter Folders
- **Inbound (`adapters/inbound/<transport>/`)**: `mod.rs`, `router.rs` (wiring), `dto.rs` (external request/response), `error_mapper.rs` (`ApplicationError` -> transport error), and `handlers/<topic>.rs` (thin: parse -> execute -> map).
- **Outbound (`adapters/outbound/<tech>/`)**: `mod.rs`, `models.rs` (DB/API structs), `mappers.rs` (`TryFrom`/`From` conversions), and `<aggregate>_repo.rs` (or `<service>_client.rs`). If `models.rs` or `mappers.rs` grows large, split into `<topic>_models.rs` / `<topic>_mappers.rs` or topic subfolders (`postgres/order/{mod.rs, model.rs, mapper.rs, repo.rs}`).

### Uniform Naming, Visibility, Constants/Enums, Comments & Error Flow
- **No comments in code**: Do **not** write inline `//` or block `/* */` comments in source files. Express intent through clear module, type, method, and variable names instead.
- **Centralize all `enum`s and `const`s in `libs/common`:**
  - Put every `enum` in `libs/common/src/enums/<topic>.rs` (re-exported from `libs/common/src/enums/mod.rs`).
  - Put every `const` in `libs/common/src/constants/` (grouped by topic).
  - Never leave `const`s, `enum`s, or magic numbers/strings inline inside feature crates (`domain/`, `application/`, `adapters/`); import them from `common::enums::*` and `common::constants::*`.
  - Keep `libs/common` free of framework/I/O dependencies so `domain` can depend on `common` without breaking the Dependency Rule.
- **Naming**: Commands `<Verb><Noun>Command` + `Handler`; Queries `<Name>Query` + `View` + `Handler`; Adapters `<Tech><Port>` (`PgOrderRepo`, `InMemoryOrderRepo`, `StripePaymentGateway`).
- **Imports**: Place all `use` statements at the top of the file (except test-only imports inside `#[cfg(test)] mod tests`). Never place `use` statements inside functions, blocks, or mid-file. Import used modules and items with `use` rather than repeating long crate-qualified paths at call sites; call the imported module or item by its short name.
- **Visibility**: Private by default (`private` -> `pub(super)` -> `pub(crate)` -> `pub` only at layer boundaries).
- **No pass-through wrappers**: Do not add or keep a function whose only behavior is to forward its arguments to one other function and return the result. Call the target directly and remove the pass-through function. Keep a wrapper only when it performs meaningful validation, mapping, orchestration, error translation, or resource management.
- **Threading (`libs/common/src/threading`)**: Never call raw `std::thread::spawn` in feature crates. Use `common::threading::spawn_named` for one-shot background tasks, `common::threading::spawn_registered` / `spawn_worker` (respecting `StopReceiver`) for long-running workers/pollers, and call `common::threading::shutdown_all()` on shutdown.
- **Error flow**: Never skip layers. `DomainError` -> `ApplicationError` -> Transport error (mapped in `error_mapper.rs`).

---

## 3. DDD Building Blocks in Idiomatic Rust

### Value Objects — make invalid states unrepresentable
Wrap primitives in newtypes with private inner fields and fallible constructors (`try_new` / `TryFrom`). Once constructed, a value object is guaranteed valid everywhere in `domain` and `application`.

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidEmailError;

impl Email {
    pub fn try_new(raw: impl Into<String>) -> Result<Self, InvalidEmailError> {
        let value = raw.into().trim().to_lowercase();
        if value.contains('@') && value.len() >= 3 {
            Ok(Self(value))
        } else {
            Err(InvalidEmailError)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
```

### Entities & Aggregates — behavior over setters
- Give every entity a typed ID newtype (`struct OrderId(Uuid);`), never raw `Uuid` or `i64` in domain signatures.
- Keep aggregate fields **private**. Expose domain-verb methods (`order.confirm()`, `order.cancel(reason)`) that enforce invariants and return `Result<Vec<OrderEvent>, OrderError>` (or record events internally).
- Model lifecycle states with **enums** (or typestates) instead of `bool` flags (`is_paid`, `is_cancelled`).
- **Reference other aggregates by ID only** (`customer_id: CustomerId`), never by holding another aggregate's struct or `Arc<Mutex<...>>`. One transaction = one aggregate.

```rust
pub struct Order {
    id: OrderId,
    customer_id: CustomerId,
    status: OrderStatus,
    lines: Vec<OrderLine>,
}

impl Order {
    pub fn confirm(&mut self) -> Result<OrderEvent, OrderError> {
        if self.lines.is_empty() {
            return Err(OrderError::EmptyOrder);
        }
        match self.status {
            OrderStatus::Draft => {
                self.status = OrderStatus::Confirmed;
                Ok(OrderEvent::Confirmed { order_id: self.id })
            }
            OrderStatus::Confirmed | OrderStatus::Cancelled => {
                Err(OrderError::InvalidTransition { from: self.status })
            }
        }
    }
}
```

### Domain Services & Domain Errors
- Put cross-aggregate pure business calculations (e.g., pricing/discount rules that don't belong to a single entity) in a **domain service** function or struct taking domain types and returning domain `Result`.
- **Domain errors** describe business rule failures (`OrderError::InsufficientStock`), never infrastructure failures (`sqlx::Error`, HTTP `500`). Infrastructure errors belong in `PortError` / `RepositoryError` or `ApplicationError`.

### Bounded Contexts & Anti-Corruption Layer (ACL)
- Each bounded context gets its own module or crate (`ordering`, `billing`, `inventory`) with its own models—do not share one giant `User` struct across all contexts.
- When calling an external API or another context, translate external schemas into local domain types inside the **adapter** (the Anti-Corruption Layer) so upstream schema changes never ripple into `domain`.

---

## 4. Ports & Adapters in Idiomatic Rust

### Outbound Ports (Repository, Clock, Gateway, EventBus)
Define outbound ports as traits in `domain` (or `application` for app-level services like `IdGenerator` / `UnitOfWork`):
- Speak in **domain language**, not SQL/HTTP: `save(&self, order: &Order)`, `find_by_id(&self, id: OrderId) -> Result<Option<Order>, RepoError>`, never `execute_query` or `fetch_json`.
- Keep port traits small and cohesive (Interface Segregation: `OrderReader` vs `OrderWriter` if callers only need one).

### Static Dispatch vs `Arc<dyn Port>`
Pick one deliberately:
- **Static dispatch (generics)** (`pub struct PlaceOrder<R: OrderRepository> { repo: R }`): zero-cost, works cleanly with native `async fn` in traits (Rust 1.75+ RPITIT). Best when the service has 1–3 dependencies and no dynamic plugin swapping.
- **Dynamic dispatch (`Arc<dyn Port>`)**: avoids viral `<R, C, E>` type parameters across app state and inbound handlers. For async methods on `dyn Port`, use `#[async_trait]` or return a boxed future (`Pin<Box<dyn Future<Output = ...> + Send + '_>>`).

### Adapter Mapping (Keep `serde` & `sqlx` out of `domain`)
Define transport/persistence structs inside the adapter and convert at the boundary:

```rust
// In adapters/outbound/postgres_order_repo.rs
#[derive(sqlx::FromRow)]
struct OrderRow {
    id: uuid::Uuid,
    status: String,
    // ...
}

impl TryFrom<OrderRow> for Order {
    type Error = RepoError;
    fn try_from(row: OrderRow) -> Result<Self, Self::Error> {
        // Rehydrate domain aggregate via validated constructors
        todo!()
    }
}
```

Same for inbound HTTP/IPC adapters: `CreateOrderRequest` (`#[derive(Deserialize)]`) -> `PlaceOrderCommand` -> `use_case.execute(cmd)` -> `CreateOrderResponse` (`#[derive(Serialize)]`).

---

## 5. Application Layer (Use Cases)

Each use case should be a focused, single-purpose handler:
1. Validate/parse input command (or accept already-validated domain types).
2. Load aggregate(s) via outbound repository port.
3. Invoke domain behavior (`aggregate.do_something(...)`).
4. Persist updated aggregate and publish/dispatch domain events via outbound ports.
5. Return a minimal output DTO or `Result<(), AppError>`.

Keep **zero business rules** in the use case—only orchestration.

---

## 6. Testing Strategy

Hexagonal + DDD makes testing fast and mock-framework-free:

1. **Domain unit tests** (`domain/`): Synchronous, zero I/O, zero fakes. Test every invariant, value object validation, and state transition directly.
2. **Application use-case tests** (`application/`): Implement outbound ports with lightweight **in-memory fakes** (`InMemoryOrderRepo` backed by `Mutex<HashMap<OrderId, Order>>`). Verify orchestration, error mapping, and emitted events in milliseconds.
3. **Adapter contract/integration tests** (`adapters/`): Test real Postgres/HTTP/IPC adapters against real or containerized dependencies to verify SQL queries, serialization, and error translation.

---

## 7. Review Checklist & Anti-Patterns

Before finishing any hexagonal/DDD change, verify:
- [ ] Does `domain` compile without any DB, HTTP, UI, or serialization framework imports?
- [ ] Are value objects validated at construction so invalid states cannot exist in `domain`?
- [ ] Do aggregates enforce invariants through methods rather than exposing `pub` fields or setters?
- [ ] Do outbound port traits use domain types (`Order`, `OrderId`), not DTOs or DB rows?
- [ ] Are `serde` / `sqlx` / HTTP status codes confined to `adapters/`?
- [ ] Are all `use` imports placed at the top of each file (no mid-file or function-scoped `use` statements outside `#[cfg(test)] mod tests`)?
- [ ] Are there zero inline/block comments (`//`, `/* */`) in the implementation?
- [ ] Are all `enum`s and `const`s placed in `libs/common/src/enums/` and `libs/common/src/constants/` rather than defined inline in feature code?
- [ ] Do all background threads use `common::threading` (`spawn_named`, `spawn_registered`, `spawn_worker`, and `shutdown_all`) instead of raw `std::thread::spawn`?
- [ ] Are domain and application logic covered by fast unit tests using in-memory port fakes?

**Common traps to reject:**
- **Anemic domain**: `domain` only has `#[derive(Serialize, Deserialize)] struct Order { pub status: String }` and all logic lives in `application/` or `handlers/`.
- **Leaky repository port**: `fn query(&self, sql: &str)` or returning `sqlx::Error` from a domain trait.
- **Cross-aggregate object graphs**: `Order` holding `Customer` instead of `CustomerId`.
- **Over-abstraction**: Creating 6 traits and 4 crates for trivial pass-through CRUD with no invariants.

---

## 8. Commit Convention

Use **Conventional Commits** with imperative, lowercase summaries scoped to the Hexagonal/DDD layer or bounded context:

```text
<type>(<scope>): <imperative summary>
```

- **Types**: `feat`, `fix`, `refactor`, `test`, `perf`, `docs`, `chore`
- **Scopes**:
  - Single-context: `domain`, `application`, `adapters`, `adapters/postgres`, `adapters/http`, `bootstrap`
  - Multi-context: `<context>/<layer>` (e.g., `ordering/domain`, `billing/adapters`)
  - Omit scope only when a commit wires a small end-to-end slice across layers (`feat: ...`).

### Recommended Commit Order (Keep Commits Focused by Layer)
Split large features by layer so each commit compiles, passes tests, and is easy to review:
1. `feat(domain): add Order aggregate and OrderRepository port`
2. `feat(application): add PlaceOrder command handler with in-memory tests`
3. `feat(adapters): implement PgOrderRepo and HTTP order handlers`
4. `feat(bootstrap): wire order use cases into app container`
5. `refactor(ordering): split commands into order and payment subfolders`

