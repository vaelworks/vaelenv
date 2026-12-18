// Portable `vael:env` ESM fixture: the eight helpers are identities and
// the default export is the same frozen namespace. Run with deno or bun
// in place, or with Node in a `{"type":"module"}` context (see the
// fixtures README in this directory's parent).
import assert from "node:assert/strict";

import defaultExport, {
  defineConfig,
  defineContext,
  defineEnv,
  defineJob,
  definePackages,
  defineProject,
  defineTask,
  defineVault,
} from "../../../assets/vael-env.js";

const helpers = [
  defineConfig,
  defineProject,
  definePackages,
  defineTask,
  defineJob,
  defineContext,
  defineEnv,
  defineVault,
];

// All eight named exports are one identity function returning its input.
for (const helper of helpers) {
  assert.equal(helper, helpers[0]);
  const input = { marker: true };
  assert.equal(helper(input), input);
}

// The frozen default holds the same functions.
assert.equal(Object.isFrozen(defaultExport), true);
assert.equal(defaultExport.defineConfig, defineConfig);
assert.equal(defaultExport.defineProject, defineProject);
assert.equal(defaultExport.definePackages, definePackages);
assert.equal(defaultExport.defineTask, defineTask);
assert.equal(defaultExport.defineJob, defineJob);
assert.equal(defaultExport.defineContext, defineContext);
assert.equal(defaultExport.defineEnv, defineEnv);
assert.equal(defaultExport.defineVault, defineVault);

// The canonical portable script shape, with references preserved.
const packages = ["acme/runtime@1.2.3"];
const config = defineConfig({ packages: definePackages(packages) });
assert.equal(config.packages, packages);
assert.equal(definePackages(packages), packages);

console.log("vael:env portable ESM fixture ok");
