// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! Which release this is, which releases are out, and putting one of them
//! in this one's place.
//!
//! Every release on GitHub carries a `manifest.json` naming each
//! platform's package with its URL, its size and its SHA-256 - the release
//! workflow writes it. That is what a switch reads: the list of releases
//! comes from GitHub's API, the package for this machine from the chosen
//! release's manifest, and the bytes are checked against the manifest's
//! digest before they are put anywhere, the road the models take (see
//! [`crate::models`]).
//!
//! Only releases from [`FIRST_SWITCHABLE`] on are offered. A release before
//! it has no page to come back up by, so a person who went there would be
//! stranded.
//!
//! How a package goes in place is the platform's affair. Windows runs the
//! installer, which replaces the files once the app has closed. macOS
//! copies the app out of the disk image over the bundle this is running
//! from. An AppImage is written over the file it was started from. A .deb,
//! an .rpm or a pacman package is handed to the desktop's installer. The
//! caller closes the app where that is needed and [`relaunch`] starts the
//! new one.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;

use pdh_cut_core::Halt;

use crate::dirs::AppDirs;
use crate::models;

/// The repository the releases are read from.
pub const REPO: &str = "phamduchieu3112/pdh-cut";

/// The first release with a Version page: the earliest one a person can
/// come back from, so the earliest one offered.
pub const FIRST_SWITCHABLE: Version = Version::new(0, 2, 5);

/// GitHub's list of the repository's releases, newest first. A hundred
/// covers years of releases at this pace.
const RELEASES_URL: &str =
    "https://api.github.com/repos/phamduchieu3112/pdh-cut/releases?per_page=100";

/// A release's number: `0.2.5`. A tag carries a `v` in front of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// The first number.
    pub major: u64,
    /// The second.
    pub minor: u64,
    /// The third.
    pub patch: u64,
}

impl Version {
    /// The version with these three numbers.
    pub const fn new(major: u64, minor: u64, patch: u64) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    /// `0.2.5` or `v0.2.5`. Anything else - a pre-release such as
    /// `v0.3.0-beta.1`, the `nightly` tag, two numbers - is `None`: not a
    /// release a person is offered.
    pub fn parse(text: &str) -> Option<Version> {
        let text = text.trim();
        let text = text.strip_prefix('v').unwrap_or(text);
        let mut parts = text.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Version::new(major, minor, patch))
    }

    /// The version this binary was built as: the workspace's.
    pub fn current() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version::new(0, 0, 0))
    }

    /// The release's tag: `v0.2.5`.
    pub fn tag(self) -> String {
        format!("v{self}")
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// One release a person can switch to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    /// Its number.
    pub version: Version,
    /// Its tag on GitHub, `v0.2.5`, which names its download folder.
    pub tag: String,
    /// The day it was published, `2026-09-24`; empty when GitHub did not
    /// say.
    pub published: String,
}

/// Reads GitHub's answer to the releases request: the stable releases from
/// [`FIRST_SWITCHABLE`] on, newest first. Drafts and pre-releases are left
/// out, as is anything whose tag is not a plain version.
pub fn releases_from_json(json: &str) -> Result<Vec<Release>, String> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| format!("the release list does not read as JSON: {error}"))?;
    let Some(entries) = value.as_array() else {
        // GitHub answers an object with a message when it refuses: the
        // rate limit, for the most part.
        return Err(format!("GitHub answered: {}", github_message(&value)));
    };
    let mut releases: Vec<Release> = entries
        .iter()
        .filter_map(|entry| {
            let flag = |name: &str| {
                entry
                    .get(name)
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false)
            };
            if flag("draft") || flag("prerelease") {
                return None;
            }
            let tag = entry.get("tag_name")?.as_str()?;
            let version = Version::parse(tag)?;
            if version < FIRST_SWITCHABLE {
                return None;
            }
            let published = entry
                .get("published_at")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .chars()
                .take(10)
                .collect();
            Some(Release {
                version,
                tag: tag.to_owned(),
                published,
            })
        })
        .collect();
    releases.sort_by_key(|r| std::cmp::Reverse(r.version));
    releases.dedup_by(|a, b| a.version == b.version);
    Ok(releases)
}

/// The `message` of a GitHub error body, or the body's first line.
fn github_message(value: &serde_json::Value) -> String {
    value
        .get("message")
        .and_then(serde_json::Value::as_str)
        .map_or_else(
            || value.to_string().chars().take(200).collect(),
            str::to_owned,
        )
}

/// Asks GitHub for the releases; see [`releases_from_json`].
pub fn fetch_releases() -> Result<Vec<Release>, String> {
    fetch_releases_from(RELEASES_URL)
}

/// Asks `url` for a GitHub Releases JSON list; see [`releases_from_json`].
pub fn fetch_releases_from(url: &str) -> Result<Vec<Release>, String> {
    releases_from_json(&get_text(url)?)
}

/// The GitHub release page for `tag`, or the repository's latest release
/// page when `tag` is absent or empty.
pub fn release_page_url(tag: Option<&str>) -> String {
    match tag.map(str::trim).filter(|tag| !tag.is_empty()) {
        Some(tag) => format!("https://github.com/{REPO}/releases/tag/{tag}"),
        None => format!("https://github.com/{REPO}/releases/latest"),
    }
}

/// The newest stable release in `releases` strictly greater than `current`,
/// if one exists.
pub fn latest_update(current: Version, releases: &[Release]) -> Option<&Release> {
    releases
        .iter()
        .filter(|release| release.version > current)
        .max_by_key(|release| release.version)
}

/// Where this build sits among the releases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// This build is the newest release.
    Latest,
    /// A newer release is out: this one.
    Behind(Version),
    /// This build is newer than any release: a build from the tree.
    Ahead,
    /// No release from [`FIRST_SWITCHABLE`] on is out.
    NoReleases,
}

/// Where `current` sits among `releases`.
pub fn standing(current: Version, releases: &[Release]) -> Standing {
    match releases.iter().map(|release| release.version).max() {
        None => Standing::NoReleases,
        Some(newest) if newest > current => Standing::Behind(newest),
        Some(newest) if newest < current => Standing::Ahead,
        Some(_) => Standing::Latest,
    }
}

/// The kind of package this build was installed from, which is the kind
/// that goes in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageKind {
    /// A macOS disk image with the app in it.
    Dmg,
    /// The Windows installer, `PDH-Cut-<version>-windows-<arch>-setup.exe`.
    Setup,
    /// The Windows Installer package, `PDH-Cut-<version>-windows-<arch>.msi`:
    /// the per-machine install an administrator deploys.
    Msi,
    /// A Linux AppImage: one file, started where it lies.
    AppImage,
    /// A Debian package.
    Deb,
    /// An RPM.
    Rpm,
    /// An Arch package.
    Pacman,
}

impl PackageKind {
    /// The key the release manifest files the package under.
    pub fn key(self) -> &'static str {
        match self {
            PackageKind::Dmg => "dmg",
            PackageKind::Setup => "setup",
            PackageKind::Msi => "msi",
            PackageKind::AppImage => "appimage",
            PackageKind::Deb => "deb",
            PackageKind::Rpm => "rpm",
            PackageKind::Pacman => "pacman",
        }
    }
}

/// Why this build cannot be replaced from here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixed {
    /// A Flatpak: Flatpak keeps it up to date.
    Flatpak,
    /// A phone: its app store keeps it up to date.
    Store,
    /// Not installed from any package this knows - a build from the tree,
    /// a distribution's own package.
    NotFromPackage,
}

/// How this build was installed, or why it cannot be switched from here.
/// Worked out once: on Linux it reads the package databases.
pub fn installed_as() -> Result<PackageKind, Fixed> {
    static KNOWN: OnceLock<Result<PackageKind, Fixed>> = OnceLock::new();
    *KNOWN.get_or_init(|| {
        if cfg!(target_os = "macos") {
            macos_kind(own_bundle().is_some())
        } else if cfg!(target_os = "windows") {
            let dir = current_install_dir();
            windows_kind(
                dir.as_deref()
                    .is_some_and(|dir| dir.join("unins000.exe").is_file()),
                dir.as_deref().is_some_and(in_program_files),
            )
        } else if cfg!(target_os = "linux") {
            linux_kind(
                std::env::var_os("APPIMAGE").is_some(),
                std::env::var_os("FLATPAK_ID").is_some(),
                Path::new("/var/lib/dpkg/info/pdh-cut.list").exists(),
                pacman_has_pdh_cut(),
                rpm_has_pdh_cut(),
            )
        } else {
            Err(Fixed::Store)
        }
    })
}

/// A macOS install: only an app bundle can be swapped in place.
fn macos_kind(in_bundle: bool) -> Result<PackageKind, Fixed> {
    if in_bundle {
        Ok(PackageKind::Dmg)
    } else {
        Err(Fixed::NotFromPackage)
    }
}

/// The folder containing the running executable, if known.
pub fn current_install_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
}

/// Formats `/DIR=<path>` for Windows Inno Setup when `dir` is a valid non-C
/// local folder path within the installer length limit.
pub fn windows_setup_dir_arg(dir: &Path) -> Option<String> {
    let raw = dir.to_str()?.trim();
    let cleaned = raw
        .strip_prefix(r"\\?\")
        .unwrap_or(raw)
        .trim_end_matches('\\');
    if cleaned.starts_with(r"\\") {
        return None;
    }
    let bytes = cleaned.as_bytes();
    if bytes.len() <= 3
        || !bytes[0].is_ascii_alphabetic()
        || bytes[1] != b':'
        || bytes[2] != b'\\'
        || bytes[0].eq_ignore_ascii_case(&b'C')
    {
        return None;
    }
    let rest = &cleaned[3..];
    if rest.is_empty() || rest.split('\\').any(|segment| segment.is_empty()) {
        return None;
    }
    if cleaned.len() > 180 {
        return None;
    }
    Some(format!("/DIR={cleaned}"))
}

fn normalize_win_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    let trimmed = text.trim();
    let stripped = trimmed.strip_prefix(r"\\?\").unwrap_or(trimmed);
    stripped.replace('/', "\\").to_ascii_lowercase()
}

/// A Windows install, from where the executable is and what sits beside
/// it. The setup leaves its
/// uninstaller beside the program; the .msi leaves none and always
/// installs under Program Files. Anything else - the portable zip, a build
/// from the tree - came from no installer, and an update from here would
/// put a second copy beside it rather than replace it.
fn windows_kind(uninstaller: bool, program_files: bool) -> Result<PackageKind, Fixed> {
    if uninstaller {
        Ok(PackageKind::Setup)
    } else if program_files {
        Ok(PackageKind::Msi)
    } else {
        Err(Fixed::NotFromPackage)
    }
}

/// Whether `dir` is under one of Windows' Program Files folders.
fn in_program_files(dir: &Path) -> bool {
    let dir = normalize_win_path(dir);
    ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"]
        .into_iter()
        .filter_map(std::env::var_os)
        .any(|root| {
            let root = normalize_win_path(Path::new(&root));
            let root = root.trim_end_matches('\\');
            !root.is_empty()
                && (dir == root
                    || dir
                        .strip_prefix(root)
                        .is_some_and(|rest| rest.starts_with('\\')))
        })
}

/// A Linux install, from what is on the machine: an AppImage says so in
/// the environment, and a package is in its manager's database.
fn linux_kind(
    appimage: bool,
    flatpak: bool,
    dpkg: bool,
    pacman: bool,
    rpm: bool,
) -> Result<PackageKind, Fixed> {
    if flatpak {
        Err(Fixed::Flatpak)
    } else if appimage {
        Ok(PackageKind::AppImage)
    } else if dpkg {
        Ok(PackageKind::Deb)
    } else if pacman {
        Ok(PackageKind::Pacman)
    } else if rpm {
        Ok(PackageKind::Rpm)
    } else {
        Err(Fixed::NotFromPackage)
    }
}

/// Whether pacman's database lists the `pdh-cut` package: a folder named
/// `pdh-cut-<version>-<release>` under its local store.
fn pacman_has_pdh_cut() -> bool {
    std::fs::read_dir("/var/lib/pacman/local").is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.strip_prefix("pdh-cut-")
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        })
    })
}

/// Whether the RPM database lists `pdh-cut`. Asked of `rpm` itself, and only
/// where there is a database to ask about.
fn rpm_has_pdh_cut() -> bool {
    Path::new("/var/lib/rpm").exists()
        && Command::new("rpm")
            .args(["-q", "pdh-cut"])
            .output()
            .is_ok_and(|output| output.status.success())
}

/// One platform's package in a release: what to fetch and what it must
/// hash to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// Its file name, `PDH-Cut-0.2.5-macos-arm64.dmg`.
    pub file: String,
    /// Where to fetch it.
    pub url: String,
    /// Its size, for the progress bar before the server has said.
    pub bytes: u64,
    /// Its SHA-256 as lowercase hex.
    pub sha256: String,
}

/// The name the manifest gives this machine's architecture: the builds
/// say `arm64` for a Mac and `aarch64` everywhere else.
pub fn manifest_arch(os: &str, arch: &str) -> String {
    match (os, arch) {
        ("macos", "aarch64") => "arm64".to_owned(),
        _ => arch.to_owned(),
    }
}

/// The package of `kind` for `os` on `arch` in a release's manifest.
pub fn package_from_manifest(
    json: &str,
    os: &str,
    arch: &str,
    kind: PackageKind,
) -> Result<Package, String> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| format!("the release manifest does not read as JSON: {error}"))?;
    let entry = value
        .get("binaries")
        .and_then(|binaries| binaries.get(os))
        .and_then(|platform| platform.get(manifest_arch(os, arch)))
        .and_then(|machine| machine.get(kind.key()))
        .ok_or_else(|| format!("the release has no {} package for {os} {arch}", kind.key()))?;
    let text = |name: &str| {
        entry
            .get(name)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("the manifest's package has no {name}"))
    };
    let file = text("file")?;
    // The name goes into a path under the app's own folder, and comes off
    // the network: a name with a folder in it is refused, not honoured.
    if file.is_empty() || file.starts_with('.') || file.contains(['/', '\\']) {
        return Err(format!(
            "the manifest names the package {file:?}, which is not a file name"
        ));
    }
    Ok(Package {
        file,
        url: text("url")?,
        bytes: entry
            .get("bytes")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
        sha256: text("sha256")?,
    })
}

/// Where a release's manifest is.
pub fn manifest_url(tag: &str) -> String {
    format!("https://github.com/{REPO}/releases/download/{tag}/manifest.json")
}

/// The package of `kind` for this machine in `release`, from its manifest.
pub fn fetch_package(release: &Release, kind: PackageKind) -> Result<Package, String> {
    fetch_package_from(
        &manifest_url(&release.tag),
        std::env::consts::OS,
        std::env::consts::ARCH,
        kind,
    )
}

/// The package of `kind` for `os` on `arch` from the manifest at `url`.
pub fn fetch_package_from(
    url: &str,
    os: &str,
    arch: &str,
    kind: PackageKind,
) -> Result<Package, String> {
    package_from_manifest(&get_text(url)?, os, arch, kind)
}

/// Where packages are downloaded to.
pub fn folder(dirs: &AppDirs) -> PathBuf {
    dirs.data.join("updates")
}

/// Fetches `package` into `folder` and checks it against its digest,
/// reporting `(received, total)` bytes as it goes and ending with
/// [`Halt::Cancelled`] when `cancel` is set. One package at a time:
/// whatever an earlier switch left in the folder goes first, but a partial
/// of this same package stays and is resumed.
pub fn download_package(
    package: &Package,
    folder: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, Halt> {
    std::fs::create_dir_all(folder)
        .map_err(|error| format!("could not create {}: {error}", folder.display()))?;
    let partial = folder.join(format!("{}.part", package.file));
    let done = folder.join(&package.file);
    if let Ok(entries) = std::fs::read_dir(folder) {
        for path in entries.flatten().map(|entry| entry.path()) {
            if path != partial {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    models::download(&package.url, &partial, package.bytes, cancel, progress)?;
    if let Err(error) = models::verify(&partial, &package.sha256) {
        let _ = std::fs::remove_file(&partial);
        return Err(Halt::Failed(error));
    }
    std::fs::rename(&partial, &done)
        .map_err(|error| format!("could not write {}: {error}", done.display()))?;
    Ok(done)
}

/// What [`install`] did, which decides what the app does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Installed {
    /// The installer is running: the app closes so it can finish.
    InstallerRunning,
    /// The new build is in this one's place: the app closes and
    /// [`relaunch`] starts it.
    Replaced,
    /// The package is open in the desktop's installer: the person finishes
    /// there and starts the app again.
    Opened,
}

/// Puts `package`, a file of `kind` already checked against its digest, in
/// this build's place.
pub fn install(package: &Path, kind: PackageKind) -> Result<Installed, String> {
    install_in(package, kind, current_install_dir().as_deref())
}

/// Puts `package`, a file of `kind` already checked against its digest, in
/// `current_dir`'s place when supported.
pub fn install_in(
    package: &Path,
    kind: PackageKind,
    current_dir: Option<&Path>,
) -> Result<Installed, String> {
    match kind {
        PackageKind::Setup => {
            let mut command = Command::new(package);
            if let Some(dir_arg) = current_dir.and_then(windows_setup_dir_arg) {
                command.arg(dir_arg);
            }
            command
                .spawn()
                .map_err(|error| format!("could not start {}: {error}", package.display()))?;
            Ok(Installed::InstallerRunning)
        }
        // msiexec asks for the elevation a per-machine package needs, and
        // the package's MajorUpgrade takes the old version out.
        PackageKind::Msi => {
            Command::new("msiexec")
                .arg("/i")
                .arg(package)
                .spawn()
                .map_err(|error| format!("could not start msiexec: {error}"))?;
            Ok(Installed::InstallerRunning)
        }
        PackageKind::Dmg => replace_from_dmg(package),
        PackageKind::AppImage => replace_appimage(package),
        PackageKind::Deb | PackageKind::Rpm | PackageKind::Pacman => {
            run(Command::new("xdg-open").arg(package))?;
            Ok(Installed::Opened)
        }
    }
}

/// The `.app` this process runs from, or `None` for a bare binary.
fn own_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors()
        .find(|path| path.extension().is_some_and(|extension| extension == "app"))
        .map(Path::to_path_buf)
}

/// Mounts the image, copies the app out of it over this one's bundle, and
/// unmounts. A process not running from a bundle - a build from the tree -
/// gets the image opened in the Finder instead, to drag from as always;
/// so does one whose bundle could not be replaced, with the reason.
fn replace_from_dmg(dmg: &Path) -> Result<Installed, String> {
    let Some(bundle) = own_bundle() else {
        run(Command::new("open").arg(dmg))?;
        return Ok(Installed::Opened);
    };
    let mount = std::env::temp_dir().join(format!("pdh-cut-update-{}", std::process::id()));
    run(Command::new("hdiutil")
        .args([
            "attach",
            "-nobrowse",
            "-readonly",
            "-noverify",
            "-mountpoint",
        ])
        .arg(&mount)
        .arg(dmg))?;
    let swapped = swap_bundle(&mount, &bundle);
    let _ = run(Command::new("hdiutil")
        .arg("detach")
        .arg(&mount)
        .arg("-quiet"));
    match swapped {
        Ok(()) => Ok(Installed::Replaced),
        Err(error) => {
            let _ = run(Command::new("open").arg(dmg));
            Err(error)
        }
    }
}

/// The app in `mount` copied beside `bundle`, then swapped in; the old
/// bundle is put back if the swap fails halfway.
fn swap_bundle(mount: &Path, bundle: &Path) -> Result<(), String> {
    let fresh = std::fs::read_dir(mount)
        .map_err(|error| format!("could not read the disk image: {error}"))?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|extension| extension == "app"))
        .ok_or_else(|| "the disk image holds no app".to_owned())?;
    let staged = bundle.with_extension("app.new");
    let retired = bundle.with_extension("app.old");
    let _ = std::fs::remove_dir_all(&staged);
    let _ = std::fs::remove_dir_all(&retired);
    // ditto, not a copy of our own: it keeps the bundle's signature,
    // its links and its resource forks as the Finder would.
    run(Command::new("ditto").arg(&fresh).arg(&staged))?;
    std::fs::rename(bundle, &retired)
        .map_err(|error| format!("could not move {} aside: {error}", bundle.display()))?;
    if let Err(error) = std::fs::rename(&staged, bundle) {
        let _ = std::fs::rename(&retired, bundle);
        let _ = std::fs::remove_dir_all(&staged);
        return Err(format!("could not put the new app in place: {error}"));
    }
    let _ = std::fs::remove_dir_all(&retired);
    // The bundle came off the network, and Gatekeeper would refuse an
    // unsigned one for that - the README's own advice for a first install.
    let _ = run(Command::new("xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(bundle));
    Ok(())
}

/// Writes the new AppImage over the file this one was started from, which
/// the environment names; the launcher entries that point at it keep
/// working.
fn replace_appimage(package: &Path) -> Result<Installed, String> {
    let target = std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .ok_or_else(|| "this is not running as an AppImage".to_owned())?;
    let mut staged = target.clone().into_os_string();
    staged.push(".new");
    let staged = PathBuf::from(staged);
    std::fs::copy(package, &staged)
        .map_err(|error| format!("could not write {}: {error}", staged.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))
            .map_err(|error| format!("could not mark {} executable: {error}", staged.display()))?;
    }
    std::fs::rename(&staged, &target)
        .map_err(|error| format!("could not replace {}: {error}", target.display()))?;
    Ok(Installed::Replaced)
}

/// Starts the build now in place a moment from now, so the caller can quit
/// first. Nothing on Windows, where the installer offers to start the app
/// itself.
pub fn relaunch() -> Result<(), String> {
    if cfg!(target_os = "macos") {
        let bundle = own_bundle().ok_or_else(|| "not running from an app bundle".to_owned())?;
        detach(
            Command::new("sh")
                .args(["-c", "sleep 1; open -n \"$0\""])
                .arg(bundle),
        )
    } else if cfg!(target_os = "linux") {
        let target = std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .or_else(|| std::env::current_exe().ok())
            .ok_or_else(|| "could not tell what to start".to_owned())?;
        detach(
            Command::new("sh")
                .args(["-c", "sleep 1; exec \"$0\""])
                .arg(target),
        )
    } else {
        Ok(())
    }
}

/// Starts this build again, on `project` when one was open, so a setting
/// read only at launch - drawing on the GPU or in software - takes hold.
/// The caller saves, closes the project and quits; the new process opens
/// it once this one has let go of its lock. A Mac's app is started from
/// its bundle, so the Dock shows the one PDH Cut; a build from the tree,
/// Linux and Windows start the executable itself. Nothing on a phone.
pub fn restart(project: Option<&Path>) -> Result<(), String> {
    if cfg!(target_os = "android") {
        return Err("a phone's app is started from its launcher".to_owned());
    }
    let mut args: Vec<std::ffi::OsString> = Vec::new();
    if let Some(project) = project {
        args.push("--project".into());
        args.push(project.into());
    }
    if cfg!(target_os = "macos")
        && let Some(bundle) = own_bundle()
    {
        return detach(
            Command::new("sh")
                .args(["-c", "sleep 1; exec open -n \"$0\" --args \"$@\""])
                .arg(bundle)
                .args(&args),
        );
    }
    let target = std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .ok_or_else(|| "could not tell what to start".to_owned())?;
    if cfg!(windows) {
        // The project is saved and its lock let go before this is called,
        // so the new window can open it straight away.
        return detach(Command::new(target).args(&args));
    }
    detach(
        Command::new("sh")
            .args(["-c", "sleep 1; exec \"$0\" \"$@\""])
            .arg(target)
            .args(&args),
    )
}

/// Runs a command to its end and reads its failure off standard error.
fn run(command: &mut Command) -> Result<(), String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let output = command
        .output()
        .map_err(|error| format!("could not run {program}: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&output.stderr);
    let said = said.trim();
    Err(if said.is_empty() {
        format!("{program} failed ({})", output.status)
    } else {
        format!("{program} failed: {said}")
    })
}

/// Starts a command and lets it go, with no pipes back to this process.
fn detach(command: &mut Command) -> Result<(), String> {
    let program = command.get_program().to_string_lossy().into_owned();
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("could not start {program}: {error}"))
}

/// One GET, read whole as text. GitHub wants a user agent and says so with
/// a 403 otherwise.
fn get_text(url: &str) -> Result<String, String> {
    let agent = format!("PDH-Cut/{}", Version::current());
    let response = crate::net::get(
        url,
        std::time::Duration::from_secs(20),
        std::time::Duration::from_secs(30),
        crate::net::Trust::Shipped,
        &|request| {
            request
                .set("User-Agent", &agent)
                .set("Accept", "application/vnd.github+json")
        },
    )
    .map_err(|failure| {
        let crate::net::Failure {
            error,
            cause,
            proxy,
        } = *failure;
        match error {
            ureq::Error::Status(code, response) => {
                let body = response.into_string().unwrap_or_default();
                let said = serde_json::from_str::<serde_json::Value>(&body)
                    .map(|value| github_message(&value))
                    .unwrap_or_else(|_| body.chars().take(200).collect());
                format!("{url} answered {code}: {said}")
            }
            other => {
                let through = proxy
                    .map(|proxy| format!(" (through the proxy {proxy})"))
                    .unwrap_or_default();
                format!(
                    "{url} did not answer: {}{through}: {other}",
                    cause.describe()
                )
            }
        }
    })?;
    response
        .into_string()
        .map_err(|error| format!("{url} was cut short: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_reads_a_tag_and_orders_by_its_numbers() {
        assert_eq!(Version::parse("v0.2.5"), Some(Version::new(0, 2, 5)));
        assert_eq!(Version::parse("0.2.5"), Some(Version::new(0, 2, 5)));
        assert_eq!(Version::parse(" v1.0.0 "), Some(Version::new(1, 0, 0)));
        for not_a_release in ["v0.3.0-beta.1", "nightly", "0.2", "0.2.5.1", "", "v"] {
            assert_eq!(Version::parse(not_a_release), None, "{not_a_release:?}");
        }
        // By number, not by text: ten comes after nine.
        assert!(Version::new(0, 2, 10) > Version::new(0, 2, 9));
        assert!(Version::new(0, 3, 0) > Version::new(0, 2, 99));
        assert!(Version::new(1, 0, 0) > Version::new(0, 9, 9));
        assert_eq!(Version::new(0, 2, 5).to_string(), "0.2.5");
        assert_eq!(Version::new(0, 2, 5).tag(), "v0.2.5");
        assert!(Version::current() >= Version::new(0, 2, 4));
    }

    const RELEASES: &str = r#"[
        {"tag_name": "nightly", "draft": false, "prerelease": true, "published_at": "2026-10-03T01:00:00Z"},
        {"tag_name": "v0.2.7", "draft": true, "prerelease": false, "published_at": null},
        {"tag_name": "v0.3.0-beta.1", "draft": false, "prerelease": true, "published_at": "2026-10-02T12:00:00Z"},
        {"tag_name": "v0.2.5", "draft": false, "prerelease": false, "published_at": "2026-09-28T09:30:00Z"},
        {"tag_name": "v0.2.6", "draft": false, "prerelease": false, "published_at": "2026-10-01T17:34:02Z"},
        {"tag_name": "v0.2.4", "draft": false, "prerelease": false, "published_at": "2026-09-24T17:34:02Z"},
        {"tag_name": "v0.2.6", "draft": false, "prerelease": false, "published_at": "2026-10-01T17:34:02Z"}
    ]"#;

    #[test]
    fn the_list_keeps_stable_releases_from_the_first_switchable_newest_first() {
        let releases = releases_from_json(RELEASES).expect("reads");
        let versions: Vec<String> = releases
            .iter()
            .map(|release| release.version.to_string())
            .collect();
        assert_eq!(versions, ["0.2.6", "0.2.5"]);
        assert_eq!(releases[0].tag, "v0.2.6");
        assert_eq!(releases[0].published, "2026-10-01");
        assert_eq!(releases[1].published, "2026-09-28");
        assert!(releases_from_json("[]").expect("reads").is_empty());
    }

    #[test]
    fn a_refusal_from_github_is_read_out_in_its_own_words() {
        let error = releases_from_json(r#"{"message": "API rate limit exceeded for 1.2.3.4."}"#)
            .expect_err("refused");
        assert!(error.contains("rate limit"), "{error}");
        assert!(releases_from_json("not json").is_err());
    }

    #[test]
    fn standing_says_where_this_build_sits() {
        let releases = releases_from_json(RELEASES).expect("reads");
        assert_eq!(
            standing(Version::new(0, 2, 5), &releases),
            Standing::Behind(Version::new(0, 2, 6))
        );
        assert_eq!(standing(Version::new(0, 2, 6), &releases), Standing::Latest);
        assert_eq!(standing(Version::new(0, 2, 7), &releases), Standing::Ahead);
        assert_eq!(standing(Version::new(0, 2, 6), &[]), Standing::NoReleases);
    }

    const MANIFEST: &str = r#"{
        "schema": 2, "version": "0.2.6", "tag": "v0.2.6",
        "binaries": {
            "macos": {"arm64": {"dmg": {"file": "PDH-Cut-0.2.6-macos-arm64.dmg", "url": "https://example.test/arm64.dmg", "bytes": 59456586, "sha256": "26cc"}}},
            "linux": {"x86_64": {"appimage": {"file": "PDH-Cut-0.2.6-x86_64.AppImage", "url": "https://example.test/x.AppImage", "bytes": 1, "sha256": "5c75"},
                                 "deb": {"file": "../evil.deb", "url": "https://example.test/evil", "bytes": 1, "sha256": "00"}}},
            "windows": {"aarch64": {"setup": {"file": "PDH-Cut-0.2.6-windows-aarch64-setup.exe", "url": "https://example.test/setup.exe", "sha256": "7042"}}}
        }
    }"#;

    #[test]
    fn the_package_is_found_by_platform_architecture_and_kind() {
        let mac =
            package_from_manifest(MANIFEST, "macos", "aarch64", PackageKind::Dmg).expect("a Mac's");
        assert_eq!(mac.file, "PDH-Cut-0.2.6-macos-arm64.dmg");
        assert_eq!(mac.bytes, 59456586);
        assert_eq!(mac.sha256, "26cc");
        let appimage = package_from_manifest(MANIFEST, "linux", "x86_64", PackageKind::AppImage)
            .expect("an AppImage");
        assert_eq!(appimage.url, "https://example.test/x.AppImage");
        // A size the manifest leaves out is zero, not a refusal.
        let setup = package_from_manifest(MANIFEST, "windows", "aarch64", PackageKind::Setup)
            .expect("an installer");
        assert_eq!(setup.bytes, 0);
        let missing = package_from_manifest(MANIFEST, "windows", "x86_64", PackageKind::Setup)
            .expect_err("no x86_64 Windows build in this manifest");
        assert!(
            missing.contains("no setup package for windows x86_64"),
            "{missing}"
        );
        // A file name with a folder in it is not a file name.
        let evil = package_from_manifest(MANIFEST, "linux", "x86_64", PackageKind::Deb)
            .expect_err("refused");
        assert!(evil.contains("not a file name"), "{evil}");
    }

    #[test]
    fn the_manifest_names_a_mac_arm64_and_everything_else_aarch64() {
        assert_eq!(manifest_arch("macos", "aarch64"), "arm64");
        assert_eq!(manifest_arch("macos", "x86_64"), "x86_64");
        assert_eq!(manifest_arch("linux", "aarch64"), "aarch64");
        assert_eq!(manifest_arch("windows", "aarch64"), "aarch64");
    }

    #[test]
    fn a_linux_install_is_told_by_what_is_on_the_machine() {
        assert_eq!(
            linux_kind(true, false, false, false, false),
            Ok(PackageKind::AppImage)
        );
        assert_eq!(
            linux_kind(false, false, true, false, false),
            Ok(PackageKind::Deb)
        );
        assert_eq!(
            linux_kind(false, false, false, true, false),
            Ok(PackageKind::Pacman)
        );
        assert_eq!(
            linux_kind(false, false, false, false, true),
            Ok(PackageKind::Rpm)
        );
        // A Flatpak is a Flatpak whatever else the environment says.
        assert_eq!(
            linux_kind(true, true, true, false, false),
            Err(Fixed::Flatpak)
        );
        assert_eq!(
            linux_kind(false, false, false, false, false),
            Err(Fixed::NotFromPackage)
        );
        // The setup's uninstaller wins even under Program Files,
        // where an administrator's run of the setup also puts it; the .msi
        // is the Program Files install without one; the portable zip is
        // neither.
        assert_eq!(windows_kind(true, false), Ok(PackageKind::Setup));
        assert_eq!(windows_kind(true, true), Ok(PackageKind::Setup));
        assert_eq!(windows_kind(false, true), Ok(PackageKind::Msi));
        assert_eq!(windows_kind(false, false), Err(Fixed::NotFromPackage));
        for kind in [
            PackageKind::Dmg,
            PackageKind::Setup,
            PackageKind::Msi,
            PackageKind::AppImage,
            PackageKind::Deb,
            PackageKind::Rpm,
            PackageKind::Pacman,
        ] {
            assert!(!kind.key().is_empty());
        }
        assert_eq!(
            manifest_url("v0.2.6"),
            "https://github.com/phamduchieu3112/pdh-cut/releases/download/v0.2.6/manifest.json"
        );
    }

    #[test]
    fn the_updates_folder_hangs_off_the_data_directory() {
        let dirs = AppDirs::under(Path::new("/tmp/pdh-cut-updates-test"));
        assert_eq!(
            folder(&dirs),
            Path::new("/tmp/pdh-cut-updates-test/updates")
        );
    }

    #[test]
    fn semver_ordering_and_latest_update_ignore_drafts_and_prereleases() {
        assert!(Version::new(0, 2, 15) > Version::new(0, 2, 14));
        assert!(Version::new(0, 10, 0) > Version::new(0, 2, 99));
        assert!(Version::new(1, 0, 0) > Version::new(0, 99, 99));

        // Even if a tag carries prerelease suffix with prerelease=false, Version::parse rejects it.
        let json = r#"[
            {"tag_name": "v0.2.16", "draft": true, "prerelease": false, "published_at": "2026-12-04T00:00:00Z"},
            {"tag_name": "v0.2.16-beta.1", "draft": false, "prerelease": false, "published_at": "2026-12-04T00:00:00Z"},
            {"tag_name": "v0.2.15-rc.1", "draft": false, "prerelease": true, "published_at": "2026-12-04T00:00:00Z"},
            {"tag_name": "v0.2.14", "draft": false, "prerelease": false, "published_at": "2026-12-03T00:00:00Z"},
            {"tag_name": "v0.2.15", "draft": false, "prerelease": false, "published_at": "2026-12-04T00:00:00Z"}
        ]"#;
        let releases = releases_from_json(json).expect("reads");
        assert_eq!(
            releases.iter().map(|r| r.version).collect::<Vec<_>>(),
            vec![Version::new(0, 2, 15), Version::new(0, 2, 14)]
        );
        assert_eq!(
            latest_update(Version::new(0, 2, 14), &releases).map(|r| r.version),
            Some(Version::new(0, 2, 15))
        );
        assert_eq!(latest_update(Version::new(0, 2, 15), &releases), None);
        assert_eq!(latest_update(Version::new(0, 2, 16), &releases), None);
        assert_eq!(latest_update(Version::new(0, 2, 14), &[]), None);
    }

    #[test]
    fn windows_dir_arg_keeps_valid_non_c_paths_and_rejects_c_or_roots() {
        assert_eq!(
            windows_setup_dir_arg(Path::new(r"D:\PDH Cut")),
            Some("/DIR=D:\\PDH Cut".to_owned())
        );
        assert_eq!(
            windows_setup_dir_arg(Path::new(r"E:\Apps\PDH Cut\")),
            Some("/DIR=E:\\Apps\\PDH Cut".to_owned())
        );
        assert_eq!(
            windows_setup_dir_arg(Path::new(r"\\?\D:\PDH Cut")),
            Some("/DIR=D:\\PDH Cut".to_owned())
        );
        assert_eq!(windows_setup_dir_arg(Path::new(r"C:\PDH Cut")), None);
        assert_eq!(
            windows_setup_dir_arg(Path::new(r"c:\Program Files\PDH Cut")),
            None
        );
        assert_eq!(windows_setup_dir_arg(Path::new(r"D:\")), None);
        assert_eq!(windows_setup_dir_arg(Path::new("D:")), None);
        assert_eq!(
            windows_setup_dir_arg(Path::new(r"\\server\share\PDH Cut")),
            None
        );
        let too_long = format!(r"D:\{}", "a".repeat(180));
        assert_eq!(windows_setup_dir_arg(Path::new(&too_long)), None);
    }

    #[test]
    fn release_page_and_macos_kind_cover_fallback_cases() {
        assert_eq!(
            release_page_url(Some("v0.2.15")),
            "https://github.com/phamduchieu3112/pdh-cut/releases/tag/v0.2.15"
        );
        assert_eq!(
            release_page_url(None),
            "https://github.com/phamduchieu3112/pdh-cut/releases/latest"
        );
        assert_eq!(
            release_page_url(Some("   ")),
            "https://github.com/phamduchieu3112/pdh-cut/releases/latest"
        );
        assert_eq!(macos_kind(true), Ok(PackageKind::Dmg));
        assert_eq!(macos_kind(false), Err(Fixed::NotFromPackage));

        let full_manifest = r#"{
            "schema": 2,
            "version": "0.2.15",
            "tag": "v0.2.15",
            "binaries": {
                "windows": {
                    "x86_64": {
                        "setup": {"file": "PDH-Cut-0.2.15-windows-x86_64-setup.exe", "url": "https://example.test/win-setup.exe", "bytes": 123, "sha256": "ABCD"},
                        "msi": {"file": "PDH-Cut-0.2.15-windows-x86_64.msi", "url": "https://example.test/win.msi", "bytes": 456, "sha256": "ef01"}
                    }
                },
                "macos": {
                    "arm64": {"dmg": {"file": "PDH-Cut-0.2.15-macos-arm64.dmg", "url": "https://example.test/mac-arm64.dmg", "bytes": 789, "sha256": "1111"}},
                    "x86_64": {"dmg": {"file": "PDH-Cut-0.2.15-macos-x86_64.dmg", "url": "https://example.test/mac-x64.dmg", "bytes": 790, "sha256": "2222"}}
                },
                "linux": {
                    "x86_64": {
                        "appimage": {"file": "PDH-Cut-0.2.15-x86_64.AppImage", "url": "https://example.test/x64.AppImage", "bytes": 10, "sha256": "3333"},
                        "deb": {"file": "PDH-Cut-0.2.15-linux-x86_64.deb", "url": "https://example.test/x64.deb", "bytes": 11, "sha256": "4444"},
                        "rpm": {"file": "PDH-Cut-0.2.15-linux-x86_64.rpm", "url": "https://example.test/x64.rpm", "bytes": 12, "sha256": "5555"},
                        "pacman": {"file": "PDH-Cut-0.2.15-linux-x86_64.pkg.tar.zst", "url": "https://example.test/x64.pkg.tar.zst", "bytes": 13, "sha256": "6666"}
                    }
                }
            }
        }"#;
        assert_eq!(
            package_from_manifest(full_manifest, "windows", "x86_64", PackageKind::Setup)
                .unwrap()
                .file,
            "PDH-Cut-0.2.15-windows-x86_64-setup.exe"
        );
        assert_eq!(
            package_from_manifest(full_manifest, "windows", "x86_64", PackageKind::Msi)
                .unwrap()
                .file,
            "PDH-Cut-0.2.15-windows-x86_64.msi"
        );
        assert_eq!(
            package_from_manifest(full_manifest, "macos", "x86_64", PackageKind::Dmg)
                .unwrap()
                .file,
            "PDH-Cut-0.2.15-macos-x86_64.dmg"
        );
        assert_eq!(
            package_from_manifest(full_manifest, "linux", "x86_64", PackageKind::Pacman)
                .unwrap()
                .file,
            "PDH-Cut-0.2.15-linux-x86_64.pkg.tar.zst"
        );
    }

    fn spawn_http_once(
        body: Vec<u8>,
        status: &str,
        content_type: &str,
    ) -> (String, std::thread::JoinHandle<()>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("addr");
        let status = status.to_owned();
        let content_type = content_type.to_owned();
        let handle = std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut req_buf = [0u8; 2048];
                let _ = stream.read(&mut req_buf);
                let header = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: {content_type}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(&body);
                let _ = stream.flush();
            }
        });
        (format!("http://127.0.0.1:{}/item", addr.port()), handle)
    }

    fn sha256_hex(bytes: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(bytes);
        let mut out = String::with_capacity(64);
        for byte in digest {
            use std::fmt::Write;
            let _ = write!(out, "{byte:02x}");
        }
        out
    }

    #[test]
    fn loopback_fetch_releases_handles_offline_and_filters_stable() {
        let unused_port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .expect("port")
            .port();
        let offline_err = fetch_releases_from(&format!("http://127.0.0.1:{unused_port}/releases"))
            .expect_err("refused port must fail");
        assert!(!offline_err.is_empty());

        let (url, server) =
            spawn_http_once(RELEASES.as_bytes().to_vec(), "200 OK", "application/json");
        let releases = fetch_releases_from(&url).expect("mock releases");
        server.join().expect("server thread");
        assert_eq!(
            releases.iter().map(|r| r.version).collect::<Vec<_>>(),
            vec![Version::new(0, 2, 6), Version::new(0, 2, 5)]
        );
    }

    #[test]
    fn loopback_download_verifies_sha256_and_rejects_mismatch_or_network_error() {
        let payload = b"PDH-Cut-installer-test-payload".to_vec();
        let good_sha = sha256_hex(&payload).to_uppercase();

        // 1. Matching SHA-256 (case-insensitive) succeeds and cleans .part.
        let temp_ok = tempfile::tempdir().expect("tempdir");
        let (url_ok, server_ok) =
            spawn_http_once(payload.clone(), "200 OK", "application/octet-stream");
        let pkg_ok = Package {
            file: "PDH-Cut-0.2.15-windows-x86_64-setup.exe".to_owned(),
            url: url_ok,
            bytes: payload.len() as u64,
            sha256: good_sha,
        };
        let cancel = AtomicBool::new(false);
        let mut ticks = 0usize;
        let path = download_package(&pkg_ok, temp_ok.path(), &cancel, &mut |_, _| ticks += 1)
            .expect("valid download succeeds");
        server_ok.join().expect("server thread");
        assert!(path.is_file());
        assert!(ticks > 0);
        assert!(
            !temp_ok
                .path()
                .join(format!("{}.part", pkg_ok.file))
                .exists()
        );

        // 2. Wrong SHA-256 fails, deletes .part, and does not write final installer.
        let temp_bad = tempfile::tempdir().expect("tempdir");
        let (url_bad, server_bad) =
            spawn_http_once(payload.clone(), "200 OK", "application/octet-stream");
        let pkg_bad = Package {
            file: "PDH-Cut-0.2.15-windows-x86_64-setup.exe".to_owned(),
            url: url_bad,
            bytes: payload.len() as u64,
            sha256: "0".repeat(64),
        };
        let err = download_package(&pkg_bad, temp_bad.path(), &cancel, &mut |_, _| {})
            .expect_err("wrong checksum must fail");
        server_bad.join().expect("server thread");
        assert!(matches!(err, Halt::Failed(ref msg) if msg.contains("sha256")));
        assert!(!temp_bad.path().join(&pkg_bad.file).exists());
        assert!(
            !temp_bad
                .path()
                .join(format!("{}.part", pkg_bad.file))
                .exists()
        );

        // 3. Unreachable port fails cleanly and leaves no installer file.
        let unused_port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .expect("port")
            .port();
        let temp_net = tempfile::tempdir().expect("tempdir");
        let pkg_net = Package {
            file: "PDH-Cut-0.2.15-windows-x86_64-setup.exe".to_owned(),
            url: format!("http://127.0.0.1:{unused_port}/setup.exe"),
            bytes: 100,
            sha256: sha256_hex(&payload),
        };
        let net_err = download_package(&pkg_net, temp_net.path(), &cancel, &mut |_, _| {})
            .expect_err("network failure must fail");
        assert!(matches!(net_err, Halt::Failed(_)));
        assert!(!temp_net.path().join(&pkg_net.file).exists());
    }
}
