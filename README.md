# vaelenv

Share `vaelenv` declarations between hosts, without sharing a host: ordered entry discovery plus versioned `vael:env` authoring assets, in one dependency-free Blood library.

[![Neotales](https://github.com/neotales/brand/raw/main/assets/logo.png)](https://github.com/vaelworks/vaelenv)

By [x0craft](https://github.com/x0craft).

This repository is a Blood workspace (`workspace.blood`) with a single
library package, [`lib/vaelenv`](lib/vaelenv/). There is no CLI, no JS engine
and no product dependency: hosts such as Vaelget and Vaelhearth consume
the library independently, each keeping its own loading, trust,
normalization and policy. A declaration is a request, not permission to
read the environment, install a package or run code.

## Install

Add `vaelenv` to your `package.blood` via Git:

```blood
Dep {
    name: "vaelenv"
    source: .Git { url: "https://github.com/vaelworks/vaelenv.git", branch: "dev", path: "lib/vaelenv" }
}
```

(Or pin a tag/commit with `blood pkg add github:vaelworks/vaelenv@<tag-or-rev> --path lib/vaelenv`.)

## What you can do

**Discover an entry without reading it.** 🔎 Tables are validated
`(basename, format)` pairs — the ten portable names, or your own
host table — probed by a callback you supply over absolute, lexical
paths. Missing candidates are skipped; other probe errors stop the
search with the candidate path attached. A probe result authorizes
nothing: loading stays yours.

```blood
let root = match std.path.host_flavor() {
    .Windows => "C:\\",
    .Posix => "/",
}
let start = std.path.join_in(std.path.host_flavor(), root, "project/sub/dir")

let entry = vaelenv.EntryNames.portable_v1().find_up(start) { path =>
    try vaelenv.probe_regular_file(path)
}?
```

**Author portable declarations.** ✨ `vael:env` is an inert shim: every
helper returns its input unchanged, and the default export is the same
frozen namespace. Nothing registers, validates or mutates.

```ts
import { defineConfig, definePackages } from "vael:env";

export default defineConfig({
  packages: definePackages(["acme/runtime@1.2.3"]),
});
```

**Validate the common subset.** 🧩 `SCHEMA_V1_JSON` (draft 2020-12)
checks the portable data shape — open root for host-owned sections,
checked `project`/`env`/`packages`, alias conflicts and exclusive
source forms — with positive/negative fixtures pinning the boundary.
Schema acceptance does not imply host support; each host's semantic
validator still decides.

## Boundaries

- Discovery is not authorization. Link policy, verified-byte loading,
  budgets, overlays, scope defaults and execution stay in hosts.
- An adapter must reject a file that mixes a legacy registering module
  with a portable `vael:env` default, rather than discard either;
  legacy-only and portable-only evaluations keep existing host
  behaviour. Detection is by tracking shim loads during evaluation —
  the identity shim leaves exported values indistinguishable, so
  provenance is never inferred from a value. See the
  [host adapter contract](docs/host-adapter-contract.md).
- Host-only behaviours (Vaelget's symlink skipping and named-export
  precedence, Vaelhearth's search order, overlays and lossy
  conversion, and more) are enumerated in that contract and must not
  disappear when a host adopts this package.
- Nothing here claims integration with any host. Runtime and type
  integration tests belong to the future adapter work.

## Repository layout

| Path | What it is |
| --- | --- |
| [`lib/vaelenv/`](lib/vaelenv/) | The `vaelenv` Blood library package: discovery, embedded assets, tests and fixtures. |
| [`docs/schema-v1.md`](docs/schema-v1.md) | The portable common-subset contract and its documented extensions. |
| [`docs/host-adapter-contract.md`](docs/host-adapter-contract.md) | Ingestion, mixed-source rejection and preserved host behaviours. |

## Develop

Use Blood `0.0.26` (pinned in `workspace.blood`). From the workspace
root:

```sh
blood check
blood lint
blood test
```

Work on the `dev` branch (the previous Rust implementation is archived at `rust-archive`). See `AGENTS.md`.

## Licence

[MIT](LICENSE.md)
