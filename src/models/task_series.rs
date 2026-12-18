use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime};
use serde::{Deserialize, Serialize};

use crate::helpers::recurrence::{End, Frequency, Pattern, Schedule, ScheduleError};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SeriesFrequency {
    Daily,
    Weekly,
    Monthly,
}

/// How a series ends: never, on `ends_on` (inclusive) or after `ends_after` occurrences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SeriesEnd {
    #[default]
    Never,
    On,
    After,
}

/// A Recurrence rule as the task form sends it and the card shows it.
/// Fields that don't apply to `frequency` or `ends` are ignored.
#[laravel::input]
#[derive(Clone, Debug, PartialEq)]
pub struct RecurrenceRule {
    pub frequency: SeriesFrequency,
    pub interval: u32,
    #[serde(default)]
    pub ends: SeriesEnd,
    #[serde(default)]
    pub ends_on: Option<Date>,
    #[serde(default)]
    pub ends_after: Option<u32>,
    /// ISO weekdays, Monday is 1. Weekly only.
    #[serde(default)]
    pub weekdays: Option<Vec<u32>>,
    /// 1 to 5 from the start of the month, or -1 for the last. Monthly only.
    #[serde(default)]
    pub month_ordinal: Option<i32>,
    #[serde(default)]
    pub month_weekday: Option<u32>,
}

impl RecurrenceRule {
    /// Keeps only the fields that apply, so equal rules compare equal. A weekly rule on just
    /// the anchor's weekday is the plain weekly rule.
    pub fn normalized(&self, anchor: DateTime) -> Self {
        let weekly = self.frequency == SeriesFrequency::Weekly;
        let monthly = self.frequency == SeriesFrequency::Monthly;
        let weekdays = self.weekdays.clone().filter(|_| weekly).map(|mut days| {
            days.sort_unstable();
            days
        });
        let anchor_weekday = anchor.date().weekday().to_monday_one_offset().unsigned_abs().into();
        let only_anchor_weekday = weekdays.as_deref() == Some(&[anchor_weekday][..]);
        let has_month_pattern = monthly && self.month_ordinal.is_some() && self.month_weekday.is_some();

        Self {
            frequency: self.frequency,
            interval: self.interval,
            ends: self.ends,
            ends_on: self.ends_on.filter(|_| self.ends == SeriesEnd::On),
            ends_after: self.ends_after.filter(|_| self.ends == SeriesEnd::After),
            weekdays: weekdays.filter(|_| !only_anchor_weekday),
            month_ordinal: self.month_ordinal.filter(|_| has_month_pattern),
            month_weekday: self.month_weekday.filter(|_| has_month_pattern),
        }
    }

    /// The schedule of a normalized rule, or why the rule is invalid.
    pub fn schedule(&self, time_zone: &str, anchor: DateTime) -> Result<Schedule, &'static str> {
        let end = self.end().ok_or("Choose when the repeat ends.")?;
        let schedule = Schedule::new(self.frequency.into(), self.interval, time_zone, anchor, end)
            .and_then(|schedule| schedule.with_pattern(self.pattern()));

        schedule.map_err(|error| match error {
            ScheduleError::InvalidInterval => "Repeat every 1 or more days, weeks or months.",
            ScheduleError::InvalidPattern => "Choose valid weekdays for this repeat.",
            ScheduleError::InvalidLimit => "End after 1 or more occurrences.",
            _ => "This repeat can't be scheduled.",
        })
    }

    fn end(&self) -> Option<End> {
        match self.ends {
            SeriesEnd::Never => Some(End::Never),
            SeriesEnd::On => self.ends_on.map(End::Through),
            SeriesEnd::After => self.ends_after.map(End::After),
        }
    }

    fn pattern(&self) -> Option<Pattern> {
        if let Some(days) = &self.weekdays {
            return Some(Pattern::Weekdays { days: days.clone() });
        }
        let (ordinal, weekday) = (self.month_ordinal?, self.month_weekday?);

        Some(Pattern::MonthlyWeekday { ordinal, weekday })
    }
}

impl From<SeriesFrequency> for Frequency {
    fn from(frequency: SeriesFrequency) -> Self {
        match frequency {
            SeriesFrequency::Daily => Self::Daily,
            SeriesFrequency::Weekly => Self::Weekly,
            SeriesFrequency::Monthly => Self::Monthly,
        }
    }
}

/// All Occurrences created from one Recurrence rule.
#[model(table = "task_series")]
pub struct TaskSeries {
    pub id: u64,
    pub user_id: u64,
    pub frequency: SeriesFrequency,
    pub interval: u32,
    /// The viewer's time zone when the rule was saved; the local time stays the same in it.
    pub time_zone: String,
    /// Intended local date and time, unaffected by month clamping or DST gaps.
    pub anchor: DateTime,
    #[default]
    pub ends: SeriesEnd,
    pub ends_on: Option<Date>,
    pub ends_after: Option<u32>,
    pub weekdays: Option<Json<Vec<u32>>>,
    pub month_ordinal: Option<i32>,
    pub month_weekday: Option<u32>,
    /// Counts created tasks, including the first, but not undone next occurrences.
    #[default]
    pub occurrence_count: u32,
    /// The active occurrence, or the last one once the series ended.
    pub latest_task_id: Option<u64>,
    /// Set when the series was stopped, unlike one that reached the end of its rule.
    pub stopped_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TaskSeries {
    /// Locks the series row until the transaction ends. Lock the series before its tasks.
    pub async fn lock(id: u64) -> laravel::Result<Self> {
        Self::query()
            .filter(Self::id.eq(id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)
    }

    pub fn rule(&self) -> RecurrenceRule {
        RecurrenceRule {
            frequency: self.frequency,
            interval: self.interval,
            ends: self.ends,
            ends_on: self.ends_on,
            ends_after: self.ends_after,
            weekdays: self.weekdays.clone().map(|days| days.0),
            month_ordinal: self.month_ordinal,
            month_weekday: self.month_weekday,
        }
    }

    pub fn schedule(&self) -> Result<Schedule, &'static str> {
        self.rule().schedule(&self.time_zone, self.anchor)
    }

    /// Whether `task_id` is the series' only open occurrence of a series that still repeats.
    pub fn is_active_occurrence(&self, task_id: u64) -> bool {
        self.stopped_at.is_none() && self.latest_task_id == Some(task_id)
    }
}
