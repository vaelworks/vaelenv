// Portable `vael:env` type fixture. Compile with the standalone
// ambient declarations (`assets/vael-env.d.ts`, included once) in scope,
// for example with `tsc --noEmit` or `deno check` plus an import map
// entry for "vael:env". See the fixtures README in the parent directory.
import defaultExport, {
  defineConfig,
  defineContext,
  defineEnv,
  defineJob,
  definePackages,
  defineProject,
  defineTask,
  defineVault,
} from "vael:env";

const project = defineProject({
  id: "acme/app",
  name: "App",
  version: "1.2.3",
});

const packages = definePackages([
  "acme/runtime@1.2.3",
  {
    id: "acme/macos-only-tool",
    provider: "brew",
    package: "hidden-tool",
    os: "macos",
    version: "1.0.0",
  },
  {
    id: "acme/nested-tool",
    source: { type: "ospm", provider: "brew", package: "jq" },
    target: "machine",
    os: ["macos", "linux"],
  },
]);

const env = defineEnv({ EDITOR: "nvim" });
const task = defineTask({ bootstrap: "true" });
const job = defineJob({ nightly: "true" });
const context = defineContext({ name: "prod" });
const vault = defineVault({ name: "main" });

const config = defineConfig({ schemaVersion: 1, project, packages, env, task, job, context, vault });

// Default export carries the same helper types.
const fromDefault: typeof defineConfig = defaultExport.defineConfig;

export default config;
export { fromDefault };
