//! Standing permissions (ADR 0074): the two actions, pushing a branch and
//! opening a pull request, that the user allowed in advance for a repository.
//! They are read from `$TEAMWIRE_HOME/config.toml` on every call and from
//! nowhere else, so no environment variable grants one and a removed line
//! stops at once. Whatever leaves it unclear what the user allowed grants
//! nothing and warns: a wrong "no" costs one question, a wrong "yes" a push.

use std::path::{Path, PathBuf};

use teamwire_core::Platform;
use teamwire_facts::{ReadAt, RepoAt};

use crate::wiring::file_values;

/// Each key of `config.toml` with the action it allows. A key holds a
/// comma-separated list of absolute checkout paths.
const ACTIONS: [(&str, &str); 2] = [
    ("TEAMWIRE_STANDING_PUSH", "push a branch"),
    ("TEAMWIRE_STANDING_PULL_REQUEST", "open a pull request"),
];

/// What the user allowed for the repositories asked about, and what is wrong
/// with the entries that grant nothing.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Standing {
    pub(crate) grants: Vec<Grant>,
    pub(crate) warnings: Vec<String>,
}

/// One repository with the actions allowed in it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Grant {
    /// The path as the user wrote it first.
    pub(crate) path: String,
    /// The members that work in the repository, in the order given.
    pub(crate) members: Vec<String>,
    pub(crate) actions: Vec<&'static str>,
}

/// The grants for `members`, each a role with the folder it works in. Two paths are the same
/// repository when they share one `.git` folder, the fact sheet's rule, so a
/// worktree matches its checkout and another clone does not.
pub(crate) fn standing(
    home: &Path,
    platform: &dyn Platform,
    members: &[(String, PathBuf)],
) -> Standing {
    let mut out = Standing::default();
    let Ok(file) = std::fs::read_to_string(home.join("config.toml")) else {
        return out;
    };
    let mut allowed: Vec<(String, Grant)> = Vec::new();
    for (key, action) in ACTIONS {
        let values: Vec<&str> = file_values(&file, key).collect();
        let list = match values.as_slice() {
            [] => continue,
            [list] => *list,
            // Which line the user means is a guess, an empty one included.
            lines => {
                out.warnings.push(format!(
                    "{key} is on {} lines of config.toml; it allows nothing",
                    lines.len()
                ));
                continue;
            }
        };
        let paths: Vec<&str> = list
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        if paths.is_empty() {
            out.warnings.push(format!(
                "{key} in config.toml names no path; it allows nothing"
            ));
        }
        // Such an item can be the rest of a path that holds a comma, and the
        // part before the comma can be a checkout the user did not mean.
        let loose: Vec<&str> = paths
            .iter()
            .copied()
            .filter(|p| !Path::new(p).is_absolute())
            .collect();
        if !loose.is_empty() {
            out.warnings.push(format!(
                "{key} in config.toml holds an item that is not an absolute path: {}; \
                 the whole key allows nothing",
                loose.join(", ")
            ));
            continue;
        }
        for path in paths {
            let repo = match checkout(platform, Path::new(path)) {
                Ok(repo) => repo,
                Err(why) => {
                    out.warnings.push(format!(
                        "{key} in config.toml: {path} {why}; it allows nothing"
                    ));
                    continue;
                }
            };
            match allowed.iter_mut().find(|(k, _)| *k == repo.key) {
                Some((_, grant)) if grant.actions.contains(&action) => {}
                Some((_, grant)) => grant.actions.push(action),
                None => allowed.push((
                    repo.key,
                    Grant {
                        path: path.to_owned(),
                        members: Vec::new(),
                        actions: vec![action],
                    },
                )),
            }
        }
    }
    if allowed.is_empty() {
        return out;
    }
    for (role, dir) in members {
        let Some(repo) = repo_of(platform, dir) else {
            continue;
        };
        if let Some((_, grant)) = allowed.iter_mut().find(|(k, _)| *k == repo.key) {
            grant.members.push(role.clone());
        }
    }
    out.grants = allowed
        .into_iter()
        .map(|(_, grant)| grant)
        .filter(|grant| !grant.members.is_empty())
        .collect();
    out
}

fn repo_of(platform: &dyn Platform, dir: &Path) -> Option<RepoAt> {
    ReadAt::resolve(platform, Some(dir), None).ok()?.repo
}

/// The checkout whose top folder the absolute `path` is, or why it is none. A folder
/// deeper inside a checkout is refused, because git would answer with the
/// repository around it, which the user did not name.
fn checkout(platform: &dyn Platform, path: &Path) -> Result<RepoAt, String> {
    let real = std::fs::canonicalize(path).map_err(|e| format!("cannot be opened ({e})"))?;
    let repo = repo_of(platform, &real).ok_or("is not a git checkout")?;
    if repo.root != real {
        return Err(format!(
            "is a folder inside the checkout {}",
            repo.root.display()
        ));
    }
    Ok(repo)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const PUSH: &str = "TEAMWIRE_STANDING_PUSH";
    const PULL_REQUEST: &str = "TEAMWIRE_STANDING_PULL_REQUEST";

    /// A state directory and a folder of checkouts, all temporary.
    struct Bed {
        dir: tempfile::TempDir,
    }

    impl Bed {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().unwrap(),
            }
        }

        fn path(&self, name: &str) -> PathBuf {
            self.dir.path().join(name)
        }

        fn text(&self, name: &str) -> String {
            self.path(name).display().to_string()
        }

        fn git(&self, name: &str, args: &[&str]) {
            let cmd = teamwire_core::Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
                .args(args.iter().copied())
                .cwd(self.path(name));
            let out = teamwire_platform::native()
                .run(&cmd, Duration::from_secs(20))
                .unwrap();
            assert!(out.success(), "git {args:?}: {out:?}");
        }

        /// A repository with one commit.
        fn repo(&self, name: &str) -> PathBuf {
            std::fs::create_dir_all(self.path(name)).unwrap();
            self.git(name, &["init", "-q", "-b", "main"]);
            self.git(name, &["commit", "-q", "--allow-empty", "-m", "one"]);
            self.path(name)
        }

        fn config(&self, text: &str) {
            teamwire_platform::native()
                .write_atomic(&self.path("config.toml"), text.as_bytes())
                .unwrap();
        }

        /// The permissions for `members`, each a role with its folder's name.
        fn read(&self, members: &[(&str, &str)]) -> Standing {
            let members: Vec<(String, PathBuf)> = members
                .iter()
                .map(|(role, name)| ((*role).to_owned(), self.path(name)))
                .collect();
            standing(
                self.dir.path(),
                teamwire_platform::native().as_ref(),
                &members,
            )
        }
    }

    fn grant(path: &str, members: &[&str], actions: &[&'static str]) -> Grant {
        Grant {
            path: path.to_owned(),
            members: members.iter().map(|m| (*m).to_owned()).collect(),
            actions: actions.to_vec(),
        }
    }

    #[test]
    fn a_worktree_of_the_named_checkout_matches_and_another_clone_does_not() {
        let bed = Bed::new();
        bed.repo("a");
        bed.git("a", &["worktree", "add", "-q", "../wt", "-b", "work"]);
        bed.git("a", &["clone", "-q", ".", "../b"]);
        bed.config(&format!("{PUSH} = \"{}\"\n", bed.text("a")));

        let got = bed.read(&[("api", "wt"), ("db", "b")]);
        assert_eq!(
            got.grants,
            [grant(&bed.text("a"), &["api"], &["push a branch"])]
        );
        assert_eq!(got.warnings, [""; 0]);
        assert_eq!(bed.read(&[("db", "b")]), Standing::default());

        // The other way round: the user may name a worktree.
        bed.config(&format!("{PUSH} = \"{}\"\n", bed.text("wt")));
        let got = bed.read(&[("web", "a")]);
        assert_eq!(
            got.grants,
            [grant(&bed.text("wt"), &["web"], &["push a branch"])]
        );
    }

    #[test]
    fn both_keys_make_one_grant_per_repository_and_spaces_are_dropped() {
        let bed = Bed::new();
        for name in ["a", "b c", "d"] {
            bed.repo(name);
        }
        let (a, b) = (bed.text("a"), bed.text("b c"));
        bed.config(&format!(
            "{PULL_REQUEST} = \"{a}\"\n{PUSH} = \"  {b} ,, {a}  ,\"\n"
        ));
        let got = bed.read(&[("one", "a"), ("two", "b c"), ("three", "a"), ("four", "d")]);
        assert_eq!(
            got.grants,
            [
                grant(&b, &["two"], &["push a branch"]),
                grant(
                    &a,
                    &["one", "three"],
                    &["push a branch", "open a pull request"]
                ),
            ]
        );
        assert_eq!(got.warnings, [""; 0]);
    }

    /// Checks that `value` for the push key grants nothing in checkout `a`
    /// and gives one warning that names the key and holds `named`.
    fn assert_one_warning(bed: &Bed, value: &str, named: &str) {
        bed.config(&format!("{PUSH} = {value}\n"));
        let got = bed.read(&[("api", "a")]);
        assert_eq!(got.grants, [], "{value}");
        assert_eq!(got.warnings.len(), 1, "{value}: {:?}", got.warnings);
        let warning = got.warnings.first().unwrap();
        assert!(
            warning.contains(PUSH) && warning.contains(named),
            "{value}: {warning}"
        );
    }

    #[test]
    fn an_entry_that_names_no_checkout_grants_nothing_and_warns_once() {
        let bed = Bed::new();
        bed.repo("a");
        std::fs::create_dir_all(bed.path("a/docs")).unwrap();
        std::fs::create_dir_all(bed.path("plain")).unwrap();
        let (gone, docs, plain) = (bed.text("gone"), bed.text("a/docs"), bed.text("plain"));
        assert_one_warning(&bed, "\"a\"", "not an absolute path: a;");
        assert_one_warning(&bed, "\"~/a\"", "not an absolute path: ~/a;");
        assert_one_warning(&bed, &format!("\"{gone}\""), &gone);
        assert_one_warning(&bed, &format!("\"{plain}\""), &plain);
        // A folder inside a checkout would grant more than it names.
        assert_one_warning(&bed, &format!("\"{docs}\""), &docs);
        for empty in ["\"\"", "", "\" , \""] {
            assert_one_warning(&bed, empty, "names no path");
        }
        // A quote that never closes is a mistake, not a grant.
        assert_one_warning(&bed, &format!("\"{}", bed.text("a")), "names no path");
    }

    #[test]
    fn a_key_on_two_lines_grants_nothing_for_its_action_and_warns_once() {
        let bed = Bed::new();
        bed.repo("a");
        bed.repo("b");
        let (a, b) = (bed.text("a"), bed.text("b"));
        for (first, second) in [
            (format!("\"{a},{b}\""), format!("\"{a}\"")),
            (format!("\"{a},{b}\""), "\"\"".to_owned()),
            ("\"\"".to_owned(), format!("\"{a}\"")),
            (format!("\"{a}"), format!("\"{b}\"")),
            (format!("\"{a}\""), format!("\"{a}\"")),
        ] {
            bed.config(&format!(
                "{PUSH} = {first}\n{PULL_REQUEST} = \"{a}\"\n{PUSH} = {second}\n"
            ));
            let got = bed.read(&[("api", "a"), ("web", "b")]);
            // The other key still counts.
            assert_eq!(
                got.grants,
                [grant(&a, &["api"], &["open a pull request"])],
                "{first} then {second}"
            );
            assert_eq!(got.warnings.len(), 1, "{:?}", got.warnings);
            let warning = got.warnings.first().unwrap();
            assert!(
                warning.contains(PUSH) && warning.contains("on 2 lines"),
                "{warning}"
            );
        }
    }

    /// A comma in a folder's name splits the path, and the part before the
    /// comma can be another checkout.
    #[test]
    fn an_item_that_is_not_absolute_makes_its_whole_key_grant_nothing() {
        let bed = Bed::new();
        for name in ["x", "x,y"] {
            bed.repo(name);
        }
        let (x, xy) = (bed.text("x"), bed.text("x,y"));
        for (list, named) in [
            (xy.clone(), "not an absolute path: y;"),
            (format!("{x},~/z,{xy}"), "not an absolute path: ~/z, y;"),
        ] {
            bed.config(&format!("{PUSH} = \"{list}\"\n{PULL_REQUEST} = \"{x}\"\n"));
            let got = bed.read(&[("api", "x"), ("web", "x,y")]);
            // The other key still counts.
            assert_eq!(
                got.grants,
                [grant(&x, &["api"], &["open a pull request"])],
                "{list}"
            );
            assert_eq!(got.warnings.len(), 1, "{:?}", got.warnings);
            let warning = got.warnings.first().unwrap();
            assert!(
                warning.contains(PUSH) && warning.contains(named),
                "{warning}"
            );
        }
    }

    #[test]
    fn an_absolute_path_with_no_checkout_leaves_the_good_ones_and_no_key_gives_nothing() {
        let bed = Bed::new();
        bed.repo("a");
        assert_eq!(bed.read(&[("api", "a")]), Standing::default());
        bed.config(&format!(
            "# {PUSH} = \"{}\"\nOTHER = \"x\"\n",
            bed.text("a")
        ));
        assert_eq!(bed.read(&[("api", "a")]), Standing::default());

        bed.config(&format!(
            "{PUSH} = \"{},{}\"\n",
            bed.text("gone"),
            bed.text("a")
        ));
        let got = bed.read(&[("api", "a"), ("web", "gone")]);
        assert_eq!(
            got.grants,
            [grant(&bed.text("a"), &["api"], &["push a branch"])]
        );
        assert_eq!(got.warnings.len(), 1, "{:?}", got.warnings);
    }
}
