//! What the time was spent on.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use crate::error::ErrorKind;
use crate::parse::is_name;

/// What an entry's time was spent on: a project, which may belong to a
/// client.
///
/// A timesheet writes it `client/project`, or just `project` for work that
/// has no client, such as `internal`. Names use letters, digits, `-` and
/// `_`, and are kept in lower case, so `Acme/Website` is `acme/website`.
///
/// ```
/// use hourline_core::Project;
///
/// let project: Project = "acme/website".parse()?;
/// assert_eq!(project.client(), Some("acme"));
/// assert_eq!(project.name(), "website");
/// assert!(project.matches("acme"));
/// assert!(!project.matches("acme/app"));
/// assert_eq!(project, "Acme/Website".parse()?);
/// # Ok::<(), hourline_core::ErrorKind>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Project {
    /// The project as a timesheet writes it, in lower case: `acme/website`,
    /// or `internal`.
    text: String,
    /// Where the `/` is in `text`, when the project has a client.
    slash: Option<usize>,
}

impl Project {
    /// The project `name`, belonging to `client` if there is one. Either may
    /// have capital letters, which are kept in lower case.
    pub fn new(client: Option<&str>, name: &str) -> Result<Project, ErrorKind> {
        let written = match client {
            Some(client) => format!("{client}/{name}"),
            None => name.to_string(),
        };
        let project = Project {
            text: written.to_ascii_lowercase(),
            slash: client.map(str::len),
        };
        if !project.client().map_or(true, is_name) || !is_name(project.name()) {
            return Err(ErrorKind::InvalidProject(written));
        }
        Ok(project)
    }

    /// The client the project belongs to, if it has one.
    pub fn client(&self) -> Option<&str> {
        self.slash.map(|slash| &self.text[..slash])
    }

    /// The project's own name, without its client.
    pub fn name(&self) -> &str {
        match self.slash {
            Some(slash) => &self.text[slash + 1..],
            None => &self.text,
        }
    }

    /// The client, or the project's own name when it has no client. This is
    /// what a report grouped by client groups on, so that `internal` work is
    /// a group of its own rather than lumped together with other work that
    /// has no client.
    pub fn client_or_name(&self) -> &str {
        self.client().unwrap_or(self.name())
    }

    /// Checks that `pattern` is one [`matches`](Project::matches) can match:
    /// a client, a project with no client, or `client/project`. `--project`
    /// refuses anything else rather than keeping nothing. A `/` on the end
    /// is allowed, as [`matches`](Project::matches) allows it.
    pub fn check_pattern(pattern: &str) -> Result<(), ErrorKind> {
        let pattern = pattern.strip_suffix('/').unwrap_or(pattern);
        pattern.parse::<Project>().map(|_| ())
    }

    /// Whether `pattern` names this project, or the client it belongs to:
    /// `acme` matches every project of the client `acme` (and a project
    /// called `acme` with no client), and `acme/website` matches only that
    /// one. Capital letters in `pattern` match their lower-case letters, and
    /// `acme/`, with a `/` on the end as a shell completes it, is `acme`.
    pub fn matches(&self, pattern: &str) -> bool {
        let pattern = pattern.strip_suffix('/').unwrap_or(pattern);
        let pattern = pattern.to_ascii_lowercase();
        if pattern.contains('/') {
            self.text == pattern
        } else {
            self.client_or_name() == pattern
        }
    }

    /// What projects are sorted by: the client or own name, then those with
    /// a client before the one without, then the own name.
    fn sort_key(&self) -> (&str, bool, &str) {
        (self.client_or_name(), self.slash.is_none(), self.name())
    }
}

impl Ord for Project {
    /// Projects order alphabetically by client, or by their own name when
    /// they have none, so `internal` sorts among the clients rather than
    /// before all of them. A client's own projects order by name, and come
    /// before a project with no client that has the client's name.
    fn cmp(&self, other: &Project) -> Ordering {
        self.sort_key().cmp(&other.sort_key())
    }
}

impl PartialOrd for Project {
    fn partial_cmp(&self, other: &Project) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Project {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.text)
    }
}

impl FromStr for Project {
    type Err = ErrorKind;

    /// Reads `client/project` or `project`.
    fn from_str(text: &str) -> Result<Project, ErrorKind> {
        match text.split_once('/') {
            Some((client, name)) => Project::new(Some(client), name),
            None => Project::new(None, text),
        }
        .map_err(|_| ErrorKind::InvalidProject(text.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_forms() {
        let with_client: Project = "acme/website".parse().unwrap();
        assert_eq!(with_client.to_string(), "acme/website");
        let alone: Project = "internal".parse().unwrap();
        assert_eq!((alone.client(), alone.name()), (None, "internal"));
        assert_eq!(alone.client_or_name(), "internal");
    }

    #[test]
    fn reads_capital_letters_in_lower_case() {
        let project: Project = "Acme/Website".parse().unwrap();
        assert_eq!(project.to_string(), "acme/website");
        assert_eq!(project, Project::new(Some("ACME"), "website").unwrap());
        assert!(project.matches("ACME/website"));
    }

    #[test]
    fn refuses_names_with_other_characters() {
        for text in [
            "acme!/website",
            "acme/",
            "/website",
            "acme/web/site",
            "acme website",
            "",
        ] {
            assert_eq!(
                text.parse::<Project>(),
                Err(ErrorKind::InvalidProject(text.to_string())),
                "{text}"
            );
        }
    }

    #[test]
    fn orders_by_client_or_name() {
        let mut projects: Vec<Project> =
            ["internal", "zeta/app", "acme/website", "acme", "acme/app"]
                .iter()
                .map(|text| text.parse().unwrap())
                .collect();
        projects.sort();
        let order: Vec<String> = projects.iter().map(Project::to_string).collect();
        assert_eq!(
            order,
            ["acme/app", "acme/website", "acme", "internal", "zeta/app"]
        );
    }

    #[test]
    fn matches_a_client_or_one_project() {
        let project: Project = "bramble/api".parse().unwrap();
        assert!(project.matches("bramble"));
        assert!(project.matches("bramble/api"));
        assert!(!project.matches("api"));
        assert!(!project.matches("bramble/app"));
    }

    #[test]
    fn reads_a_client_with_a_slash_after_it() {
        let project: Project = "acme/website".parse().unwrap();
        assert!(project.matches("acme/"));
        assert!(!project.matches("bramble/"));
        assert_eq!(Project::check_pattern("acme/"), Ok(()));
        assert!(Project::check_pattern("acme//").is_err());
    }

    #[test]
    fn a_client_matches_only_its_own_projects() {
        let other: Project = "acme-labs/kiosk".parse().unwrap();
        assert!(!other.matches("acme"));
        assert!(other.matches("acme-labs"));
        let alone: Project = "internal".parse().unwrap();
        assert!(!alone.matches("int"));
    }
}
