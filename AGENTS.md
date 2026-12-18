# Repository Guide

- **Branches:** active development lands on `prototypes`; this repository was initialized locally on `prototypes` with no remote. Never work on or modify `dev` if one is later created for release purposes without checking its contents first.
- **Layout:** the workspace root is a virtual Cargo workspace whose single library crate is the sibling directory `vaelenv/` (never `crates/`). The crate has no CLI, no JS engine and no product dependencies; hosts consume it independently.
- **Quality gates:** run, from the repository root:
  1. `cargo fmt --all -- --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo test --workspace`
  4. `cargo test --doc --workspace` (nextest does not run doctests)
  Also verify the schema fixtures with an external draft 2020-12 validator and the ESM/TS fixtures with the runtimes available; see `docs/schema-v1.md` and `vaelenv/tests/fixtures/README.md`. Report actual command output; never report a check as passing without running it.
- **Toolchain:** Rust `1.100.0` pinned in `rust-toolchain.toml`; `rust-version = "1.100"`, edition 2024. Change both together, or neither.
- **Security invariants:** Rust code forbids unsafe code (`#![forbid(unsafe_code)]`). Discovery is not authorization: the crate must not load, execute, canonicalize or implicitly read the process current directory, and probe results must never be presented as proof that later loading is safe. Keep link authorization, verified-byte loading, budgets and host policy in consuming hosts.
- **Assets are a contract:** `vaelenv/assets/vael-env.js` (inert `vael:env` identity shim), `vael-env.d.ts` (standalone ambient types) and `vaelenv.schema-v1.json` (common-subset schema) must stay in sync with `docs/schema-v1.md`, `docs/host-adapter-contract.md` and the fixtures. Schema or type acceptance must never be documented as host acceptance or integration.
- **Git identity:** commits in this repository use the local `x0craft` git identity. Do not create a remote or publish from this checkout unless instructed.
