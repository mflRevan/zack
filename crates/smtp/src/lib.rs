//! SMTP transport: implements [`MailTransport`] with lettre (implicit TLS or STARTTLS).

use lettre::address::Envelope;
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::{Address, AsyncSmtpTransport, AsyncTransport, Tokio1Executor};
use zack_core::config::{Endpoint, Security};
use zack_core::source::{Credential, MailTransport};
use zack_core::{Error, Result};

pub struct SmtpTransport {
    inner: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    pub fn new(ep: &Endpoint, username: &str, credential: &Credential) -> Result<Self> {
        let builder = match ep.security {
            Security::Tls => AsyncSmtpTransport::<Tokio1Executor>::relay(&ep.host),
            Security::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&ep.host),
        }
        .map_err(|e| Error::config(format!("smtp {}: {e}", ep.host)))?;
        let builder = builder.port(ep.port).timeout(Some(std::time::Duration::from_secs(30)));
        let builder = match credential {
            Credential::Password(pw) => builder.credentials(Credentials::new(username.to_string(), pw.clone())),
            Credential::Bearer(token) => builder
                .credentials(Credentials::new(username.to_string(), token.clone()))
                .authentication(vec![Mechanism::Xoauth2]),
        };
        let inner = builder.build();
        Ok(Self { inner })
    }

    /// Check connectivity and credentials without sending anything.
    pub async fn verify(&self) -> Result<()> {
        match self.inner.test_connection().await {
            Ok(true) => Ok(()),
            Ok(false) => Err(Error::network("SMTP server did not accept the connection")),
            Err(e) => Err(map_err(e)),
        }
    }
}

fn map_err(e: lettre::transport::smtp::Error) -> Error {
    if e.is_permanent() && e.status().is_some_and(|c| c.to_string().starts_with("535")) {
        Error::auth(format!("SMTP login rejected: {e}"))
    } else if e.is_permanent() || e.is_transient() {
        Error::protocol(e.to_string())
    } else {
        Error::network(e.to_string())
    }
}

fn addr(s: &str) -> Result<Address> {
    s.parse().map_err(|e| Error::config(format!("invalid address {s:?}: {e}")))
}

impl MailTransport for SmtpTransport {
    async fn send(&self, from: &str, rcpt: &[String], raw: &[u8]) -> Result<()> {
        let to = rcpt.iter().map(|r| addr(r)).collect::<Result<Vec<_>>>()?;
        let env = Envelope::new(Some(addr(from)?), to).map_err(|e| Error::config(e.to_string()))?;
        self.inner.send_raw(&env, raw).await.map(|_| ()).map_err(map_err)
    }
}
