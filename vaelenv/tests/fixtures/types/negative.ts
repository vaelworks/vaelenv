// Paired negative `vael:env` type fixtures. Every statement below is
// schema-v1-invalid data (named by its paired JSON fixture) that the
// ambient types must also reject. The `// @ts-expect-error` directives
// make the check bidirectional under a real type checker: compilation
// passes only while each line still errors, and fails if a type change
// starts accepting it. Run with `tsc --noEmit --strict` (or
// `deno check`) together with `assets/vael-env.d.ts` included once;
// see the fixtures README in the parent directory.
import { defineConfig, defineEnv, definePackages } from "vael:env";

// Paired schema fixture: negative/packages-scope-and-target.json
// @ts-expect-error scope and target must not both be present
const badScopeTarget = definePackages([{ id: "acme/tool", scope: "user", target: "machine" }]);

// Paired schema fixture: negative/packages-source-plus-flat.json
// @ts-expect-error nested source and flat provider must not both be present
const badSourcePlusFlat = definePackages([{ id: "acme/tool", source: { type: "vpkg", package: "acme/tool" }, provider: "brew" }]);

// Paired schema fixture: negative/packages-provider-nonvpkg-with-path.json
// @ts-expect-error a non-vpkg provider must not also carry path
const badProviderPath = definePackages([{ id: "acme/tool", provider: "brew", package: "jq", path: "./jq" }]);

// Paired schema fixture: negative/packages-source-ospm-missing-package.json
// @ts-expect-error ospm source requires package
const badOspmMissingPackage = definePackages([{ id: "acme/tool", source: { type: "ospm", provider: "brew" } }]);

// Paired schema fixture: negative/packages-source-unknown-type.json
// @ts-expect-error unknown source type
const badSourceType = definePackages([{ id: "acme/tool", source: { type: "cargo", package: "x" } }]);

// Paired schema fixture: negative/schema-version-2.json
// @ts-expect-error schemaVersion must be the literal 1
const badSchemaVersion = defineConfig({ schemaVersion: 2 });

// Paired schema fixture: negative/schema-version-both-aliases.json
// @ts-expect-error schemaVersion and schema_version must not both be present
const badSchemaVersionBoth = defineConfig({ schemaVersion: 1, schema_version: 1 });

// Paired schema fixture: negative/packages-ensure-absent.json
// @ts-expect-error ensure absent is outside the portable subset
const badEnsureAbsent = definePackages([{ id: "acme/tool", ensure: "absent" }]);

// Paired schema fixture: negative/packages-scope-global.json
// @ts-expect-error scope global is ambiguous across hosts and outside the subset
const badScopeGlobal = definePackages([{ id: "acme/tool", scope: "global" }]);

// Paired schema fixture: negative/packages-detailed-unknown-field.json
// @ts-expect-error detailed specs are closed: unknown fields reject
const badUnknownField = definePackages([{ id: "acme/tool", bogus: true }]);

// Paired schema fixture: negative/env-nonstring-value.json
// @ts-expect-error portable env values are strings
const badEnvValue = defineEnv({ EDITOR: 42 });

// Paired schema fixture: negative/packages-null.json
// @ts-expect-error packages is optional but never null
const badPackagesNull = definePackages(null);

// Paired schema fixture: negative/packages-os-empty-list.json
// @ts-expect-error os list must be nonempty when present
const badOsEmpty = definePackages([{ id: "acme/tool", os: [] }]);

// Paired schema fixture: negative/packages-os-unknown.json
// @ts-expect-error unknown os selector
const badOsUnknown = definePackages([{ id: "acme/tool", os: "plan9" }]);

// Paired schema fixtures: negative/packages-scope-and-target.json and
// negative/schema-version-2.json (the combined review example).
// @ts-expect-error scope/target conflict and schemaVersion 2 both reject
const badCombined = defineConfig({ packages: [{ id: "x", scope: "user", target: "machine" }], schemaVersion: 2 });

// Paired schema fixture: negative/packages-item-number.json
// @ts-expect-error packages items are strings or detailed specs
const badItemNumber = definePackages([42]);

export {
  badCombined,
  badEnvValue,
  badEnsureAbsent,
  badItemNumber,
  badOsEmpty,
  badOsUnknown,
  badPackagesNull,
  badProviderPath,
  badScopeGlobal,
  badScopeTarget,
  badSchemaVersion,
  badSchemaVersionBoth,
  badSourcePlusFlat,
  badSourceType,
  badUnknownField,
  badOspmMissingPackage,
};
