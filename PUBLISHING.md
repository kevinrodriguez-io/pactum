# Publishing & Releasing `pactum`

This guide covers releasing new versions of `pactum` to [crates.io](https://crates.io) and verifying end-user installation for both humans and coding agents.

---

## 1. Pre-Publish Verification

Make sure the working tree is clean, bindings are current, and every crate packages cleanly:

```bash
bash scripts/verify-examples.sh --offline-only
bash scripts/publish.sh --dry-run
```

If you haven't authenticated Cargo on this machine yet:

1. Create an API token at <https://crates.io/settings/tokens> with `publish-new` and `publish-update` scopes.
2. Run:
   ```bash
   cargo login
   ```

---

## 2. Publish Crates in Topological Order

`pactum` consists of 7 publishable crates that must reach crates.io in dependency order:

1. `pactum-syntax` *(shared `syn`/`quote` expansion engine — no internal deps)*
2. `pactum-annotations-macros` *(depends on `pactum-syntax`)*
3. `pactum-annotations` *(depends on `pactum-annotations-macros`)*
4. `pactum-core` *(depends on `pactum-annotations`)*
5. `pactum-macros` *(depends on `pactum-syntax`)*
6. `pactum` *(facade crate — depends on `pactum-annotations`, `pactum-core`, `pactum-macros`)*
7. `cargo-pactum` *(CLI `cargo pactum` / `pactum` — depends on `pactum-annotations`, `pactum-core`, `uniffi`)*

When bumping versions for a new release, update `[workspace.package].version` and internal crate versions in `[workspace.dependencies]` in root `Cargo.toml` (all 7 publishable crates inherit `version.workspace = true`).

Run the automated publish script (it waits 20s between fresh uploads so crates.io's sparse index updates, automatically skips already-published crates, and automatically waits/retries on `429 Too Many Requests` rate limits):

```bash
bash scripts/publish.sh
```

To resume explicitly from a specific crate:

```bash
bash scripts/publish.sh --from cargo-pactum
```

> **Note:** `uniffi-bindgen` (a standalone excluded helper crate invoked via `--manifest-path uniffi-bindgen/Cargo.toml`) and `examples/*` are internal-only and do not need to be published (the `cargo-pactum` CLI embeds UniFFI 0.31.2 directly for Python, Kotlin, and Swift).

---

## 3. Tag the Release & Verify End-User Installation

1. **Tag & push:**
   ```bash
   git tag v0.1.0
   git push origin main --tags
   ```

2. **Verify human CLI installation (from crates.io):**
   ```bash
   cargo install cargo-pactum
   cargo pactum --version
   mkdir /tmp/pactum-e2e && cd /tmp/pactum-e2e
   cargo pactum init demo --with-logic
   cargo pactum add operation create_item --method POST --path /api/items --body CreateItemBody --response ItemView --status 201
   cargo test --workspace
   cargo pactum check
   ```

3. **Verify coding-agent skill installation:**
   ```bash
   npx skills add kevinrodriguez-io/pactum
   # Or offline via the CLI:
   cargo pactum skill --global
   ```

---

## 4. Publish `@pactum/client` to npm

Keep `packages/pactum-client/package.json` `"version"` aligned with `[workspace.package].version` in root `Cargo.toml`, then verify and publish:

```bash
cd packages/pactum-client
npm install
npm test
npm publish --access public
```
