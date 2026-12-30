# Host adapter contract

This contract is for the future step that wires `vaelenv` into a host
(Vaelget, Vaelhearth, Vaelworks). The library itself implements none of
it: it contains no loader, no module registry, no normalization and no
host policy, and nothing in this repository claims host integration.
Runtime and type integration tests belong to that adapter work.

## What the library hands an adapter

- Ordered discovery over validated `(basename, format)` tables
  (`EntryNames.portable_v1()` or a host-owned table), with absolute,
  lexical search and a caller-supplied probe.
- `MODULE_SPECIFIER` (`"vael:env"`), `MODULE_JS` (inert identity ESM),
  `MODULE_DTS` (standalone ambient types, to be included once in a
  host's type output) and `SCHEMA_V1_JSON` (common-subset data schema).

## Ingestion: one source per file, mixed sources rejected

An evaluation can produce declarations through two different doors:

1. **Legacy registration** — a host module that registers or merges
   declarations **as a side effect during evaluation** (for example
   Vaelhearth's `vael:hearth`, whose default-object fallback runs only
   when no registration happened). Only side-effect registration
   counts for the tracking policy below. Return-value wrappers are
   not registration: Vaelget's global/`vaelget:config` helpers (for
   example `definePackages`, which wraps a machine profile — unlike
   the identity `vael:env` helper of the same name) merely return a
   value the host later extracts from an export, so calling one, on
   its own, does not set `legacy_registered`. Likewise, loading the
   inert shim under Vaelget's temporary `vael:hearth` compatibility
   alias registers nothing at all — it is a portable-shim load
   (`portable_loaded`), never a legacy registration.
2. **Portable export** — a default (or, per host precedence, named)
   export from a file whose evaluation loaded the inert `vael:env`
   shim.

### Why provenance must be tracked, not inferred from the value

The shipped shim's helpers are the identity function:
`defineConfig(obj)` returns `obj` itself. The exported value therefore
carries **no tag, wrapper or helper identity** — `export default
defineConfig(obj)` and `export default obj` are indistinguishable from
the value alone, including when the value travelled through helper
modules or factories. (The shim's *default export* is a frozen object
holding the eight helper functions; that describes the module
namespace, not values produced through it.) An adapter must **never**
try to infer "this default came from `vael:env`" by inspecting the
exported value, comparing function identities, or sniffing shapes.
Provenance is a property of the evaluation, so it is tracked during
evaluation instead:

### Conservative tracking policy (the v1 rule)

During one file evaluation the host loader records three bits. All
three are properties the host already controls; none requires
inspecting declaration values.

- **`portable_loaded`** — the portable shim was resolved/loaded at
  least once during this evaluation, under any specifier the host
  installs it under (canonically `vael:env`; Vaelget also installs the
  same content under its temporary `vael:hearth` alias, which counts).
  Tracking covers the whole evaluation graph, so a helper module that
  imports the shim sets this bit even if the entry file never names
  it. The host sets the bit in its module-resolution path when it
  serves the shim content — it does not need a modified shim.
- **`legacy_registered`** — a legacy **side-effect** registration API
  was invoked at any point during evaluation: an API that mutates
  host-owned registry/collector state as a side effect of the call
  (Vaelhearth's `vael:hearth` register/merge methods are the model).
  Order relative to other bits does not matter; factories that only
  resolve after evaluation must be awaited and re-checked before
  ingestion. This bit is *not* set by: loading the inert shim under
  any specifier (including Vaelget's `vael:hearth` alias for it);
  calling any identity helper; or calling a return-value wrapper or
  factory on its own (including Vaelget's global/`vaelget:config`
  `define*` helpers), since those produce a value for export
  extraction rather than registering anything. Counting wrappers or
  the inert alias as registration would falsely reject ordinary
  Vaelget portable files, so adapters must keep the distinction
  exact: side effect, or it does not count.
- **`default_present`** — the evaluated module namespace has a
  `default` binding. Presence of the binding is the test, not
  truthiness of its value.

Decision table:

| portable_loaded | legacy_registered | default_present | Outcome |
| --- | --- | --- | --- |
| — | — | no default | Legacy behaviour unchanged (registration-only or named-export files ingest exactly as today). |
| yes | yes | yes | **Reject** (mixed). Fail closed, diagnostic naming the two sources, never values. |
| no | yes | yes | Legacy behaviour unchanged: registration is the sole ingestion and the default is ignored exactly as today — this is the legacy-only case the rule must preserve. |
| yes | no | yes | Portable-only: extract the default under existing host precedence. |
| yes | no | no | Portable-only named exports: existing host section extraction. |

Rules and rationale:

- **Legacy-only registration is preserved byte-for-byte**, including
  the odd legacy shape "registers *and* exports a default that is
  ignored": without the shim in the evaluation graph the new rule
  never fires, so no legacy file changes meaning.
- **Mixed evaluations are rejected, never merged or discarded.**
  Under Vaelhearth's fallback rule the portable default would
  silently vanish; silently merging would invent semantics neither
  host has today. Rejection is the only option that discards nothing.
- **`vael:env` is never an alias for a legacy module.** Vaelhearth
  must not alias `vael:env` to `vael:hearth`; the helpers have
  different effects. Vaelget's temporary `vael:hearth` compatibility
  alias for the portable shim stays until an explicit deprecation
  policy replaces it, and is a Vaelget-only behaviour. (Note the
  asymmetry this creates for tracking: in Vaelget a file importing
  `vael:hearth` *is* loading the portable shim, while in Vaelhearth
  the same specifier is the registering module. Each host tracks the
  specifiers it itself installs the shim under.)
- **Single ingestion.** Whichever source the table selects is ingested
  once; a second door must not be fallen through to afterwards. The
  portable shim registers nothing, so double ingestion can only be an
  adapter bug; adapters should assert it in their tests.

### Ambiguity, limits and the fallback rule

The tracking rule is deliberately conservative: it over-rejects
rather than under-detects, and its remaining blind spots are explicit.

- **False positive (accepted cost):** a file that loads the shim
  anywhere in its graph, registers legacy declarations, and exports
  any default — even a default built by hand that was never meant as
  the portable declaration — is rejected. The author resolves it by
  removing the shim import (or the registration); nothing is silently
  dropped in the meantime. This is the price of not being able to
  prove how the default value was produced.
- **Transitive loads count:** `portable_loaded` is set by any module
  in the evaluation graph, not just the entry file's direct imports.
  A host whose loader cannot attribute transitive loads must use the
  fallback rule below instead of claiming this one.
- **Values copied out of the graph are out of scope:** if declaration
  values are generated as text, cached from a previous evaluation, or
  smuggled through channels outside the tracked module graph, the
  bits say nothing about them. Hosts that permit such channels
  (dynamic import after the ingestion decision, eval, cross-realm
  cloning) must snapshot and re-check the bits at the single
  ingestion point; a host that cannot do that must not offer the
  portable door.
- **Fallback rule for hosts without load tracking:** reject whenever
  `legacy_registered && default_present`, regardless of
  `portable_loaded`. Compatibility implication, stated plainly:
  legacy files that register *and* export an ignored default start
  failing until the dead default is removed. That breakage is why
  the tracked rule is preferred where the loader supports it; a host
  choosing the fallback must ship it as an explicit, release-noted
  cutover, tested against genuinely mixed files *and* legacy-only
  register-plus-default files before enabling it.
- Adapter acceptance tests (host phase, not this package) must cover
  both genuinely mixed files (shim loaded + registration + default,
  including via a helper module) and legacy-only files (registration
  with ignored default and no shim in the graph), through the real
  host loader.

## Discovery is not authorization

`EntryNames` probes candidates; it never opens, reads or trusts a
file. Adapters keep, unchanged:

- link authorization (whether symlink leaves are skipped, as in
  Vaelget's search, or followed, as in Vaelhearth's `is_file` search)
  and loading of the exact verified bytes, with no TOCTOU gap
  inherited from a probe result;
- explicit-file/explicit-directory resolution, project-root inference
  and scope/provider defaults;
- private `.local` overlays, caches and checkpoint/section/resume
  handling;
- engine and module budgets, host policy, activation and execution.

The library's probe helpers (`probe_regular_file`,
`probe_regular_file_following_links`) are executable examples of the
two link policies, not a recommendation. One deliberate behaviour
change is baked into the library: a non-`NotFound` probe error stops
the search and is returned with the candidate path, instead of the
silent metadata-failure skipping both current host searches do. An
adapter that still wants legacy skipping must implement that cutover
explicitly, with release notes and regression tests — not by
swallowing the new error quietly.

## Host-only behaviours that must not disappear

Portable names are not a drop-in replacement for either host, and
adopting this package must not change these behaviours:

### Vaelget

- Skips symlink leaves during discovery; explicit script extensions
  and JSON support are broader than the ten portable auto names.
- `apply` infers project scope at the file's parent only when no
  explicit scope is given; recognized names default to the `packages`
  section.
- Hermetic VFS evaluation **installs the inert `vael:env` shim in its
  module registry** (the portable example must load; installing the
  shim is not declaration registration and never sets
  `legacy_registered`) while the privileged `vael:os/env` specifier
  is blocked; named export beats default/config for the requested
  section; factories and dotted section paths supported.
- Global/`vaelget:config` `definePackages` wrapping is a different
  operation from `vael:env` identity `definePackages`.
- Section extraction ignores sibling sections; static and script
  size budgets stay host-side.

### Vaelhearth

- Follows file links (`is_file`); search order is TS, MTS, JS,
  YAML/YML (visible pair first), TOML, JSON/JSONC, then bare
  `.vaelenv` — no VTS/VJS, MJS explicit only. Do not switch this
  precedence or enable VTS without loader tests and a documented
  opt-in.
- Explicit file/directory, then `VAELHEARTH_PROJECT`, then upward
  search; an explicit directory never climbs. Private `.local`
  overlays stay separate.
- `vael:hearth` registers/merges immediately (`defineEnv` is a
  deprecated alias there) and exposes host methods; the default-object
  fallback runs only when nothing registered.
- Its strict static root, string `context`, `vaults[]`, rejection of
  simultaneous `tools`/`packages` and of `ensure: absent`, and its
  lossy conversion (dropping arch, dependencies, reboot, demands and
  side-by-side) stay its own. Package requests must be compared
  *before* that conversion during adapter acceptance testing.

## Acceptance still owed by adapter work

- Shared input trees with expected per-policy paths/errors: nested vs
  parent, hidden collisions, TOML vs YAML, symlink leaf/escaping
  overlay, denied probe, explicit-directory miss.
- Identical TS, YAML and TOML declarations through both adapters,
  comparing ordered package requests before any lossy conversion.
- Mixed-source policy through the real host loader: genuinely mixed
  files (shim loaded + legacy registration + default, including via a
  helper module) reject, and legacy-only files (registration plus an
  ignored default, no shim loaded) keep today's behaviour — tested
  through Hearth before cutover, per the tracking policy above.
- Vaelget module-security regression: `vael:env` imports evaluate
  under the inert shim while `vael:os/env` stays blocked.
- Type-check of named/default imports with the ambient declarations
  included exactly once, and no duplicate `vael:env` declarations.
- Downstream (Vaelworks) concurrency gates proving per-job executable
  and environment selection; selection alone is not workload
  isolation.

None of the above is implemented or claimed by this package.
