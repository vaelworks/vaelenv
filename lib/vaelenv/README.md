# vaelenv

Ordered `vaelenv` entry discovery and versioned `vael:env` authoring assets (inert ESM shim, ambient types, portable JSON schema), with no loading or execution.

[![Neotales](https://github.com/neotales/brand/raw/main/assets/logo.png)](https://github.com/vaelworks/vaelenv)

By [x0craft](https://github.com/x0craft).

Vaelget, Vaelhearth and Vaelworks consume this Blood package
independently. It shares declarations, not a host: no CLI, no JS engine,
no product dependencies, and no filesystem access except through probe
helpers callers explicitly choose (`needs { std.sys.Fs }`). Discovery
finds a candidate path; it is not authorization to read or run it.

## Install

```blood
Dep {
    name: "vaelenv"
    source: .Git { url: "https://github.com/vaelworks/vaelenv.git", branch: "dev", path: "lib/vaelenv" }
}
```

## What you can do

**Probe a validated name table.** 🧭 The ten portable names come
built in; host tables pair any basename with an explicit format
(including a bare `.vaelenv` as `Format.Dotenv`). Search is absolute
and lexical, missing candidates are skipped, and real probe errors
come back with the candidate path.

```blood
let root = match std.path.host_flavor() {
    .Windows => "C:\\",
    .Posix => "/",
}

let names = vaelenv.EntryNames.new([
    vaelenv.EntrySpec.new("vaelenv.yaml", .Yaml),
    vaelenv.EntrySpec.new(".vaelenv", .Dotenv),
])?
assert names.classify(std.path.join_in(std.path.host_flavor(), root, "p/.vaelenv")) == .Some(.Dotenv)

let entry = vaelenv.EntryNames.portable_v1().find_up(
    std.path.join_in(std.path.host_flavor(), root, "project/sub"),
) { path =>
    try vaelenv.probe_regular_file(path)
}?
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
live in the repository's `docs/host-adapter-contract.md`; this package
claims no host integration.

## Licence

[MIT](../../LICENSE.md)
