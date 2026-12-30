/**
 * Standalone ambient types for the portable `vael:env` module (v1 common
 * subset). This declaration describes the data shapes in
 * `vaelenv.schema-v1.json`; schema or type acceptance does not imply that
 * any host accepts or preserves a given value — each host keeps its own
 * semantic validator and policy.
 *
 * Statically expressible schema v1 rules (version marker, alias
 * conflicts, exclusive source forms, closed detailed specs, enums,
 * nonempty `os` lists) are encoded in these types and exercised by the
 * paired positive/negative fixtures under `tests/fixtures/types/`.
 * The remaining type/schema differences are unavoidable in TypeScript
 * (nonempty/whitespace string patterns, duplicate `os` entries,
 * shorthand grammar, map-key semantics, and values that reach the
 * helpers through variables, spreads or casts instead of fresh
 * literals) and are enumerated in `docs/schema-v1.md`.
 *
 * Include this file once in a host's type output. Including it twice, or
 * alongside a host declaration of the same `vael:env` module, produces
 * duplicate declarations.
 */

declare module "vael:env" {
  /**
   * Portable project metadata. The four named fields are string-typed in
   * schema v1; additional fields are host-owned extensions.
   */
  export interface VaelEnvProjectConfig {
    /** Project identifier. */
    id?: string;
    /** Display name. */
    name?: string;
    /** Project version string (opaque to this module). */
    version?: string;
    /** Human-readable description. */
    description?: string;
    /** Host-owned project extension fields. */
    [field: string]: unknown;
  }

  /**
   * Portable install scope. Only values with the same meaning in every
   * current host are in the common subset: `global` is deliberately
   * excluded because it means machine-wide in Vaelget but user-scoped in
   * Vaelhearth, and `host`/`system` are host synonyms outside the subset.
   */
  export type VaelEnvInstallScope = "project" | "user" | "machine";

  /** Portable desired presence. `absent` is a Vaelget-only extension. */
  export type VaelEnvEnsure = "present" | "latest";

  /** Portable operating-system selector. */
  export type VaelEnvTargetOs = "linux" | "macos" | "windows" | "any";

  /**
   * Nested package source. Exactly one source form may be used per
   * package: either this nested `source`, or the flat
   * `provider`/`package`/`path`/`registry` fields — never both.
   */
  export type VaelEnvPackageSource =
    | {
        type: "vpkg";
        /** Native package identifier. */
        package?: string;
        /** Local package or manifest path. */
        path?: string;
        /** Registry name. */
        registry?: string;
      }
    | {
        type: "ospm";
        /** OS/package-manager provider identifier. */
        provider: string;
        /** Provider-native package name. */
        package: string;
      };

  /**
   * Fields shared by every detailed-spec variant. Known fields only:
   * host-only fields (`arch`, `dependsOn`, `reboot`, `acceptDemands`,
   * `sideBySide`, `ensure: "absent"`, …) are outside the common subset
   * and rejected by schema v1 so their absence of portability is
   * visible instead of silent. Semantic checks (identifier derivation,
   * map-key agreement, provider/scope support, shorthand parsing) stay
   * with each host's validator. Unavoidable type/schema differences
   * (nonempty-string patterns, duplicate `os` values, values arriving
   * through variables or casts rather than fresh literals) are listed
   * in `docs/schema-v1.md`; schema v1 remains the runtime data
   * contract.
   */
  export interface VaelEnvPackageSpecBase {
    /** Step/package identifier. In map form the key may supply it. */
    id?: string;
    /** Exact version request, preserved verbatim for the host to interpret. */
    version?: string;
    /** Desired presence (`present`/`latest` only in the portable subset). */
    ensure?: VaelEnvEnsure;
    /**
     * Operating system selector(s). The list form is a nonempty tuple,
     * so `os: []` is a type error exactly as schema v1 rejects it;
     * duplicate entries are only rejected by the schema (see
     * `docs/schema-v1.md`).
     */
    os?: VaelEnvTargetOs | readonly [VaelEnvTargetOs, ...VaelEnvTargetOs[]];
  }

  /**
   * Scope spelling: `scope`, its alias `target`, or neither — never
   * both. Encoding the alias pair as a union makes
   * `{ scope: "user", target: "machine" }` a type error, matching
   * schema v1's conflict rule.
   */
  export type VaelEnvPackageScopeFields =
    | { scope: VaelEnvInstallScope; target?: never }
    | { target: VaelEnvInstallScope; scope?: never }
    | { scope?: never; target?: never };

  /**
   * Source spelling: exactly one form per package.
   *
   * - Nested: `source` set, every flat field `never`.
   * - Flat native with provider: `provider: "vpkg"`, flat fields free.
   * - Flat with any other (or no) provider string: `path`/`registry`
   *   are `never`, so a non-`vpkg` provider carrying them is a type
   *   error. A dynamically typed `provider` variable combined with
   *   `path`/`registry` therefore requires narrowing it to the
   *   `"vpkg"` literal form — the same restriction schema v1 applies
   *   at runtime.
   * - Flat native without provider: `package`/`path`/`registry` free.
   */
  export type VaelEnvPackageSourceFields =
    | {
        source: VaelEnvPackageSource;
        provider?: never;
        package?: never;
        path?: never;
        registry?: never;
      }
    | {
        source?: never;
        provider: "vpkg";
        package?: string;
        path?: string;
        registry?: string;
      }
    | {
        source?: never;
        provider?: string;
        package?: string;
        path?: never;
        registry?: never;
      }
    | {
        source?: never;
        provider?: never;
        package?: string;
        path?: string;
        registry?: string;
      };

  /**
   * A detailed portable package request: the shared base plus exactly
   * one scope-spelling variant and exactly one source-spelling
   * variant. The statically expressible schema v1 conflicts (alias
   * pairs, exclusive source forms, non-`vpkg` provider with
   * `path`/`registry`) are type errors here, not just schema errors;
   * see the paired fixtures under `tests/fixtures/types/`.
   */
  export type VaelEnvPackageSpec = VaelEnvPackageSpecBase &
    VaelEnvPackageScopeFields &
    VaelEnvPackageSourceFields;

  /**
   * Portable `packages` section: an ordered list of shorthand strings or
   * detailed specs, or a map keyed by package/provider shorthand whose
   * values are version strings or detailed specs. Absence and emptiness
   * are distinct and both preserved.
   */
  export type VaelEnvPackages =
    | Array<string | VaelEnvPackageSpec>
    | Record<string, string | VaelEnvPackageSpec>;

  /**
   * Schema version marker: `schemaVersion` or its alias
   * `schema_version`, either spelling with the literal value `1`, or
   * neither — never both, never any other value. As a union member of
   * `VaelEnvConfig` this makes `schemaVersion: 2` and
   * `{ schemaVersion: 1, schema_version: 1 }` type errors matching
   * schema v1, instead of slipping through the config index
   * signature as `unknown`.
   */
  export type VaelEnvSchemaVersionFields =
    | { schemaVersion?: 1; schema_version?: never }
    | { schema_version?: 1; schemaVersion?: never };

  /**
   * Shared portable config object. `project`, `env` and `packages` are
   * the checked common subset; every other section (`tasks`, `jobs`,
   * `context`, `vault`/`vaults`, legacy `tools`, …) is a host-owned
   * extension whose shape this module does not define.
   */
  export interface VaelEnvConfigBase {
    /** Optional project metadata. */
    project?: VaelEnvProjectConfig;
    /** Environment overrides; portable values are strings. */
    env?: Record<string, string>;
    /** Optional package requests; never `null` in the portable subset. */
    packages?: VaelEnvPackages;
    /** Host-owned sections. */
    [section: string]: unknown;
  }

  /** A portable config: the checked base plus the version-marker rule. */
  export type VaelEnvConfig = VaelEnvConfigBase & VaelEnvSchemaVersionFields;

  /** Identity helper: returns `config` unchanged. */
  export function defineConfig<T extends VaelEnvConfig = VaelEnvConfig>(config: T): T;
  /** Identity helper: returns `project` unchanged. */
  export function defineProject<T extends VaelEnvProjectConfig = VaelEnvProjectConfig>(
    project: T,
  ): T;
  /** Identity helper: returns `packages` unchanged (unlike host wrappers of the same name). */
  export function definePackages(packages: VaelEnvPackages): VaelEnvPackages;
  /** Identity helper for a host-owned task section; returns `task` unchanged. */
  export function defineTask<T>(task: T): T;
  /** Identity helper for a host-owned job section; returns `job` unchanged. */
  export function defineJob<T>(job: T): T;
  /** Identity helper for a host-owned context section; returns `context` unchanged. */
  export function defineContext<T>(context: T): T;
  /** Identity helper: returns the portable string-valued `env` map unchanged. */
  export function defineEnv<T extends Record<string, string>>(env: T): T;
  /** Identity helper for a host-owned vault section; returns `vault` unchanged. */
  export function defineVault<T>(vault: T): T;

  /** The same eight identity helpers, frozen. */
  const _default: {
    defineConfig: typeof defineConfig;
    defineProject: typeof defineProject;
    definePackages: typeof definePackages;
    defineTask: typeof defineTask;
    defineJob: typeof defineJob;
    defineContext: typeof defineContext;
    defineEnv: typeof defineEnv;
    defineVault: typeof defineVault;
  };

  export default _default;
}
