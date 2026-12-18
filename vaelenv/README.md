# vaelenv

Ordered `vaelenv` entry discovery and versioned `vael:env` authoring assets (inert ESM shim, ambient types, portable JSON schema), with no loading or execution.

[![Neotales](https://github.com/neotales/brand/raw/main/assets/logo.png)](https://github.com/vaelworks/vaelenv)

<!-- badges: crates.io, docs.rs, CI. Add once the crate name and first version exist. -->

By [x0craft](https://github.com/x0craft).

Vaelget, Vaelhearth and Vaelworks consume this crate independently.
It shares declarations, not a host: no CLI, no JS engine, no product
dependencies, and no filesystem access except through probe helpers
callers explicitly choose. Discovery finds a candidate path; it is
not authorization to read or run it.

## Install

```sh
cargo add vaelenv
```

## What you can do

**Probe a validated name table.** 🧭 The ten portable names come
built in; host tables pair any basename with an explicit format
(including a bare `.vaelenv` as `Format::Dotenv`). Search is absolute
and lexical, missing candidates are skipped, and real probe errors
come back with the candidate path.

```rust
use std::path::PathBuf;

use vaelenv::{probe_regular_file, EntryNames, Format};

// Discovery requires a platform-absolute directory on every OS
// (a Unix-style "/project" is only root-relative on Windows).
let root = if cfg!(windows) {
    PathBuf::from("C:\\")
} else {
    PathBuf::from("/")
};

let names = EntryNames::new([
    ("vaelenv.yaml", Format::Yaml),
    (".vaelenv", Format::Dotenv),
])
.expect("valid table");
assert_eq!(
    names.classify(&root.join("p").join(".vaelenv")),
    Some(Format::Dotenv)
);

let entry = EntryNames::PORTABLE_V1
    .find_up(&root.join("project").join("sub"), probe_regular_file)
    .expect("probe does not fail");
```

**Embed the inert `vael:env` module.** 📜 `MODULE_JS` is eight identity
helpers and a frozen default — no globals, registration or mutation.
`MODULE_DTS` is the matching standalone ambient declaration (include
it once per type output), and `SCHEMA_V1_JSON` is the v1 common-subset
schema with positive/negative fixtures.

```ts
import { defineConfig, definePackages } from "vael:env";

export default defineConfig({
  packages: definePackages(["acme/runtime@1.2.3"]),
});
```

Hosts keep loading, trust, normalization and policy, including the
rule that a file mixing a legacy registering module with a portable
default is rejected rather than partially discarded. The full rules
live in the repository's `docs/host-adapter-contract.md`; this crate
claims no host integration.

## Licence

[MIT](../LICENSE.md)
