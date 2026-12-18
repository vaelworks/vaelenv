/**
 * Standalone ambient types for the portable `vael:env` module (v1 common
 * subset). This declaration describes the data shapes in
 * `vaelenv.schema-v1.json`; schema or type acceptance does not imply that
 * any host accepts or preserves a given value — each host keeps its own
 * semantic validator and policy.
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
   * A detailed portable package request. Known fields only: host-only
   * fields (`arch`, `dependsOn`, `reboot`, `acceptDemands`,
   * `sideBySide`, `ensure: "absent"`, …) are outside the common subset
   * and are rejected by schema v1 so their absence of portability is
   * visible instead of silent. Semantic checks (identifier derivation,
   * map-key agreement, provider/scope support, shorthand parsing) stay
   * with each host's validator.
   */
  export interface VaelEnvPackageSpec {
    /** Step/package identifier. In map form the key may supply it. */
    id?: string;
    /** Nested source form; exclusive with the flat source fields. */
    source?: VaelEnvPackageSource;
    /**
     * Flat provider shorthand. A non-`vpkg` provider is the OSPM form
     * and must not also set `path` or `registry`.
     */
    provider?: string;
    /** Flat package name (native id, or provider package with `provider`). */
    package?: string;
    /** Flat local package/manifest path (native form only). */
    path?: string;
    /** Flat registry name (native form only). */
    registry?: string;
    /** Exact version request, preserved verbatim for the host to interpret. */
    version?: string;
    /** Desired presence (`present`/`latest` only in the portable subset). */
    ensure?: VaelEnvEnsure;
    /** Install scope; mutually exclusive with its alias `target`. */
    scope?: VaelEnvInstallScope;
    /** Alias of `scope`; using both `scope` and `target` is a conflict. */
    target?: VaelEnvInstallScope;
    /** Operating system selector(s). */
    os?: VaelEnvTargetOs | VaelEnvTargetOs[];
    /** No other fields: unknown fields are outside the portable subset. */
  }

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
   * Shared portable config object. `project`, `env` and `packages` are
   * the checked common subset; every other section (`tasks`, `jobs`,
   * `context`, `vault`/`vaults`, legacy `tools`, …) is a host-owned
   * extension whose shape this module does not define.
   */
  export interface VaelEnvConfig {
    /** Optional project metadata. */
    project?: VaelEnvProjectConfig;
    /** Environment overrides; portable values are strings. */
    env?: Record<string, string>;
    /** Optional package requests; never `null` in the portable subset. */
    packages?: VaelEnvPackages;
    /** Host-owned sections. */
    [section: string]: unknown;
  }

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
