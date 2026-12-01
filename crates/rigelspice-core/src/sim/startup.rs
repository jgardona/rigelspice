//! The ngspice start-up file that carries a compatibility mode into a run (spec 013,
//! contracts/compatibility-mode.md, "Simulator").
//!
//! ngspice reads one start-up file, the first it finds, and looks beside the netlist before
//! anywhere else (ngspice 47 manual, section 12.6). The adapter therefore writes one into the run
//! folder: the user's own file, which ngspice would otherwise have read, followed by the mode. A
//! mode given on the command line would lose against a mode set in the user's file (research R2).

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::CompatMode;

/// The names of a start-up file, in the order in which ngspice tries them in a folder.
const NAMES: [&str; 2] = [".spiceinit", "spice.rc"];

/// The folders in which ngspice looks for the user's start-up file, after the netlist folder and
/// in this order (research R3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct UserDirs {
    /// `SPICE_USERINIT_DIR`.
    pub(super) userinit: Option<PathBuf>,
    /// The folder ngspice runs in.
    pub(super) working: Option<PathBuf>,
    /// `HOME`.
    pub(super) home: Option<PathBuf>,
    /// `USERPROFILE`.
    pub(super) userprofile: Option<PathBuf>,
}

impl UserDirs {
    /// The folders of a run started now with this working directory.
    pub(super) fn from_env(working_dir_hint: Option<&Path>) -> Self {
        let variable = |name| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        Self {
            userinit: variable("SPICE_USERINIT_DIR"),
            working: working_dir_hint
                .filter(|dir| dir.is_dir())
                .map(Path::to_path_buf)
                .or_else(|| std::env::current_dir().ok()),
            home: variable("HOME"),
            userprofile: variable("USERPROFILE"),
        }
    }
}

/// The start-up file ngspice would read from these folders, if there is one.
pub(super) fn find_user_file(dirs: &UserDirs) -> Option<PathBuf> {
    [&dirs.userinit, &dirs.working, &dirs.home, &dirs.userprofile]
        .into_iter()
        .flatten()
        .flat_map(|dir| NAMES.map(|name| dir.join(name)))
        // Like ngspice, stop at the first path that exists, whatever it is.
        .find(|path| path.exists())
}

/// Writes the start-up file of a run into `run_dir`; nothing for a mode that sets nothing.
///
/// The file holds the bytes of the user's start-up file, when one is found and can be read, and
/// then the command that sets the mode, so that it overrides a mode the user set. On Unix only
/// the owner can read it.
///
/// # Errors
///
/// Returns the error of creating or writing the file.
pub(super) fn write(run_dir: &Path, mode: CompatMode, dirs: &UserDirs) -> io::Result<()> {
    let Some(code) = mode.code() else {
        return Ok(());
    };
    // A file that ngspice could not read either is left out; it does not stop the run.
    let mut content = find_user_file(dirs)
        .and_then(|path| std::fs::read(path).ok())
        .unwrap_or_default();
    // The line break first: the user's last line may lack one.
    content.extend_from_slice(format!("\nset ngbehavior={code}\n").as_bytes());

    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(run_dir.join(NAMES[0]))?.write_all(&content)
}

#[cfg(test)]
mod tests {
    use super::{UserDirs, find_user_file, write};
    use crate::sim::CompatMode;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    /// A fresh folder, removed when dropped.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("rigelspice-startup-{}-{n}", std::process::id()));
            fs::create_dir_all(&path).expect("create a folder");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn file(&self, name: &str, content: &[u8]) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, content).expect("write a file");
            path
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn dirs(folders: &[Folder; 4]) -> UserDirs {
        let [userinit, working, home, userprofile] =
            folders.each_ref().map(|f| Some(f.path().to_path_buf()));
        UserDirs {
            userinit,
            working,
            home,
            userprofile,
        }
    }

    #[test]
    fn the_folders_are_searched_in_the_order_of_ngspice() {
        let folders = [(); 4].map(|()| Folder::new());
        let all = dirs(&folders);
        assert_eq!(find_user_file(&all), None);
        // Each file added lies in an earlier folder than the one before, and so wins.
        for folder in folders.iter().rev() {
            let file = folder.file(".spiceinit", b"*");
            assert_eq!(find_user_file(&all), Some(file));
        }
    }

    #[test]
    fn the_dot_file_comes_first_in_a_folder_and_the_folder_before_the_name() {
        let folders = [(); 4].map(|()| Folder::new());
        let all = dirs(&folders);
        let [_, working, home, _] = &folders;
        let in_home = home.file(".spiceinit", b"*");
        assert_eq!(find_user_file(&all), Some(in_home));
        // Observed with ngspice 47: `spice.rc` in an earlier folder beats `.spiceinit` later.
        let rc = working.file("spice.rc", b"*");
        assert_eq!(find_user_file(&all), Some(rc));
        let dot = working.file(".spiceinit", b"*");
        assert_eq!(find_user_file(&all), Some(dot));
    }

    #[test]
    fn absent_folders_are_skipped() {
        let home = Folder::new();
        let file = home.file("spice.rc", b"*");
        let only_home = UserDirs {
            home: Some(home.path().to_path_buf()),
            ..UserDirs::default()
        };
        assert_eq!(find_user_file(&only_home), Some(file));
        assert_eq!(find_user_file(&UserDirs::default()), None);
    }

    #[test]
    fn a_folder_with_the_name_ends_the_search_and_gives_nothing_to_copy() {
        let folders = [(); 4].map(|()| Folder::new());
        let all = dirs(&folders);
        let [_, working, home, _] = &folders;
        home.file(".spiceinit", b"set ngbehavior=ps\n");
        let blocking = working.path().join(".spiceinit");
        fs::create_dir(&blocking).expect("create a folder");
        assert_eq!(find_user_file(&all), Some(blocking));
        let run = Folder::new();
        write(run.path(), CompatMode::LtNetlist, &all).expect("write");
        assert_eq!(
            fs::read(run.path().join(".spiceinit")).expect("read"),
            b"\nset ngbehavior=lta\n"
        );
    }

    #[test]
    fn nothing_is_written_when_no_mode_is_set() {
        let run = Folder::new();
        write(run.path(), CompatMode::NotSet, &UserDirs::default()).expect("write");
        assert_eq!(fs::read_dir(run.path()).expect("list").count(), 0);
    }

    #[test]
    fn without_a_user_file_only_the_mode_is_written() {
        let run = Folder::new();
        write(run.path(), CompatMode::LtNetlist, &UserDirs::default()).expect("write");
        assert_eq!(
            fs::read(run.path().join(".spiceinit")).expect("read"),
            b"\nset ngbehavior=lta\n"
        );
    }

    #[test]
    fn the_user_file_comes_first_byte_for_byte_and_stays_unchanged() {
        let home = Folder::new();
        // No final line break, and a byte that is not UTF-8.
        let content: &[u8] = b"set ngbehavior=ps\nset marker=\xff";
        let user = home.file(".spiceinit", content);
        let run = Folder::new();
        let only_home = UserDirs {
            home: Some(home.path().to_path_buf()),
            ..UserDirs::default()
        };
        write(run.path(), CompatMode::Spice3, &only_home).expect("write");
        let mut expected = content.to_vec();
        expected.extend_from_slice(b"\nset ngbehavior=s3\n");
        assert_eq!(
            fs::read(run.path().join(".spiceinit")).expect("read"),
            expected
        );
        assert_eq!(fs::read(user).expect("read"), content);
    }

    #[cfg(unix)]
    #[test]
    fn only_the_owner_can_read_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let run = Folder::new();
        write(run.path(), CompatMode::KiCad, &UserDirs::default()).expect("write");
        let mode = fs::metadata(run.path().join(".spiceinit"))
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn a_missing_run_folder_is_an_error() {
        let run = Folder::new();
        let missing = run.path().join("missing");
        assert!(write(&missing, CompatMode::Spectre, &UserDirs::default()).is_err());
    }

    #[test]
    fn the_working_folder_is_the_hint_when_it_is_a_folder() {
        let hint = Folder::new();
        let dirs = UserDirs::from_env(Some(hint.path()));
        assert_eq!(dirs.working.as_deref(), Some(hint.path()));
        let current = std::env::current_dir().ok();
        assert_eq!(UserDirs::from_env(None).working, current);
        let absent = hint.path().join("absent");
        assert_eq!(UserDirs::from_env(Some(&absent)).working, current);
    }
}
