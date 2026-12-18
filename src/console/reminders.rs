use laravel::schedule::{self, Schedule};

use crate::helpers::reminders::send_due_reminders;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(send_due_reminders)
        .name("send-due-reminders")
        .every_minute();
}
