//! The desktop's own file dialog off Windows, started as an outside program (zenity, kdialog or
//! yad), so the launcher needs no dialog library (Cargo.toml: rfd's Linux backends are not used).
//! When none of them is installed, or the one started fails, the picker buttons open the path box
//! (`path_box.rs`) instead.

use crate::path_box::PathKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// How a dialog ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// A path was picked.
    Picked(PathBuf),
    /// The player closed the dialog without a path.
    Cancelled,
    /// No dialog program could be started, or the one started failed.
    Failed,
}

/// The programs to try, in order, each with its arguments. `desktop` is `XDG_CURRENT_DESKTOP`.
/// KDE's own dialog comes first on KDE, zenity first elsewhere; yad last.
pub fn dialog_commands(kind: PathKind, title: &str, start: Option<&Path>, desktop: &str) -> Vec<(String, Vec<String>)> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    dialog_commands_with_home(kind, title, start, desktop, home.as_deref())
}

/// `dialog_commands` with the home folder passed in (kdialog's start when none is given).
fn dialog_commands_with_home(kind: PathKind, title: &str, start: Option<&Path>, desktop: &str, home: Option<&Path>) -> Vec<(String, Vec<String>)> {
    // Install mod… (FileOrFolder) asks for a file: an archive. Dropping a folder still works.
    let folder = kind == PathKind::Folder;
    // A folder start ends with `/`, so zenity and yad open inside it rather than on its name.
    let start_text = start.map(|s| {
        let text = s.display().to_string();
        if (folder || s.is_dir()) && !text.ends_with('/') {
            format!("{text}/")
        } else {
            text
        }
    });
    let gtk_like = |name: &str, first: &str| {
        let mut args = vec![first.to_string(), format!("--title={title}")];
        if folder {
            args.push("--directory".into());
        }
        if let Some(start) = &start_text {
            args.push(format!("--filename={start}"));
        }
        (name.to_string(), args)
    };
    let zenity = gtk_like("zenity", "--file-selection");
    let yad = gtk_like("yad", "--file");
    let kde_start = start.or(home).map(|p| p.display().to_string()).unwrap_or_else(|| ".".into());
    let kdialog = (
        "kdialog".to_string(),
        vec![
            "--title".into(),
            title.to_string(),
            if folder { "--getexistingdirectory" } else { "--getopenfilename" }.into(),
            kde_start,
        ],
    );
    if desktop.to_ascii_uppercase().contains("KDE") {
        vec![kdialog, zenity, yad]
    } else {
        vec![zenity, kdialog, yad]
    }
}

/// A dialog program's exit code and output as an answer: exit 0 with a first line = that path;
/// exit 1 = cancelled; anything else (an empty answer too) = failed.
pub fn read_answer(status_code: Option<i32>, stdout: &str) -> Answer {
    match status_code {
        Some(0) => {
            let first = stdout.split('\n').next().unwrap_or("");
            let first = first.strip_suffix('\r').unwrap_or(first);
            if first.is_empty() {
                Answer::Failed
            } else {
                Answer::Picked(PathBuf::from(first))
            }
        }
        Some(1) => Answer::Cancelled,
        _ => Answer::Failed,
    }
}

/// Starts the programs in turn until one runs, and waits for its answer. Blocks: call it off the
/// UI thread. A program that is not installed is skipped; when none is, the answer is `Failed`.
pub fn run(commands: &[(String, Vec<String>)]) -> Answer {
    for (program, args) in commands {
        let output = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output();
        match output {
            Ok(output) => return read_answer(output.status.code(), &String::from_utf8_lossy(&output.stdout)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Answer::Failed,
        }
    }
    Answer::Failed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn programs(list: &[(String, Vec<String>)]) -> Vec<&str> {
        list.iter().map(|(p, _)| p.as_str()).collect()
    }

    fn args_of<'a>(list: &'a [(String, Vec<String>)], program: &str) -> &'a [String] {
        &list.iter().find(|(p, _)| p == program).unwrap().1
    }

    #[test]
    fn kde_first_on_kde_zenity_first_elsewhere() {
        let kde = dialog_commands_with_home(PathKind::File, "T", None, "KDE", None);
        assert_eq!(programs(&kde), ["kdialog", "zenity", "yad"]);
        let kde_mixed = dialog_commands_with_home(PathKind::File, "T", None, "ubuntu:KDE", None);
        assert_eq!(programs(&kde_mixed), ["kdialog", "zenity", "yad"]);
        for desktop in ["GNOME", "ubuntu:GNOME", "XFCE", ""] {
            let other = dialog_commands_with_home(PathKind::File, "T", None, desktop, None);
            assert_eq!(programs(&other), ["zenity", "kdialog", "yad"], "{desktop:?}");
        }
    }

    #[test]
    fn file_arguments() {
        let start = Path::new("/no/such/place/game.exe");
        let list = dialog_commands_with_home(PathKind::File, "Game program", Some(start), "GNOME", Some(Path::new("/home/p")));
        assert_eq!(args_of(&list, "zenity"), ["--file-selection", "--title=Game program", "--filename=/no/such/place/game.exe"]);
        assert_eq!(args_of(&list, "yad"), ["--file", "--title=Game program", "--filename=/no/such/place/game.exe"]);
        assert_eq!(args_of(&list, "kdialog"), ["--title", "Game program", "--getopenfilename", "/no/such/place/game.exe"]);
    }

    #[test]
    fn folder_arguments() {
        let start = Path::new("/no/such/place/Fallout New Vegas");
        let list = dialog_commands_with_home(PathKind::Folder, "Game folder", Some(start), "KDE", Some(Path::new("/home/p")));
        assert_eq!(args_of(&list, "zenity"), ["--file-selection", "--title=Game folder", "--directory", "--filename=/no/such/place/Fallout New Vegas/"]);
        assert_eq!(args_of(&list, "yad"), ["--file", "--title=Game folder", "--directory", "--filename=/no/such/place/Fallout New Vegas/"]);
        assert_eq!(args_of(&list, "kdialog"), ["--title", "Game folder", "--getexistingdirectory", "/no/such/place/Fallout New Vegas"]);
    }

    #[test]
    fn file_or_folder_asks_for_a_file_and_no_start_uses_home() {
        let list = dialog_commands_with_home(PathKind::FileOrFolder, "Install a mod", None, "GNOME", Some(Path::new("/home/p")));
        assert_eq!(args_of(&list, "zenity"), ["--file-selection", "--title=Install a mod"]);
        assert_eq!(args_of(&list, "yad"), ["--file", "--title=Install a mod"]);
        assert_eq!(args_of(&list, "kdialog"), ["--title", "Install a mod", "--getopenfilename", "/home/p"]);
    }

    #[test]
    fn answers() {
        assert_eq!(read_answer(Some(0), "/a/b c.7z\n"), Answer::Picked(PathBuf::from("/a/b c.7z")));
        assert_eq!(read_answer(Some(0), "/a/b\n/ignored\n"), Answer::Picked(PathBuf::from("/a/b")));
        // Only the line end goes: spaces at the ends of a name are part of it.
        assert_eq!(read_answer(Some(0), " /a/b \n"), Answer::Picked(PathBuf::from(" /a/b ")));
        assert_eq!(read_answer(Some(1), ""), Answer::Cancelled);
        assert_eq!(read_answer(Some(0), ""), Answer::Failed);
        assert_eq!(read_answer(Some(0), "\n"), Answer::Failed);
        assert_eq!(read_answer(Some(5), "/a/b\n"), Answer::Failed);
        assert_eq!(read_answer(None, ""), Answer::Failed);
    }

    #[test]
    fn nothing_installed_is_a_failure() {
        let list = vec![("nvf-no-such-dialog-program".to_string(), vec![])];
        assert_eq!(run(&list), Answer::Failed);
    }
}
