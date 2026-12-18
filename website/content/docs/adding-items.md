---
title: "Recipes: Evolving Contracts"
description: Step-by-step recipes for adding operations, WebSocket commands, backwards-compatible fields, rules, constraints, and shared logic.
section: Hosts & Clients
order: 11
keywords:
  - evolve rust api contract backwards compatible
  - cargo pactum diff breaking change detection
  - serde rename_all internally tagged enum pitfall
  - add websocket command operation pactum
---

Follow these recipes when extending an existing `pactum` contract without breaking wire compatibility or leaking IO into contract/logic crates.

## Quick CLI Scaffolding

```bash
cargo pactum add rule sku_code
cargo pactum add model ProductView --fields "id:String,sku:String,priceCents:u64"
cargo pactum add operation create_product --method POST --path "/api/products" --body CreateProductBody --response ProductView --status 201
cargo pactum add operation get_product --method GET --path "/api/products/{id}" --response ProductView --params ProductPathParams --query ProductQuery --headers TenantHeaders --errors 404,409
cargo pactum add command ArchiveProduct --reply OkView --fields "id:String"
cargo pactum add logic quote_line_total
cargo pactum add logic validate_product_draft
```

## Recipe 1: Add an HTTP Operation

1. Define request/response models with `#[export]` and `#[derive(Model)]`.
2. Register the operation inside `contract!`, using leading `///` comments for OpenAPI/TypeScript/Agent-Tools docs and `#[deprecated]` or `#[pactum(deprecated)]` for retired endpoints:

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

3. Bind the host route from `Endpoint::CreateProduct` / `route_of(Endpoint.CREATE_PRODUCT)` instead of hardcoding URL paths.

## Recipe 2: Add a WebSocket Command or Event

Add the reply model to `models: [...]` and annotate the command variant with `#[reply(ReplyType)]`:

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

> **Critical Serde Pitfall:** Enum-level `#[serde(rename_all = "camelCase")]` renames the variant tag (`"updateTitle"`), **not** fields inside struct variants. Always add `#[serde(rename_all = "camelCase")]` on each struct variant with multi-word fields.

## Recipe 3: Evolve Fields Without Breaking Clients

`cargo pactum diff` enforces wire compatibility in CI:

- **Non-breaking additions:**
  - New `Option<T>` field annotated with `#[serde(default)]` (required for `Format::Binary` MessagePack named maps and JSON compatibility with older peers).
  - Relaxing `min`/`max` bounds, adding a `one_of` option, adding a new operation/command/event, or marking an item `#[deprecated]`.
- **Breaking changes (caught by `diff` with exit code 1):**
  - Adding a required (non-`Option`) field to an existing struct.
  - Tightening `string(max = ...)`, `number(max = ...)`, or collection/map subschemas; adding new bounds/formats; or removing a `one_of` option.
  - Renaming a wire field, changing its type, toggling `#[serde(flatten)]`, or changing an operation's route, status, or response type.

```rust
#[serde(default)]
#[norm(trim)]
#[check(string(max = 280))]
pub subtitle: Option<String>,
```

## Recipe 4: Add Reusable Rules & Cross-Field Constraints

```rust
define_rule! {
    pub rule sku_code: String => [
        norm(trim, uppercase),
        check(string(min = 3, max = 24), charset("A-Z0-9_-")),
    ];
}

#[pactum_rule(code = "INVALID_CHECKSUM")]
pub fn luhn_like(val: &mut String) -> Result<(), &'static str> {
    // custom procedural rule
    Ok(())
}
```

For cross-field invariants, always set `field` to the **wire key** (e.g. `"salePriceCents"`):

```rust
#[constraint(
    self.sale_price_cents <= self.price_cents,
    code = "SALE_EXCEEDS_PRICE",
    field = "salePriceCents",
    reason = "sale price cannot exceed regular price"
)]
```

## Recipe 5: Verify & Regenerate After Every Change

```bash
# 1. Unit + round-trip tests and contract isolation lint
cargo test --workspace && cargo pactum check

# 2. Check for breaking contract changes against main (or saved IDL)
cargo pactum diff --against main -p catalog-contract

# Optional: when replacing a temporary placeholder model with a typed struct
cargo pactum diff --refine LiveJsonReply old.idl.json new.idl.json

# 3. Regenerate bindings
cargo pactum bindgen --all
```
