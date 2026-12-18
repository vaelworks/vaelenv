//! Share declarations, not a host.
//!
//! `vaelenv` provides exactly two things, with no CLI, product
//! dependencies or JS engine:
//!
//! 1. **Ordered entry discovery** ([`EntryNames`]): validated
//!    `(basename, format)` tables — including the ten portable v1 names
//!    ([`EntryNames::PORTABLE_V1`]) and custom tables carrying formats
//!    such as [`Format::Dotenv`] — probed by a caller-supplied callback
//!    over absolute, lexical directory searches.
//! 2. **Versioned authoring assets** for the portable `vael:env`
//!    module: an inert identity ESM shim ([`MODULE_JS`]), standalone
//!    ambient types ([`MODULE_DTS`]) and a common-subset JSON schema
//!    ([`SCHEMA_V1_JSON`]).
//!
//! A declaration is a request, not permission to read the environment,
//! install a package or run code. Discovery finds a candidate path; it
//! does not authorize reading it. Loading, trust, execution, package
//! normalization and host policy stay with each consuming host — see
//! `docs/host-adapter-contract.md` in the repository, including the rule
//! that an adapter must reject a file mixing a legacy registering
//! module with a portable default — detected by tracking module loads
//! during evaluation, never by inspecting the exported value, which
//! the identity helpers leave indistinguishable — rather than
//! silently discard either, and must preserve its host-only behaviours.
//!
//! Schema or type acceptance does not imply host acceptance: the schema
//! is the checked common subset, and each host keeps its own semantic
//! validator and extensions (documented in `docs/schema-v1.md`).
//!
//! # Example: discovery with an in-memory probe
//!
//! [`EntryNames::in_dir`] probes candidates in table order. Missing
//! candidates (`NotFound`, or a callback returning `Ok(false)` for a
//! non-regular file) are skipped; the first `Ok(true)` wins.
//!
//! ```
//! use std::collections::HashSet;
//! use std::io;
//! use std::path::{Path, PathBuf};
//!
//! use vaelenv::{EntryNames, Format};
//!
//! // Discovery requires a platform-absolute directory on every OS:
//! // a Unix-style `/project` is root-relative, not absolute, on Windows.
//! let root = if cfg!(windows) {
//!     PathBuf::from("C:\\")
//! } else {
//!     PathBuf::from("/")
//! };
//! // A caller-owned snapshot: these candidates "exist" as regular files.
//! let existing: HashSet<PathBuf> = [root.join("vaelenv.toml")].into_iter().collect();
//! let probe = |path: &Path| -> io::Result<bool> { Ok(existing.contains(path)) };
//!
//! // vaelenv.vts/.ts are missing (skipped), vaelenv.toml is eligible.
//! let entry = EntryNames::PORTABLE_V1
//!     .in_dir(&root, probe)
//!     .expect("probe does not fail")
//!     .expect("vaelenv.toml exists");
//! assert_eq!(entry.path, root.join("vaelenv.toml"));
//! assert_eq!(entry.format, Format::Toml);
//! ```
//!
//! # Example: a custom table with a dotenv entry
//!
//! Formats travel with basenames, so a bare `.vaelenv` classifies as
//! [`Format::Dotenv`] even though it has no extension:
//!
//! ```
//! use std::path::Path;
//!
//! use vaelenv::{EntryNames, Format};
//!
//! let names = EntryNames::new([
//!     ("vaelenv.yaml", Format::Yaml),
//!     ("vaelenv.toml", Format::Toml),
//!     (".vaelenv", Format::Dotenv),
//! ])
//! .expect("table is valid");
//! assert_eq!(names.classify(Path::new("p/.vaelenv")), Some(Format::Dotenv));
//! // Suffix alone never classifies:
//! assert_eq!(names.classify(Path::new("p/other.toml")), None);
//! ```

#![forbid(unsafe_code)]

mod assets;
mod discovery;

pub use assets::{MODULE_DTS, MODULE_JS, MODULE_SPECIFIER, SCHEMA_V1_JSON};
pub use discovery::{
    DiscoveryError, DiscoveryErrorKind, Entry, EntryNames, EntryNamesError, EntrySpec, Format,
    probe_regular_file, probe_regular_file_following_links,
};
