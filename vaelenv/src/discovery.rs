//! Ordered entry-name discovery.
//!
//! Discovery finds a *candidate* path; it is not authorization to read,
//! load or execute anything. Callers keep link authorization, verified-byte
//! loading, budgets and host policy. A probe result is an observation at
//! probe time only and must never be reused as proof that later loading is
//! safe (no TOCTOU gap is closed by this module).

use std::borrow::Cow;
use std::error::Error;
use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// File format of a discovered entry.
///
/// The format is always stated explicitly next to a basename in an
/// [`EntryNames`] table; it is never inferred from a suffix alone. That is
/// what lets a bare `.vaelenv` file classify as [`Format::Dotenv`] while an
/// unrelated `other.toml` classifies as nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Format {
    /// `VaelJS` TypeScript (`.vts`).
    Vts,
    /// TypeScript (`.ts`).
    Ts,
    /// TypeScript ESM (`.mts`).
    Mts,
    /// `VaelJS` JavaScript (`.vjs`).
    Vjs,
    /// JavaScript (`.js`).
    Js,
    /// JavaScript ESM (`.mjs`).
    Mjs,
    /// JSON with comments (`.jsonc`).
    Jsonc,
    /// JSON (`.json`).
    Json,
    /// TOML (`.toml`).
    Toml,
    /// YAML (`.yaml`).
    Yaml,
    /// YAML (`.yml`); kept distinct from [`Format::Yaml`] so table order
    /// between the two spellings stays visible to callers.
    Yml,
    /// Dotenv-style entry (conventionally the bare basename `.vaelenv`).
    /// A custom table may pair any single basename with this format; the
    /// pairing, not the name, carries the meaning.
    Dotenv,
}

impl Format {
    /// Stable lowercase label for diagnostics (`"vts"`, `"ts"`, …,
    /// `"dotenv"`). The [`Format::Dotenv`] label is a name, not a file
    /// extension.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vts => "vts",
            Self::Ts => "ts",
            Self::Mts => "mts",
            Self::Vjs => "vjs",
            Self::Js => "js",
            Self::Mjs => "mjs",
            Self::Jsonc => "jsonc",
            Self::Json => "json",
            Self::Toml => "toml",
            Self::Yaml => "yaml",
            Self::Yml => "yml",
            Self::Dotenv => "dotenv",
        }
    }

    /// Conventional file extension for this format, or `None` for
    /// [`Format::Dotenv`], which has no extension.
    ///
    /// This is a lookup for callers building their own tables;
    /// [`EntryNames::classify`] never derives a format from an extension.
    #[must_use]
    pub const fn extension(self) -> Option<&'static str> {
        match self {
            Self::Vts => Some("vts"),
            Self::Ts => Some("ts"),
            Self::Mts => Some("mts"),
            Self::Vjs => Some("vjs"),
            Self::Js => Some("js"),
            Self::Mjs => Some("mjs"),
            Self::Jsonc => Some("jsonc"),
            Self::Json => Some("json"),
            Self::Toml => Some("toml"),
            Self::Yaml => Some("yaml"),
            Self::Yml => Some("yml"),
            Self::Dotenv => None,
        }
    }

    /// Format conventionally written with `extension`, if any.
    /// [`Format::Dotenv`] has no extension and is never returned here.
    #[must_use]
    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension {
            "vts" => Some(Self::Vts),
            "ts" => Some(Self::Ts),
            "mts" => Some(Self::Mts),
            "vjs" => Some(Self::Vjs),
            "js" => Some(Self::Js),
            "mjs" => Some(Self::Mjs),
            "jsonc" => Some(Self::Jsonc),
            "json" => Some(Self::Json),
            "toml" => Some(Self::Toml),
            "yaml" => Some(Self::Yaml),
            "yml" => Some(Self::Yml),
            _ => None,
        }
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One validated `(basename, format)` pair in an [`EntryNames`] table.
///
/// Constructing a single spec does not validate it; validation (nonempty,
/// single basename, uniqueness in context) happens in
/// [`EntryNames::new`]/[`EntryNames::from_specs`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EntrySpec {
    basename: Cow<'static, str>,
    format: Format,
}

impl EntrySpec {
    /// Spec with a borrowed static basename (usable in `const` tables).
    #[must_use]
    pub const fn borrowed(basename: &'static str, format: Format) -> Self {
        Self {
            basename: Cow::Borrowed(basename),
            format,
        }
    }

    /// Spec from a `&'static str`, a `String`, or a `Cow`.
    #[must_use]
    pub fn new(basename: impl Into<Cow<'static, str>>, format: Format) -> Self {
        Self {
            basename: basename.into(),
            format,
        }
    }

    /// The single basename, without any directory component.
    #[must_use]
    pub fn basename(&self) -> &str {
        &self.basename
    }

    /// The format paired with [`Self::basename`].
    #[must_use]
    pub const fn format(&self) -> Format {
        self.format
    }
}

impl<S> From<(S, Format)> for EntrySpec
where
    S: Into<Cow<'static, str>>,
{
    fn from((basename, format): (S, Format)) -> Self {
        Self::new(basename, format)
    }
}

/// Why an [`EntryNames`] table was rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryNamesError {
    /// The table is empty; discovery would never match anything.
    Empty,
    /// A basename is empty, is `.`/`..`, contains a path separator or a
    /// control character, or is otherwise not a single basename.
    InvalidBasename {
        /// The offending basename as supplied.
        basename: String,
        /// Why it is not a single basename.
        reason: &'static str,
    },
    /// The same basename appears twice; order between them is meaningless.
    Duplicate {
        /// The duplicated basename.
        basename: String,
    },
}

impl fmt::Display for EntryNamesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("entry name table must not be empty"),
            Self::InvalidBasename { basename, reason } => {
                write!(f, "invalid entry basename {basename:?}: {reason}")
            }
            Self::Duplicate { basename } => {
                write!(f, "duplicate entry basename {basename:?}")
            }
        }
    }
}

impl Error for EntryNamesError {}

/// An ordered, validated table of `(basename, format)` pairs.
///
/// Priority is the order of the table: within one directory the first
/// eligible name wins. Use [`EntryNames::PORTABLE_V1`] for the ten
/// portable Vaelget names, or build a host-specific table (for example a
/// table ending in `(".vaelenv", Format::Dotenv)`) with
/// [`EntryNames::new`]. Adapters keep their existing tables; this type
/// only validates and probes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryNames {
    entries: Cow<'static, [EntrySpec]>,
}

const PORTABLE_V1_ENTRIES: &[EntrySpec] = &[
    EntrySpec::borrowed("vaelenv.vts", Format::Vts),
    EntrySpec::borrowed(".vaelenv.vts", Format::Vts),
    EntrySpec::borrowed("vaelenv.ts", Format::Ts),
    EntrySpec::borrowed(".vaelenv.ts", Format::Ts),
    EntrySpec::borrowed("vaelenv.toml", Format::Toml),
    EntrySpec::borrowed(".vaelenv.toml", Format::Toml),
    EntrySpec::borrowed("vaelenv.yaml", Format::Yaml),
    EntrySpec::borrowed(".vaelenv.yaml", Format::Yaml),
    EntrySpec::borrowed("vaelenv.yml", Format::Yml),
    EntrySpec::borrowed(".vaelenv.yml", Format::Yml),
];

impl EntryNames {
    /// The ten portable v1 names, in order: `vaelenv` then `.vaelenv` for
    /// each suffix `vts`, `ts`, `toml`, `yaml`, `yml`.
    ///
    /// This is a named table, not a host default: hosts with other name
    /// orders, broader explicit extensions or other formats keep their own
    /// tables (see the host adapter contract).
    pub const PORTABLE_V1: Self = Self {
        entries: Cow::Borrowed(PORTABLE_V1_ENTRIES),
    };

    /// Build and validate a table from ordered `(basename, format)` pairs.
    ///
    /// Rejects an empty table, duplicate basenames, and any basename that
    /// is empty, `.`/`..`, or contains `/`, `\` or a control character
    /// (a single basename on every platform, never a path).
    ///
    /// # Errors
    ///
    /// Returns [`EntryNamesError`] describing the first offending pair.
    pub fn new<S>(entries: impl IntoIterator<Item = (S, Format)>) -> Result<Self, EntryNamesError>
    where
        S: AsRef<str>,
    {
        Self::from_specs(
            entries
                .into_iter()
                .map(|(basename, format)| EntrySpec::new(basename.as_ref().to_owned(), format)),
        )
    }

    /// Build and validate a table from [`EntrySpec`]s. Same rules as
    /// [`EntryNames::new`].
    ///
    /// # Errors
    ///
    /// Returns [`EntryNamesError`] describing the first offending spec.
    pub fn from_specs(
        entries: impl IntoIterator<Item = EntrySpec>,
    ) -> Result<Self, EntryNamesError> {
        let entries: Vec<EntrySpec> = entries.into_iter().collect();
        if entries.is_empty() {
            return Err(EntryNamesError::Empty);
        }
        for (index, spec) in entries.iter().enumerate() {
            validate_basename(spec.basename())?;
            if entries[..index]
                .iter()
                .any(|prior| prior.basename() == spec.basename())
            {
                return Err(EntryNamesError::Duplicate {
                    basename: spec.basename().to_owned(),
                });
            }
        }
        Ok(Self {
            entries: Cow::Owned(entries),
        })
    }

    /// The validated pairs, in priority order.
    #[must_use]
    pub fn entries(&self) -> &[EntrySpec] {
        &self.entries
    }

    /// Number of names in the table (never zero after validation).
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the table is empty. Validated tables never are; this exists
    /// for `len()` symmetry.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Format paired with `path`'s basename, if that exact basename is in
    /// the table.
    ///
    /// Matching is by basename only — never by suffix — so `other.toml`
    /// does not classify, and a custom `(".vaelenv", Format::Dotenv)` pair
    /// classifies a bare `.vaelenv` file.
    #[must_use]
    pub fn classify(&self, path: &Path) -> Option<Format> {
        let name = path.file_name()?;
        self.entries
            .iter()
            .find(|spec| name == OsStr::new(spec.basename()))
            .map(EntrySpec::format)
    }

    /// First eligible entry directly in `directory`, probing names in
    /// table order, or `None` if no candidate is eligible.
    ///
    /// `directory` must be absolute; it is used lexically (no
    /// canonicalization, no implicit current directory).
    ///
    /// `probe` decides eligibility of each candidate path and must return
    /// `Ok(false)` for anything that is not an eligible regular file
    /// (missing files may also be reported as `Ok(false)`; a
    /// `NotFound`-kind error from the probe is likewise treated as
    /// "not eligible" and search continues). Any probe returning
    /// `Ok(true)` wins immediately. Other probe errors stop the search
    /// and are returned as [`DiscoveryError::Probe`] with the candidate
    /// path.
    ///
    /// # Errors
    ///
    /// Returns [`DiscoveryError::RelativePath`] for a non-absolute
    /// `directory`, or [`DiscoveryError::Probe`] on a non-`NotFound`
    /// probe failure.
    pub fn in_dir<P>(&self, directory: &Path, mut probe: P) -> Result<Option<Entry>, DiscoveryError>
    where
        P: FnMut(&Path) -> io::Result<bool>,
    {
        self.search_dir(directory, &mut probe)
    }

    /// First eligible entry in `start_directory` or its nearest lexical
    /// ancestor, or `None` if no ancestor contains an eligible entry.
    ///
    /// Ancestors are taken lexically via [`Path::ancestors`]: `..` and
    /// `.` components are preserved, nothing is canonicalized, and the
    /// process current directory is never consulted implicitly. The
    /// nearest directory wins over table order in farther directories;
    /// within a directory, table order decides. Probe semantics and
    /// errors are exactly as in [`EntryNames::in_dir`].
    ///
    /// # Errors
    ///
    /// Returns [`DiscoveryError::RelativePath`] for a non-absolute
    /// `start_directory`, or [`DiscoveryError::Probe`] on a non-`NotFound`
    /// probe failure.
    pub fn find_up<P>(
        &self,
        start_directory: &Path,
        mut probe: P,
    ) -> Result<Option<Entry>, DiscoveryError>
    where
        P: FnMut(&Path) -> io::Result<bool>,
    {
        require_absolute(start_directory)?;
        for directory in start_directory.ancestors() {
            if let Some(entry) = self.search_dir(directory, &mut probe)? {
                return Ok(Some(entry));
            }
        }
        Ok(None)
    }

    fn search_dir<P>(
        &self,
        directory: &Path,
        probe: &mut P,
    ) -> Result<Option<Entry>, DiscoveryError>
    where
        P: FnMut(&Path) -> io::Result<bool>,
    {
        require_absolute(directory)?;
        for spec in self.entries.iter() {
            let candidate = directory.join(spec.basename());
            match probe(&candidate) {
                Ok(true) => {
                    return Ok(Some(Entry {
                        root: directory.to_path_buf(),
                        path: candidate,
                        format: spec.format(),
                    }));
                }
                Ok(false) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(source) => {
                    return Err(DiscoveryError::Probe {
                        path: candidate,
                        source,
                    });
                }
            }
        }
        Ok(None)
    }
}

fn validate_basename(basename: &str) -> Result<(), EntryNamesError> {
    let invalid = |reason: &'static str| EntryNamesError::InvalidBasename {
        basename: basename.to_owned(),
        reason,
    };
    if basename.is_empty() {
        return Err(invalid("basename must not be empty"));
    }
    if basename == "." || basename == ".." {
        return Err(invalid("basename must not be '.' or '..'"));
    }
    if basename.contains('/') || basename.contains('\\') {
        return Err(invalid(
            "basename must be a single name, not a path (no '/' or '\\')",
        ));
    }
    if basename.chars().any(char::is_control) {
        return Err(invalid("basename must not contain control characters"));
    }
    // Belt and braces on this platform: the name must be its own file name.
    if Path::new(basename).file_name() != Some(OsStr::new(basename)) {
        return Err(invalid("basename must be a single name, not a path"));
    }
    Ok(())
}

fn require_absolute(path: &Path) -> Result<(), DiscoveryError> {
    if path.is_absolute() {
        Ok(())
    } else {
        Err(DiscoveryError::RelativePath {
            path: path.to_path_buf(),
        })
    }
}

/// A discovered entry: the directory that was searched, the candidate
/// path within it, and the format paired with its basename.
///
/// Discovery is not authorization: holding an `Entry` proves only that
/// `probe` returned `Ok(true)` for this path at probe time.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Entry {
    /// Directory searched (the lexical ancestor for `find_up` hits).
    pub root: PathBuf,
    /// `root` joined with the matched basename, lexically.
    pub path: PathBuf,
    /// Format paired with the matched basename in the table.
    pub format: Format,
}

impl Entry {
    /// Directory the entry was found in.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Full candidate path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Format of the entry.
    #[must_use]
    pub const fn format(&self) -> Format {
        self.format
    }

    /// Basename of [`Self::path`]. Discovered entries always have one.
    #[must_use]
    pub fn basename(&self) -> &str {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
    }
}

/// Stable classification of a [`DiscoveryError`] for callers that match on
/// kind rather than on the concrete variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoveryErrorKind {
    /// The search directory was not absolute.
    RelativePath,
    /// The probe failed with a non-`NotFound` error.
    Probe,
}

/// Why a discovery search stopped with an error.
///
/// Both variants carry the offending path so callers can report or handle
/// the exact candidate; no logging happens here.
#[derive(Debug)]
pub enum DiscoveryError {
    /// The directory passed to `in_dir`/`find_up` was not absolute.
    /// Discovery never falls back to the process current directory.
    RelativePath {
        /// The relative directory as supplied.
        path: PathBuf,
    },
    /// The probe returned an error other than `NotFound` for a candidate.
    /// (`NotFound` and `Ok(false)` both simply continue the search.)
    Probe {
        /// Candidate path that was being probed.
        path: PathBuf,
        /// Underlying probe error, preserved as the cause.
        source: io::Error,
    },
}

impl DiscoveryError {
    /// Stable kind of this error.
    #[must_use]
    pub const fn kind(&self) -> DiscoveryErrorKind {
        match self {
            Self::RelativePath { .. } => DiscoveryErrorKind::RelativePath,
            Self::Probe { .. } => DiscoveryErrorKind::Probe,
        }
    }

    /// Path the error is about: the relative directory, or the candidate
    /// whose probe failed.
    #[must_use]
    pub fn path(&self) -> &Path {
        match self {
            Self::RelativePath { path } | Self::Probe { path, .. } => path,
        }
    }

    /// Underlying probe error, when this is a [`DiscoveryError::Probe`].
    #[must_use]
    pub const fn source(&self) -> Option<&io::Error> {
        match self {
            Self::RelativePath { .. } => None,
            Self::Probe { source, .. } => Some(source),
        }
    }
}

impl fmt::Display for DiscoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RelativePath { path } => {
                write!(
                    f,
                    "entry discovery requires an absolute directory: {}",
                    path.display()
                )
            }
            Self::Probe { path, source } => {
                write!(f, "entry probe failed for {}: {source}", path.display())
            }
        }
    }
}

impl Error for DiscoveryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::RelativePath { .. } => None,
            Self::Probe { source, .. } => Some(source),
        }
    }
}

/// Filesystem probe that accepts only a non-symlink regular file at
/// `path`, using `symlink_metadata` (link leaves are rejected).
///
/// Missing paths report `Ok(false)`; other metadata errors propagate so
/// discovery surfaces them with the candidate path. This is an
/// observation helper for adapters that skip symlinks — it authorizes
/// nothing, and a later open must still verify the exact bytes read.
///
/// # Errors
///
/// Propagates any `symlink_metadata` error other than `NotFound`.
pub fn probe_regular_file(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(!metadata.file_type().is_symlink() && metadata.is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Filesystem probe that accepts any regular file at `path`, following
/// symlinks via `metadata`.
///
/// This mirrors adapters that follow file links. It authorizes nothing:
/// following a link is a host policy decision, and safe loading still
/// requires the host's own link authorization and byte verification.
/// Missing paths report `Ok(false)`; other errors propagate.
///
/// # Errors
///
/// Propagates any `metadata` error other than `NotFound`.
pub fn probe_regular_file_following_links(path: &Path) -> io::Result<bool> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}
