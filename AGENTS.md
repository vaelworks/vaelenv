# Repository Guide

- **Branches:** active Blood development lands on `dev` (the previous Rust implementation is archived at the `rust-archive` tag on `prototypes`).
- **Layout:** the workspace root (`workspace.blood`) contains a single library package at `lib/vaelenv/` (`lib/vaelenv/package.blood`). The package has no CLI, no JS engine and no product dependencies; hosts consume it independently.
- **Quality gates:** run, from the repository root:
  1. `blood check`
  2. `blood lint`
  3. `blood test`
  Also verify the schema fixtures with an external draft 2020-12 validator and the ESM/TS fixtures with the runtimes available; see `docs/schema-v1.md` and `lib/vaelenv/tests/fixtures/README.md`. Report actual command output; never report a check as passing without running it.
- **Toolchain:** Blood `0.0.28` pinned in `workspace.blood` (`toolchain: "0.0.28"`).
- **Security invariants:** `vaelenv` declares `caps: []` (with `test_caps: [.Env, .Fs]` for tests only) and uses no FFI or unsafe code. Discovery is not authorization: the package must not load, execute, canonicalize or implicitly read the process current directory, and probe results must never be presented as proof that later loading is safe. Keep link authorization, verified-byte loading, budgets and host policy in consuming hosts.
- **Assets are a contract:** `lib/vaelenv/assets/vael-env.js` (inert `vael:env` identity shim), `vael-env.d.ts` (standalone ambient types) and `vaelenv.schema-v1.json` (common-subset schema) must stay in sync with `lib/vaelenv/src/assets.blood` (pinned byte-for-byte by `assets_tests.blood`), `docs/schema-v1.md`, `docs/host-adapter-contract.md` and the fixtures. Schema or type acceptance must never be documented as host acceptance or integration.
- **Git identity:** commits in this repository use the local `x0craft` git identity. Do not push or publish from this checkout unless instructed.
