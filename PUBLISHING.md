# Publishing & Releasing `pactum`

This guide walks through renaming the GitHub repository, publishing all 7 crates to [crates.io](https://crates.io), and verifying end-user installation for both humans and coding agents.

---

## 1. Rename the GitHub Repository (`wire` -> `pactum`)

1. On GitHub, open **Settings -> General -> Repository name**, rename **`wire`** to **`pactum`**, and save.
   *(GitHub automatically redirects `kevinrodriguez-io/wire` -> `kevinrodriguez-io/pactum`, and all `Cargo.toml` / README / skill links in this repo already point to `https://github.com/kevinrodriguez-io/pactum`.)*
2. Update your local git remote and directory name:
   ```bash
   git remote set-url origin https://github.com/kevinrodriguez-io/pactum.git
   # Optional: rename your local folder
   cd .. && mv wire pactum && cd pactum
   ```

---

## 2. Pre-Publish Verification

Make sure the tree is clean, bindings are current, and every crate packages cleanly:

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

## 3. Publish Crates in Topological Order

`pactum` consists of 7 publishable crates that must reach crates.io in dependency order:

1. `pactum-syntax` *(shared `syn`/`quote` expansion engine — no internal deps)*
2. `pactum-annotations-macros` *(depends on `pactum-syntax`)*
3. `pactum-annotations` *(depends on `pactum-annotations-macros`)*
4. `pactum-core` *(depends on `pactum-annotations`)*
5. `pactum-macros` *(depends on `pactum-syntax`)*
6. `pactum` *(facade crate — depends on `pactum-annotations`, `pactum-core`, `pactum-macros`)*
7. `cargo-pactum` *(CLI `cargo pactum` / `pactum` — depends on `pactum-annotations`, `pactum-core`, `uniffi`)*

Run the automated publish script (it waits 20s between crates so crates.io's sparse index updates before the next crate verifies):

```bash
bash scripts/publish.sh
```

> **Note:** `uniffi-bindgen` and `examples/*` are internal workspace members and do not need to be published (the `cargo-pactum` CLI embeds UniFFI 0.31.2 directly for Python, Kotlin, and Swift).

---

## 4. Tag the Release & Verify End-User Installation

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
