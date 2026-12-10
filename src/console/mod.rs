mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions::pages;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(empty_trash).daily();
}

async fn empty_trash() -> laravel::Result<()> {
    pages::empty_trash().await?;

    Ok(())
}
