# Fixtures

## `schema-v1/`

Positive fixtures (must validate against `SCHEMA_V1_JSON`) and negative
fixtures (must fail, each for the single reason its filename states).
The full contract is in `docs/schema-v1.md` at the repository root,
including the validation command. The Rust test suite only checks the
corpus shape and key distinctions; schema validation itself is run
with an external draft 2020-12 validator, as documented there.

## `esm/portable.mjs`

Exercises the inert `vael:env` shim: all eight helpers are one identity
function, the default export is frozen and carries the same functions,
and the canonical `defineConfig({ packages: definePackages([...]) })`
shape preserves references.

Run it with Deno or Bun in place:

```sh
deno run vaelenv/tests/fixtures/esm/portable.mjs
bun vaelenv/tests/fixtures/esm/portable.mjs
```

With Node, run it from a `{"type":"module"}` context (assets are `.js`
ESM): copy `vael-env.js` and this fixture preserving their relative
layout (`assets/` beside `tests/`) into a scratch directory containing
a `package.json` with `"type": "module"`, then `node` the fixture.

## `types/portable.ts`

Exercises the standalone ambient declarations through named and
default imports of all eight helpers. Compile once, with
`assets/vael-env.d.ts` included exactly once — for example
`tsc --noEmit portable.ts vael-env.d.ts` in a scratch directory, or
`deno check` with an import map entry mapping `"vael:env"` to a copy
of the declaration file. Type acceptance here is about the portable
subset only; it does not claim either host's type output accepts the
fixture (that integration is adapter work).
