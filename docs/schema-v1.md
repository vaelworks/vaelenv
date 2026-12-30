# Schema v1: the portable common subset

`SCHEMA_V1_JSON` is the versioned (v1) JSON Schema (draft 2020-12) for
data shared between `vaelenv` declarations. It describes **data, not
JavaScript execution**. Acceptance by this schema does **not** imply
that any host accepts, preserves or supports a value: each host keeps
its own semantic validator (Vaelget's `MachineProfile` is the reference
example — it is a consumer-side dependency of adapters, never of this
crate), normalization, budgets and policy. Moving package
normalization into this crate is deferred until another independent
reader needs it.

## Root object: open, with a checked core

The root must be an object. Unlisted sections (`tasks`, `jobs`,
`hooks`, `context`, `vault` or `vaults`, `inventory`, `remotes`,
`workspace`, legacy `tools`, …) are **host-owned extensions**: the
schema allows them and does not type-check their shapes, because the
hosts demonstrably disagree about them (object vs string `context`,
singular `vault` vs `vaults[]`). There is no implicit translation
between host sections — in particular `tools` is never read as a
portable alias of `packages` by this schema, whatever a given host's
legacy handling does.

Checked root fields, when present:

| Field | Rule |
| --- | --- |
| `schemaVersion` / `schema_version` | Integer `1`. The two spellings are aliases and must not both appear; a second value is never discarded. |
| `project` | Object. Known fields `id`, `name`, `version` (nonempty strings) and `description` (string) are typed; further fields are host-owned extensions, allowed unchecked. |
| `env` | Object map of strings to strings. Empty values are allowed; non-string and detailed-object values are outside the portable subset. |
| `packages` | Optional and **non-null** when present: a list or a map (below). Absence, `[]` and `{}` are three distinct, preserved states. |

## `packages`: list/map of strings or detailed specs

- **List** — ordered; order is the request order and must be preserved
  by consumers. Items are shorthand strings (nonempty, containing a
  non-whitespace character; the shorthand grammar itself — `@version`,
  `provider:pkg`, local paths — is host semantics, checked by the
  adapter's validator, not here) or detailed spec objects.
- **Map** — keys are package/provider shorthands; values are version
  strings (same string rule) or detailed spec objects. Exact version
  requests are preserved verbatim as strings for the host to
  interpret; the schema never rewrites `@version` or `latest`.

### Detailed spec: known fields only

A detailed spec is a **closed** object. Unknown fields reject — that is
deliberate: a field a host drops or interprets differently must not
pass as "portable" by silence. Allowed fields:

- Identity/source: `id`, `source`, `provider`, `package`, `path`,
  `registry` — all nonempty strings when present.
- Request: `version` (nonempty string), `ensure`
  (`"present"` | `"latest"` only), `scope`/`target` (below), `os`
  (one of `linux`, `macos`, `windows`, `any`, or a nonempty list of
  distinct such values).

Rules checked by the schema:

- **Alias conflict:** `scope` and `target` must not both be present.
- **Exclusive source forms:** a nested `source` and any flat
  `provider`/`package`/`path`/`registry` field must not both be
  present. Pick one form per package.
- **Nested source shapes:** `{"type": "vpkg", "package"?, "path"?,
  "registry"?}` or `{"type": "ospm", "provider", "package"}` — closed
  objects with those fields only; other `type` values reject.
- **Flat OSPM form:** a `provider` other than `"vpkg"` must not also
  carry `path` or `registry` (those belong to the native form).

Left to the host semantic validator, by design: identifier derivation
from map keys, map-key/source agreement, provider validity,
per-provider scope support, shorthand parsing, and whether a detailed
object in a list carries enough identity (a map value may legitimately
omit fields its key supplies).

### Scope values: only unambiguous words are portable

`scope`/`target` accept exactly `"project"`, `"user"` and `"machine"`.
`"global"` is excluded because it means machine-wide in Vaelget but
user-scoped in Vaelhearth; `"host"` and `"system"` are host synonyms
outside the subset. A portable file needing those words is making a
host-specific choice and should expect schema rejection.

## Documented exclusions (host extensions, not portable)

These values are accepted by at least one host today but are **outside
schema v1**, so a portable file cannot silently rely on them:

- `ensure: "absent"` (Vaelget-only; Vaelhearth rejects it), and the
  Vaelget-only detailed fields `arch`, `depends_on`/`dependsOn`,
  `reboot` (whose spelling also disagrees with Vaelhearth's types),
  `reboot_reason`/`rebootReason`, `accept_demands`/`acceptDemands`,
  `side_by_side`/`sideBySide` — most of which Vaelhearth's conversion
  drops. Each is a schema rejection, pinned by negative fixtures.
- Non-string `env` values (booleans, numbers, detailed secret
  objects) that either host may accept.
- Host synonyms for scope (`global`, `host`, `system`) and OS aliases
  such as `darwin`.
- Empty-string version requests in map form (`{"acme/tool": ""}`),
  which hosts may read as "present, unpinned".

Adapters may accept all of these in host files; the schema simply
refuses to call them portable.

## TypeScript parity — and its unavoidable limits

`vael-env.d.ts` encodes every statically expressible rule above, and
the paired fixtures pin the correspondence: each schema negative that
TypeScript can express has a `@ts-expect-error` twin in
`tests/fixtures/types/negative.ts` (named by its JSON fixture), and
`tests/fixtures/types/portable.ts` is the positive twin. A real
checker (`tsc --strict` or `deno check`, with the declarations included
once) must accept the positive file, and must accept the negative file
*only because* every annotated line errors — if a type change starts
accepting one, the now-unused directive fails compilation.

| Schema v1 rule | In the types? |
| --- | --- |
| `schemaVersion`/`schema_version`: literal `1`, never both | Yes — union of `never`-guarded variants in `VaelEnvConfig`. |
| `scope`/`target` never both; enum scope values | Yes — scope-spelling union + `VaelEnvInstallScope`. |
| Nested `source` exclusive with flat fields; closed source objects | Yes — source-spelling union + source union types. |
| Non-`vpkg` flat `provider` with `path`/`registry` | Yes for literals (and variables narrowed to `"vpkg"`); see source-spelling union. |
| `ensure` enum, `os` enum + nonempty list | Yes — `VaelEnvEnsure`, `VaelEnvTargetOs`, nonempty tuple list form. |
| Closed detailed spec (unknown fields reject) | Yes for fresh object literals (excess-property checking). |
| `packages` non-null, string/object items, `env` string values | Yes. |
| Nonempty/non-whitespace strings (`minLength`, `pattern`) | **No** — TypeScript has no portable nonempty-string type in this API; schema-only. |
| Duplicate `os` entries (`uniqueItems`) | No — schema-only. |
| Shorthand grammar, map-key agreement, identifier derivation | No — host semantic validation (by design, types and schema alike). |
| Rules arriving via variables, spreads, casts or `JSON.parse` | No — structural checking applies to fresh literals; the schema remains the runtime data contract for values from any source. |

Do not widen the types to "fix" the unavoidable rows (for example
branded nonempty strings or an index signature over the version
fields): each would either break the portable authoring ergonomics
or silently re-admit checked conflicts. The schema is authoritative
for data; the types are authoritative for statically known authoring
mistakes; hosts re-validate semantically regardless.

## Evolution

Schema v1 is identified by the `SCHEMA_V1_JSON` constant and the
optional `"schemaVersion": 1` marker. Changing the meaning of an
accepted shape requires a new schema version instead of editing v1 in
place; new *host-owned* root sections need no schema change because
the root is open by design.

## Fixtures

`lib/vaelenv/tests/fixtures/schema-v1/positive/` must all validate;
`negative/` must all fail, each for the single reason its name states.
Validate with any draft 2020-12 validator, for example Python:

```sh
python3 - <<'PY'
import json, pathlib, jsonschema
root = pathlib.Path("lib/vaelenv")
schema = json.loads((root / "assets/vaelenv.schema-v1.json").read_text())
validator = jsonschema.Draft202012Validator(schema)
for kind, expect_valid in [("positive", True), ("negative", False)]:
    for fixture in sorted((root / "tests/fixtures/schema-v1" / kind).glob("*.json")):
        errors = list(validator.iter_errors(json.loads(fixture.read_text())))
        status = (not errors) == expect_valid
        print("ok" if status else "MISMATCH", kind, fixture.name)
        assert status, (kind, fixture.name, errors)
PY
```
