# Adding Items to an Existing Contract

Follow these recipes when extending a `pactum` contract without breaking wire compatibility or leaking IO into contract/logic crates.

## Quick CLI Scaffolding

```bash
cargo pactum add rule sku_code
cargo pactum add model ProductView --fields "id:String,sku:String,priceCents:u64"
cargo pactum add operation create_product --method POST --path "/api/products" --body CreateProductBody --response ProductView --status 201
# Optional typed params/query/headers models and declared error statuses (400..=599); missing stub structs are scaffolded:
cargo pactum add operation get_product --method GET --path "/api/products/{id}" --response ProductView --params ProductPathParams --query ProductQuery --headers TenantHeaders --errors 404,409
cargo pactum add command ArchiveProduct --reply OkView --fields "id:String"
cargo pactum add logic quote_line_total
cargo pactum add logic validate_product_draft
```

---

## Recipe 1: Add a New HTTP Operation

1. **Define request/response models** with `#[export]` and `Model`:
   ```rust
   #[export]
   #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
   #[serde(rename_all = "camelCase")]
   pub struct CreateProductBody {
       #[check(rule = sku_code)]
       pub sku: String,
       #[norm(trim)]
       #[check(string(min = 1, max = 120))]
       pub title: String,
       #[check(number(min = 1))]
       pub price_cents: i64,
   }

   #[export]
   #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
   #[serde(rename_all = "camelCase")]
   pub struct ProductView {
       pub id: String,
       pub sku: String,
       pub title: String,
       pub price_cents: i64,
   }
   ```
2. **Register the operation with `@ METHOD "/path" = status` inside `contract!`:**
   ```rust
   contract! {
       name: "catalog",
       operations: [
           /// Create a product.
           create_product(CreateProductBody) -> ProductView @ POST "/api/products" = 201 errors [409],
           get_product() -> ProductView @ GET "/api/products/{id}" = 200 params ProductPathParams query ProductQuery headers TenantHeaders errors [404],
       ],
       models: [CreateProductBody, ProductView],
   }
   ```
   Leading `///` comments become the operation `doc` (OpenAPI `summary` = first line, `description` = full text when multi-line, Agent Tools `description`, TypeScript JSDoc). Mark retired endpoints with `#[deprecated]` or `#[pactum(deprecated)]` before the operation name to emit `deprecated: true` / `@deprecated`.

   *(Note: types referenced in `operations`, including optional `params`, `query`, and `headers` models, are automatically registered into schemas, and listing response/extra models in `models: [...]` keeps the catalog explicit.)*
3. **Bind the route in your host** using `Endpoint::CreateProduct` / `route_of(Endpoint.CREATE_PRODUCT)` instead of hardcoding `"/api/products"` in the host.

---

## Recipe 2: Add a WebSocket Command or Event

1. **Add the reply type** (if new) and add it to `models: [...]` in `contract!`.
2. **Add the variant** to your command enum with `#[reply(ReplyType)]`:
   ```rust
   #[export(reply_enum = CatalogReply)]
   #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Model)]
   #[serde(tag = "command", rename_all = "camelCase")]
   pub enum CatalogCommand {
       #[reply(ProductView)]
       #[serde(rename_all = "camelCase")]
       UpdateTitle {
           #[norm(trim)]
           #[check(string(min = 1, max = 120))]
           product_id: String,
           #[norm(trim)]
           #[check(string(min = 1, max = 120))]
           new_title: String,
       },
   }
   ```
   > **Critical Serde Pitfall:** Enum-level `#[serde(rename_all = "camelCase")]` renames the variant tag (`"updateTitle"`), **not** the fields inside struct variants! Always add `#[serde(rename_all = "camelCase")]` on each struct variant with multi-word fields so `productId` / `newTitle` match schemas and `PactumIssue.field`.
3. **If adding a server-pushed event**, add the variant to your `events` enum (also with `#[serde(rename_all = "camelCase")]` on struct variants).

---

## Recipe 3: Add or Evolve Fields Without Breaking Clients

`cargo pactum diff old.idl.json new.idl.json` enforces backwards compatibility:

- **Safe (non-breaking) additions:**
  - New `Option<T>` field annotated with `#[serde(default)]` (required for `Format::Binary` MessagePack named maps & JSON compatibility with older clients!).
  - Relaxing `min` / `max` bounds or adding a new `one_of` option, new operation, new command variant, or new event.
- **Breaking changes (caught by `diff`):**
  - Adding a required (non-`Option`) field to an existing request/response struct.
  - Tightening `string(max = ...)` / `number(max = ...)` / removing a `one_of` option.
  - Renaming a wire field, changing its type, or changing an operation's route/response type.

```rust
#[serde(default)]
#[norm(trim)]
#[check(string(max = 280))]
pub subtitle: Option<String>,
```

---

## Recipe 4: Add Reusable Rules & Cross-Field Constraints

- **Single-field pipeline (`define_rule!`):**
  ```rust
  define_rule! {
      pub rule sku_code: String => [
          norm(trim, uppercase),
          check(string(min = 3, max = 24), charset("A-Z0-9_-")),
      ];
  }
  ```
- **Custom procedural rule (`#[pactum_rule]`):**
  ```rust
  #[pactum_rule(code = "INVALID_CHECKSUM")]
  pub fn luhn_like(val: &mut String) -> Result<(), &'static str> { ... }
  ```
- **Cross-field invariant (`#[constraint]`):**
  Always set `field` to the **wire key** (e.g. `"salePriceCents"`, not `"sale_price_cents"` if `rename_all = "camelCase"` is active):
  ```rust
  #[constraint(
      self.sale_price_cents <= self.price_cents,
      code = "SALE_EXCEEDS_PRICE",
      field = "salePriceCents",
      reason = "sale price cannot exceed regular price"
  )]
  ```

---

## Recipe 5: Add Shared Pure Business Logic (`#[export] pub fn`)

Share **any** pure, deterministic business logic outside `contract!` (in `src/logic.rs` or a `*-logic` crate), not just validation (including pricing calculations, state transitions, permission/eligibility checks, derived views, parsers, and draft validation), so all surfaces behave identically:

```rust
use pactum::{export, validate_model, Error};

/// Deterministic pricing helper shared identically across client UI and backend checkout.
#[export]
pub fn quote_line_cents(unit_price_cents: i64, qty: u32, discount_bps: u16) -> i64 {
    let gross = unit_price_cents.saturating_mul(i64::from(qty));
    let discount = gross.saturating_mul(i64::from(discount_bps.min(10_000))) / 10_000;
    gross.saturating_sub(discount)
}

#[export]
pub fn validate_product_draft(sku: &str, title: &str, price_cents: i64) -> Result<CreateProductBody, Error> {
    validate_model(CreateProductBody {
        sku: sku.to_string(),
        title: title.to_string(),
        price_cents,
    })
}
```

Any `#[export] pub fn` is automatically exposed across Swift, Kotlin, Java, C#, Python, Browser WASM, and Node.js WASM when bindings are regenerated — no separate Node addon wrapper is needed.

---

## Recipe 6: Verify & Regenerate After Every Change

```bash
# 1. Unit + round-trip tests (JSON + Binary) & contract isolation lint
cargo test --workspace && cargo pactum check

# 2. Check for accidental breaking changes against saved IDL
cargo pactum diff contract.idl.json new.idl.json
# Optional: when retiring/replacing temporary placeholder models (including inside Option/Vec/map wrappers) with new typed structs (rather than mutating a retained model in place):
cargo pactum diff --refine LiveJsonReply contract.idl.json new.idl.json

# 3. Regenerate target bindings
cargo pactum bindgen --lang wasm --out frontend/src/generated --release
cargo pactum bindgen --lang python --out backend/generated
cargo pactum bindgen --lang swift --out ios/App/Generated
cargo pactum bindgen --lang kotlin --out android/app/src/main/java
```
