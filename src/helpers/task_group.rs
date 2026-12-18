use std::collections::BTreeMap;

use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;
use serde::Serialize;

use crate::models::task::Task;

/// A titled section of a task list.
#[derive(Serialize)]
pub struct TaskGroup {
    key: String,
    label: String,
    tasks: Vec<Task>,
}

/// Sections sort in this order, days by date.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Section {
    Overdue,
    Day(Date),
    NoDate,
    Completed,
}

/// Groups task lists by day in the viewer's time zone. Tasks keep their order within a group.
pub struct TaskGroups {
    time_zone: TimeZone,
    today: Date,
}

impl TaskGroups {
    pub fn new(time_zone: TimeZone) -> Self {
        let today = laravel::now().with_time_zone(time_zone.clone()).date();

        Self { time_zone, today }
    }

    /// Overdue, then each due day, then tasks without a due date, then completed tasks.
    pub fn by_due(&self, tasks: Vec<Task>) -> Vec<TaskGroup> {
        let sections = sections(tasks, |task| self.due_section(task));

        sections
            .into_iter()
            .map(|(section, tasks)| self.group(section, tasks))
            .collect()
    }

    /// One group per completion day, latest first.
    pub fn by_completion(&self, tasks: Vec<Task>) -> Vec<TaskGroup> {
        let sections = sections(tasks, |task| self.completion_section(task));

        sections
            .into_iter()
            .rev()
            .map(|(section, tasks)| self.group(section, tasks))
            .collect()
    }

    fn due_section(&self, task: &Task) -> Section {
        if task.completed_at.is_some() {
            return Section::Completed;
        }
        let due_day = task.due_on.or_else(|| task.due_at.map(|due_at| self.day_of(due_at)));

        match due_day {
            None => Section::NoDate,
            Some(day) if day < self.today => Section::Overdue,
            Some(day) => Section::Day(day),
        }
    }

    fn completion_section(&self, task: &Task) -> Section {
        task.completed_at
            .map_or(Section::NoDate, |completed_at| Section::Day(self.day_of(completed_at)))
    }

    fn day_of(&self, timestamp: Timestamp) -> Date {
        timestamp.to_zoned_datetime(self.time_zone.clone()).date()
    }

    fn group(&self, section: Section, tasks: Vec<Task>) -> TaskGroup {
        let (key, label) = match section {
            Section::Overdue => ("overdue".to_owned(), "Overdue".to_owned()),
            Section::Day(day) => (day.to_string(), self.day_label(day)),
            Section::NoDate => ("no-date".to_owned(), "No date".to_owned()),
            Section::Completed => ("completed".to_owned(), "Completed".to_owned()),
        };

        TaskGroup { key, label, tasks }
    }

    /// Like "Today, Thursday 17 December", with the year only when it isn't this one.
    fn day_label(&self, day: Date) -> String {
        let format = if day.year() == self.today.year() {
            "%A %-d %B"
        } else {
            "%A %-d %B %Y"
        };
        let date = day.strftime(format).to_string();

        match self.relative_day(day) {
            Some(relative) => format!("{relative}, {date}"),
            None => date,
        }
    }

    fn relative_day(&self, day: Date) -> Option<&'static str> {
        let days = [
            (self.today.yesterday().ok(), "Yesterday"),
            (Some(self.today), "Today"),
            (self.today.tomorrow().ok(), "Tomorrow"),
        ];

        days.into_iter()
            .find(|(date, _)| *date == Some(day))
            .map(|(_, relative)| relative)
    }
}

fn sections(tasks: Vec<Task>, section_of: impl Fn(&Task) -> Section) -> BTreeMap<Section, Vec<Task>> {
    let mut sections: BTreeMap<Section, Vec<Task>> = BTreeMap::new();
    for task in tasks {
        sections.entry(section_of(&task)).or_default().push(task);
    }

    sections
}
