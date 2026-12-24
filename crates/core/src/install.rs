//! What kind of install the app is (ADR-0011), from the instance and where its bundle lies.

use std::fs;
use std::io;
use std::path::Path;

use nightcap_protocol::{Install, Instance, NotSelfManaged};

use crate::CoreError;

/// The file an installer puts beside the bundle to own its updates, wherever that is.
/// Packagers rely on its name (`docs/installing.md`).
const MARKER: &str = ".nightcap-managed";

/// The folders package managers keep apps in: the Nix store, nix-darwin's copies out of it, and
/// MacPorts' `applications_dir`.
const PACKAGE_FOLDERS: [&str; 3] = [
    "/nix/store",
    "/Applications/Nix Apps",
    "/Applications/MacPorts",
];

/// home-manager's folder in each user's home, whose copies out of the Nix store the user can
/// write.
const HOME_MANAGER_FOLDER: &str = "Applications/Home Manager Apps";

/// The install an instance's bundle makes: a release is self-managed unless an installer manages
/// its bundle, and any bundle an installer manages is a managed install, a dev build's too.
pub(crate) fn install_of(instance: Instance, managed: bool) -> Install {
    match (instance, managed) {
        (_, true) => Install::NotSelfManaged(NotSelfManaged::ManagedInstall),
        (Instance::Release, false) => Install::SelfManaged,
        (Instance::Dev, false) => Install::NotSelfManaged(NotSelfManaged::DevBuild),
    }
}

/// Whether an installer manages the bundle at `path`: once symlinks are followed, it lies in a
/// package manager's folder or beside the marker.
pub(crate) fn is_managed(path: &str) -> Result<bool, CoreError> {
    managed_at(Path::new(path)).map_err(|error| {
        tracing::error!("couldn't tell how {path} was installed: {error}");
        CoreError::Bundle {
            failure: error.kind().into(),
            path: path.to_owned(),
        }
    })
}

fn managed_at(bundle: &Path) -> io::Result<bool> {
    let bundle = fs::canonicalize(bundle)?;
    Ok(in_package_folder(&bundle) || bundle.with_file_name(MARKER).try_exists()?)
}

fn in_package_folder(bundle: &Path) -> bool {
    PACKAGE_FOLDERS
        .iter()
        .any(|folder| bundle.starts_with(folder))
        || bundle
            .ancestors()
            .any(|folder| folder.ends_with(HOME_MANAGER_FOLDER))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use nightcap_protocol::IoFailure;
    use tempfile::TempDir;

    use super::*;

    /// A bundle at `path` in a folder of the test's own.
    fn bundle(root: &TempDir, path: &str) -> String {
        let bundle = root.path().join(path);
        fs::create_dir_all(&bundle).unwrap();
        bundle.to_str().unwrap().to_owned()
    }

    #[test]
    fn a_bundle_in_a_package_managers_folder_is_managed() {
        for (path, managed) in [
            (
                "/nix/store/abc-nightcap-1.2.4/Applications/Nightcap.app",
                true,
            ),
            ("/Applications/Nix Apps/Nightcap.app", true),
            ("/Applications/MacPorts/Nightcap.app", true),
            (
                "/Users/me/Applications/Home Manager Apps/Nightcap.app",
                true,
            ),
            ("/Applications/Nightcap.app", false),
            ("/Applications/Nix Apps Backup/Nightcap.app", false),
            ("/Users/me/Applications/Nightcap.app", false),
            ("/Users/me/nix/store/Nightcap.app", false),
            ("/Volumes/Nightcap/Nightcap.app", false),
            (
                "/private/var/folders/x/T/AppTranslocation/1B/d/Nightcap.app",
                false,
            ),
        ] {
            assert_eq!(in_package_folder(Path::new(path)), managed, "{path}");
        }
    }

    #[test]
    fn a_bundle_reached_through_a_symlink_into_a_package_managers_folder_is_managed() {
        let root = TempDir::new().unwrap();
        let packaged = bundle(&root, "Applications/Home Manager Apps/Nightcap.app");
        let link = root.path().join("Nightcap.app");
        symlink(packaged, &link).unwrap();

        assert!(is_managed(link.to_str().unwrap()).unwrap());
    }

    #[test]
    fn a_bundle_beside_the_marker_is_managed_through_a_symlink_too() {
        let root = TempDir::new().unwrap();
        let marked = bundle(&root, "opt/Nightcap.app");
        fs::write(root.path().join("opt/.nightcap-managed"), "").unwrap();
        let link = root.path().join("Nightcap.app");
        symlink(&marked, &link).unwrap();

        assert!(is_managed(&marked).unwrap());
        assert!(is_managed(link.to_str().unwrap()).unwrap());
    }

    #[test]
    fn a_bundle_in_a_folder_the_user_cant_write_isnt_managed_for_that() {
        let root = TempDir::new().unwrap();
        let locked = bundle(&root, "locked/Nightcap.app");
        let folder = root.path().join("locked");
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();

        assert!(!is_managed(&locked).unwrap());

        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn a_bundle_that_isnt_there_is_an_error() {
        let root = TempDir::new().unwrap();
        let path = root.path().join("Nightcap.app");
        let path = path.to_str().unwrap();

        assert!(matches!(
            is_managed(path),
            Err(CoreError::Bundle { failure: IoFailure::NotFound, path: at }) if at == path
        ));
    }
}
