# Host adapter contract

This contract is for the future step that wires `vaelenv` into a host
(Vaelget, Vaelhearth, Vaelworks). The library itself implements none of
it: it contains no loader, no module registry, no normalization and no
host policy, and nothing in this repository claims host integration.
Runtime and type integration tests belong to that adapter work.

## What the library hands an adapter

- Ordered discovery over validated `(basename, format)` tables
  (`EntryNames::PORTABLE_V1` or a host-owned table), with absolute,
  lexical search and a caller-supplied probe.
- `MODULE_SPECIFIER` (`"vael:env"`), `MODULE_JS` (inert identity ESM),
  `MODULE_DTS` (standalone ambient types, to be included once in a
  host's type output) and `SCHEMA_V1_JSON` (common-subset data schema).

## Ingestion: one source per file, mixed sources rejected

An evaluation can produce declarations through two different doors:

1. **Legacy registration** — a host module that registers or merges
   declarations as a side effect (for example Vaelhearth's
   `vael:hearth`, whose default-object fallback runs only when no
   registration happened), or legacy global helpers with host-specific
   wrapping semantics (for example Vaelget's global/`vaelget:config`
   `definePackages`, which wraps a machine profile — unlike the
   identity `vael:env` helper of the same name).
2. **Portable export** — a default (or, per host precedence, named)
   export built from the inert `vael:env` helpers.

Rules for adapters:

- **Legacy-only evaluations keep today's behaviour exactly.**
  Registration, merging, factories and fallback order are the host's.
- **Portable-only evaluations keep today's extraction behaviour.**
  For Vaelget that means the requested section's named export beats
  the default/config value, factories and dotted paths keep working,
  and sibling sections stay inert. For Vaelhearth that means the
  default-object fallback applies because no registration occurred.
- **Mixed evaluations are rejected, never silently merged or
  discarded.** If one file evaluation both registers through a legacy
  module *and* presents a portable `vael:env` default export, the
  adapter must fail closed with a diagnostic naming the two sources
  (not their values). Deterministic composition of the two is not
  defined in v1: under Vaelhearth's fallback rule the portable default
  would silently vanish, and silently merging would invent semantics
  neither host has today.
- **`vael:env` is never an alias for a legacy module.** Vaelhearth
  must not alias `vael:env` to `vael:hearth`; the helpers have
  different effects. Vaelget's temporary `vael:hearth` compatibility
  alias for the portable shim stays until an explicit deprecation
  policy replaces it, and is a Vaelget-only behaviour.
- **Single ingestion.** Whatever source wins is ingested once. The
  portable shim itself registers nothing, so double ingestion can only
  be an adapter bug; adapters should assert it in their tests.
- The portable helpers' identities are observable (all eight are the
  same function and the default export is that same function, frozen),
  so an adapter that needs provenance can compare function identity
  against the shim it installed rather than guessing from shapes.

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
adopting this crate must not change these behaviours:

### Vaelget

- Skips symlink leaves during discovery; explicit script extensions
  and JSON support are broader than the ten portable auto names.
- `apply` infers project scope at the file's parent only when no
  explicit scope is given; recognized names default to the `packages`
  section.
- Hermetic VFS evaluation with `vael:os`/`vael:env` blocked; named
  export beats default/config for the requested section; factories and
  dotted section paths supported.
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
- Mixed legacy-registration + portable-default rejection, type-check
  of named/default imports with the ambient declarations included
  exactly once, and no duplicate `vael:env` declarations.
- Downstream (Vaelworks) concurrency gates proving per-job executable
  and environment selection; selection alone is not workload
  isolation.

None of the above is implemented or claimed by this crate.
