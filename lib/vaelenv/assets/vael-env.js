/**
 * `vael:env` — inert portable authoring shim (schema/assets v1).
 *
 * Every helper is the identity function: it returns its input unchanged.
 * This module defines no globals, tags nothing, invokes no factories, and
 * performs no validation, registration or mutation. Loading it cannot
 * declare, register or merge anything; a host extracts the resulting plain
 * value itself under its own policy (see `docs/host-adapter-contract.md`).
 */

const identity = (value) => value;

export const defineConfig = identity;
export const defineProject = identity;
export const definePackages = identity;
export const defineTask = identity;
export const defineJob = identity;
export const defineContext = identity;
export const defineEnv = identity;
export const defineVault = identity;

export default Object.freeze({
  defineConfig,
  defineProject,
  definePackages,
  defineTask,
  defineJob,
  defineContext,
  defineEnv,
  defineVault,
});
