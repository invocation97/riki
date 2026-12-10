use laravel::config::Section;

/// The load balancers and CDNs in front of the app, as addresses or networks (`10.0.0.0/8`), or `*`
/// for whichever proxy calls it. Without them, every request seems to come from the proxy: the audit
/// log records its address, and the login and invitation limits are shared by everyone behind it.
#[derive(Debug, Clone, Section)]
pub struct TrustedProxies {
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub networks: Vec<String>,
}
