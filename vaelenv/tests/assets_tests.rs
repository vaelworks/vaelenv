//! Behavioural tests for the embedded `vael:env` assets and the
//! positive/negative schema fixture corpora.

use std::fs;
use std::path::PathBuf;

use vaelenv::{MODULE_DTS, MODULE_JS, MODULE_SPECIFIER, SCHEMA_V1_JSON};

const HELPERS: [&str; 8] = [
    "defineConfig",
    "defineProject",
    "definePackages",
    "defineTask",
    "defineJob",
    "defineContext",
    "defineEnv",
    "defineVault",
];

#[test]
fn module_specifier_is_vael_env() {
    assert_eq!(MODULE_SPECIFIER, "vael:env");
}

#[test]
fn esm_asset_is_inert_identity_shim_with_frozen_default() {
    for helper in HELPERS {
        let declaration = format!("export const {helper} = identity;");
        assert!(MODULE_JS.contains(&declaration), "missing {declaration}");
        assert!(MODULE_DTS.contains(helper), "d.ts missing {helper}");
    }
    assert!(MODULE_JS.contains("export default Object.freeze({"));
    assert!(MODULE_JS.contains("const identity = (value) => value;"));
    // Inert means: no globals and no host access. (The word
    // "registration" legitimately appears in the header comment that
    // denies it, so code-shaped patterns are checked instead.)
    for forbidden in ["globalThis", "process.", "require(", "import("] {
        assert!(
            !MODULE_JS.contains(forbidden),
            "MODULE_JS must not contain {forbidden:?}"
        );
    }
}

#[test]
fn dts_asset_declares_the_vael_env_module_once() {
    assert_eq!(MODULE_DTS.matches("declare module \"vael:env\"").count(), 1);
    assert!(MODULE_DTS.contains("export default _default;"));
    for helper in HELPERS {
        assert!(
            MODULE_DTS.contains(&format!("export function {helper}")),
            "d.ts missing function {helper}"
        );
    }
    // The common-subset guards are part of the published types.
    for marker in [
        "VaelEnvConfig",
        "VaelEnvPackages",
        "VaelEnvPackageSpec",
        "\"project\" | \"user\" | \"machine\"",
        "\"present\" | \"latest\"",
        // Statically encoded schema conflicts: version marker, alias
        // pairs, exclusive source forms, nonempty os list.
        "VaelEnvSchemaVersionFields",
        "schemaVersion?: 1",
        "schema_version?: never",
        "VaelEnvPackageScopeFields",
        "target?: never",
        "scope?: never",
        "VaelEnvPackageSourceFields",
        "provider?: never",
        "package?: never",
        "path?: never",
        "registry?: never",
        "readonly [VaelEnvTargetOs, ...VaelEnvTargetOs[]]",
    ] {
        assert!(MODULE_DTS.contains(marker), "d.ts missing {marker}");
    }
}

#[test]
fn schema_asset_is_versioned_draft_2020_12_with_checked_packages() {
    for marker in [
        "\"$schema\": \"https://json-schema.org/draft/2020-12/schema\"",
        "\"$defs\"",
        "\"packages\"",
        "\"packageSpec\"",
        "\"additionalProperties\": false",
    ] {
        assert!(SCHEMA_V1_JSON.contains(marker), "schema missing {marker}");
    }
}

fn fixture_dir(kind: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/schema-v1")
        .join(kind)
}

fn fixture_names(kind: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(fixture_dir(kind))
        .expect("fixture directory exists")
        .map(|entry| {
            entry
                .expect("fixture entry readable")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

fn fixture_text(kind: &str, name: &str) -> String {
    fs::read_to_string(fixture_dir(kind).join(name)).expect("fixture readable")
}

#[test]
fn schema_fixture_corpus_has_expected_positive_and_negative_files() {
    let positive = fixture_names("positive");
    let negative = fixture_names("negative");
    assert!(
        positive.len() >= 10,
        "positive corpus too small: {positive:?}"
    );
    assert!(
        negative.len() >= 15,
        "negative corpus too small: {negative:?}"
    );
    for name in positive.iter().chain(negative.iter()) {
        assert!(
            std::path::Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json")),
            "fixture {name} is not JSON"
        );
        let kind = if positive.contains(name) {
            "positive"
        } else {
            "negative"
        };
        assert!(
            !fixture_text(kind, name).trim().is_empty(),
            "{kind}/{name} is empty"
        );
    }

    // Absence vs empty is the distinction the corpus exists to pin.
    assert_eq!(fixture_text("positive", "minimal.json").trim(), "{}");
    assert!(fixture_text("positive", "empty-packages-list.json").contains("\"packages\": []"));
    assert!(fixture_text("negative", "packages-null.json").contains("\"packages\": null"));
    assert!(fixture_text("negative", "packages-scope-and-target.json").contains("\"target\""));
    assert!(fixture_text("negative", "packages-source-plus-flat.json").contains("\"source\""));
}

#[test]
fn negative_type_fixture_pairs_statically_expressible_schema_negatives() {
    // Each paired JSON negative must be named by the TS negative
    // fixture, whose @ts-expect-error directives make a real checker
    // fail if the types ever start accepting the statement. (Running
    // the checker itself is an external gate; see the fixtures README.
    // This test pins the pairing so a fixture cannot silently unpair.)
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let negative_ts =
        fs::read_to_string(root.join("types/negative.ts")).expect("negative types fixture");
    let directives = negative_ts.matches("@ts-expect-error").count();
    assert!(
        directives >= 15,
        "expected >=15 @ts-expect-error lines, got {directives}"
    );
    for paired in [
        "packages-scope-and-target.json",
        "packages-source-plus-flat.json",
        "packages-provider-nonvpkg-with-path.json",
        "packages-source-ospm-missing-package.json",
        "packages-source-unknown-type.json",
        "schema-version-2.json",
        "schema-version-both-aliases.json",
        "packages-ensure-absent.json",
        "packages-scope-global.json",
        "packages-detailed-unknown-field.json",
        "env-nonstring-value.json",
        "packages-null.json",
        "packages-os-empty-list.json",
        "packages-os-unknown.json",
        "packages-item-number.json",
    ] {
        assert!(
            negative_ts.contains(paired),
            "negative.ts does not name paired fixture {paired}"
        );
        assert!(
            fixture_dir("negative").join(paired).exists(),
            "paired schema fixture {paired} missing"
        );
    }
}

#[test]
fn esm_and_types_fixtures_exercise_all_eight_helpers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let esm = fs::read_to_string(root.join("esm/portable.mjs")).expect("esm fixture readable");
    let types = fs::read_to_string(root.join("types/portable.ts")).expect("types fixture readable");
    for helper in HELPERS {
        assert!(esm.contains(helper), "esm fixture missing {helper}");
        assert!(types.contains(helper), "types fixture missing {helper}");
    }
    assert!(esm.contains("Object.isFrozen"));
    assert!(types.contains("from \"vael:env\""));
}
