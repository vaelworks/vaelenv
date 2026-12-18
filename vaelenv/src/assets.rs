//! Embedded `vael:env` authoring assets.
//!
//! These are inert strings: consumers hand [`MODULE_JS`] to their own
//! module registry under [`MODULE_SPECIFIER`], include [`MODULE_DTS`]
//! once in type output, and validate data against [`SCHEMA_V1_JSON`]
//! where useful. Nothing here registers, loads or executes anything.

/// Canonical portable module specifier carried by these assets.
pub const MODULE_SPECIFIER: &str = "vael:env";

/// Inert ESM shim for `vael:env`.
///
/// All eight helpers (`defineConfig`, `defineProject`, `definePackages`,
/// `defineTask`, `defineJob`, `defineContext`, `defineEnv`,
/// `defineVault`) are the same identity function, and the frozen default
/// export holds those same functions. No globals, tagging, factories,
/// validation, registration or mutation:
///
/// ```js
/// import { defineConfig, definePackages } from "vael:env";
/// export default defineConfig({ packages: definePackages(["acme/runtime@1.2.3"]) });
/// ```
pub const MODULE_JS: &str = include_str!("../assets/vael-env.js");

/// Standalone ambient TypeScript declarations for `vael:env`, describing
/// the portable common subset. Statically expressible schema v1
/// conflicts (version marker, alias pairs, exclusive source forms)
/// are encoded as type errors here; the remaining type/schema
/// differences are documented in `docs/schema-v1.md` and pinned by the
/// paired fixtures in `tests/fixtures/types/`. Include this once in a
/// host's type output; a second inclusion (or a host declaration of
/// the same module) is a duplicate. Type acceptance does not imply
/// host acceptance — runtime/type integration with each host is
/// adapter work and is not claimed by this crate.
pub const MODULE_DTS: &str = include_str!("../assets/vael-env.d.ts");

/// JSON Schema (draft 2020-12) for the v1 common data subset.
///
/// Describes data, not JavaScript execution: an open root object,
/// optional `project` metadata and string-valued `env`, and an optional
/// non-null `packages` list/map of strings or detailed specs with
/// checked known fields, alias conflicts and exclusive source forms.
/// Other sections are host-owned extensions. Schema acceptance does not
/// imply host support; per-host semantic validation stays in adapters.
/// See `docs/schema-v1.md` in the repository for the full contract and
/// the fixtures under `tests/fixtures/schema-v1/`.
pub const SCHEMA_V1_JSON: &str = include_str!("../assets/vaelenv.schema-v1.json");
