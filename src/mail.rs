use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "{inviter} invited you to {team}")]
pub struct TeamInvitation {
    pub inviter: String,
    pub team: String,
    pub url: String,
    pub valid_for_days: i64,
}
