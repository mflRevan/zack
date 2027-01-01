//! Random tokens and the HTTPS client for the few requests zack makes outside mail protocols.

use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use zack_core::{Error, Result};

/// URL-safe random string from the OS CSPRNG (`bytes` of entropy).
pub fn random_token(bytes: usize) -> Result<String> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).map_err(|e| Error::other(format!("no system randomness: {e}")))?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

/// An HTTPS client with zack's TLS setup (rustls + ring, web PKI roots). `max_redirects` 0
/// for requests that must not be redirected (RFC 8058 one-click unsubscribe).
pub fn http_agent(max_redirects: u32) -> ureq::Agent {
    #[allow(deprecated)] // ring: see zack-imap's TLS note
    let provider = Arc::new(tokio_rustls::rustls::crypto::ring::default_provider());
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::WebPki)
        .unversioned_rustls_crypto_provider(provider)
        .build();
    ureq::Agent::new_with_config(
        ureq::config::Config::builder()
            .tls_config(tls)
            .http_status_as_error(false)
            .max_redirects(max_redirects)
            .timeout_global(Some(Duration::from_secs(20)))
            .build(),
    )
}
