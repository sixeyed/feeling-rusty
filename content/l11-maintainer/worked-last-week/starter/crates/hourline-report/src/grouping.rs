//! The ways entries can be grouped, and the groups they fall into.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use hourline_core::{Date, Entry, Project};

/// How a report groups entries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Grouping {
    /// One group per date.
    Day,
    /// One group per week, Monday to Sunday.
    Week,
    /// One group per calendar month.
    Month,
    /// One group per client, with a project that has no client as a group
    /// of its own.
    Client,
    /// One group per project. The default.
    #[default]
    Project,
    /// One group per tag, and one for entries with no tags. An entry with
    /// two tags counts in both groups.
    Tag,
}

impl Grouping {
    /// Every grouping, in the order the help text lists them.
    pub const ALL: [Grouping; 6] = [
        Grouping::Day,
        Grouping::Week,
        Grouping::Month,
        Grouping::Client,
        Grouping::Project,
        Grouping::Tag,
    ];

    /// The grouping's name, as `--by` takes it: "day", "week" and so on.
    pub fn name(self) -> &'static str {
        match self {
            Grouping::Day => "day",
            Grouping::Week => "week",
            Grouping::Month => "month",
            Grouping::Client => "client",
            Grouping::Project => "project",
            Grouping::Tag => "tag",
        }
    }

    /// The groups `entry` belongs to under this grouping. That is always
    /// one group, except by tag, where it is one per tag.
    pub fn keys(self, entry: &Entry) -> Vec<GroupKey> {
        match self {
            Grouping::Day => vec![GroupKey::Day(entry.date)],
            Grouping::Week => vec![GroupKey::Week(entry.date.week_start())],
            Grouping::Month => vec![GroupKey::Month(entry.date.month_start())],
            Grouping::Client => vec![GroupKey::Client(entry.project.client_or_name().to_string())],
            Grouping::Project => vec![GroupKey::Project(entry.project.clone())],
            Grouping::Tag if entry.tags.is_empty() => vec![GroupKey::Untagged],
            Grouping::Tag => entry
                .tags
                .iter()
                .map(|tag| GroupKey::Tag(tag.name().to_string()))
                .collect(),
        }
    }
}

impl fmt::Display for Grouping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Grouping {
    type Err = GroupingError;

    /// Reads a grouping's name, in any case, with or without an `s` on the
    /// end: `week`, `Weeks`.
    fn from_str(text: &str) -> Result<Grouping, GroupingError> {
        let singular = text
            .strip_suffix('s')
            .or_else(|| text.strip_suffix('S'))
            .unwrap_or(text);
        Grouping::ALL
            .into_iter()
            .find(|grouping| singular.eq_ignore_ascii_case(grouping.name()))
            .ok_or_else(|| GroupingError(text.to_string()))
    }
}

/// A name that isn't one of the groupings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupingError(pub String);

impl fmt::Display for GroupingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = Grouping::ALL
            .iter()
            .map(|grouping| grouping.name())
            .collect();
        write!(
            f,
            "`{}` is not a grouping: use one of {}",
            self.0,
            names.join(", ")
        )
    }
}

impl Error for GroupingError {}

/// The group an entry falls into. Keys order the way a report lists its
/// groups: dates earliest first, names alphabetically, and entries with no
/// tag after every tag.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupKey {
    /// A date.
    Day(Date),
    /// A week, by the Monday it starts on.
    Week(Date),
    /// A month, by its first day.
    Month(Date),
    /// A client, or a project with no client.
    Client(String),
    /// A project.
    Project(Project),
    /// A tag, by its name without the `#`.
    Tag(String),
    /// Entries with no tags at all.
    Untagged,
}

impl GroupKey {
    /// The key in a form for spreadsheets and scripts rather than people:
    /// `2026-11-02` for a day or a week, `2026-11` for a month, the name for
    /// a client, project or tag, and nothing for untagged entries.
    pub fn code(&self) -> String {
        match self {
            GroupKey::Day(date) | GroupKey::Week(date) => date.to_string(),
            GroupKey::Month(date) => format!("{:04}-{:02}", date.year(), date.month()),
            GroupKey::Client(name) | GroupKey::Tag(name) => name.clone(),
            GroupKey::Project(project) => project.to_string(),
            GroupKey::Untagged => String::new(),
        }
    }
}

impl fmt::Display for GroupKey {
    /// Writes the key for people: "Mon 2 Nov 2026", "Week of Mon 2 Nov
    /// 2026", "November 2026", "acme/website", "#review" or "(untagged)".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            GroupKey::Day(date) => date.long().to_string(),
            GroupKey::Week(start) => format!("Week of {}", start.long()),
            GroupKey::Month(date) => format!("{} {}", date.month_name(), date.year()),
            GroupKey::Client(name) => name.clone(),
            GroupKey::Project(project) => project.to_string(),
            GroupKey::Tag(name) => format!("#{name}"),
            GroupKey::Untagged => "(untagged)".to_string(),
        };
        f.pad(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hourline_core::Timesheet;

    fn entries(text: &str) -> Vec<Entry> {
        Timesheet::parse(text).unwrap().entries().to_vec()
    }

    #[test]
    fn reads_grouping_names() {
        assert_eq!("week".parse(), Ok(Grouping::Week));
        assert_eq!("Client".parse(), Ok(Grouping::Client));
        assert_eq!(
            "year".parse::<Grouping>().unwrap_err().to_string(),
            "`year` is not a grouping: use one of day, week, month, client, project, tag"
        );
    }

    #[test]
    fn an_entry_with_two_tags_is_in_two_groups() {
        let entries = entries("2026-11-02\n1h acme/website #review #design\n1h internal\n");
        assert_eq!(
            Grouping::Tag.keys(&entries[0]),
            [
                GroupKey::Tag("review".to_string()),
                GroupKey::Tag("design".to_string())
            ]
        );
        assert_eq!(Grouping::Tag.keys(&entries[1]), [GroupKey::Untagged]);
    }

    #[test]
    fn groups_a_project_with_no_client_by_its_own_name() {
        let entries = entries("2026-11-02\n1h acme/website\n1h internal\n");
        assert_eq!(
            Grouping::Client.keys(&entries[0]),
            [GroupKey::Client("acme".to_string())]
        );
        assert_eq!(
            Grouping::Client.keys(&entries[1]),
            [GroupKey::Client("internal".to_string())]
        );
    }

    #[test]
    fn writes_keys_for_people_and_for_scripts() {
        let date: Date = "2026-11-02".parse().unwrap();
        assert_eq!(GroupKey::Day(date).to_string(), "Mon 2 Nov 2026");
        assert_eq!(
            GroupKey::Month(date.month_start()).to_string(),
            "November 2026"
        );
        assert_eq!(GroupKey::Month(date.month_start()).code(), "2026-11");
        assert_eq!(GroupKey::Tag("review".to_string()).to_string(), "#review");
        assert_eq!(GroupKey::Untagged.code(), "");
    }

    #[test]
    fn reads_plural_names_too() {
        assert_eq!("weeks".parse(), Ok(Grouping::Week));
        assert_eq!("Days".parse(), Ok(Grouping::Day));
        assert_eq!("TAGS".parse(), Ok(Grouping::Tag));
        assert!("s".parse::<Grouping>().is_err());
    }
}
