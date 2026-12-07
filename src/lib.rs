//! Clearbit API client for Laravel for Rust: person, company and combined enrichment, Reveal
//! (IP to company), Name to Domain and Prospector.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::Value;

/// Package config, read from `CLEARBIT_API_KEY`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClearbitConfig {
    /// Secret key, sent as the basic-auth user.
    pub api_key: String,
}

/// A failed call.
#[derive(Debug)]
pub enum ClearbitError {
    /// An empty argument; nothing was sent.
    InvalidArgument(&'static str),
    /// Clearbit refused the call: its `error.message` (or `error.type`, `message`), the HTTP
    /// status and the whole body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for ClearbitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(message) => f.write_str(message),
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "Clearbit request failed: {error}"),
        }
    }
}

impl std::error::Error for ClearbitError {}

pub type Result<T> = std::result::Result<T, ClearbitError>;

/// Prospector filters; `None` fields aren't sent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProspectorSearch {
    pub role: Option<String>,
    pub seniority: Option<String>,
    pub title: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// Clearbit API client.
#[derive(Debug, Clone, Default)]
pub struct Clearbit {
    config: ClearbitConfig,
}

fn not_empty(value: &str, message: &'static str) -> Result<()> {
    if value.is_empty() {
        Err(ClearbitError::InvalidArgument(message))
    } else {
        Ok(())
    }
}

#[allow(clippy::missing_errors_doc)]
impl Clearbit {
    #[must_use]
    pub fn new(config: ClearbitConfig) -> Self {
        Self { config }
    }

    /// GET `url` (Clearbit serves each API from its own host).
    pub async fn get(&self, url: &str, query: &[(&str, String)]) -> Result<Value> {
        let response = PendingRequest::new()
            .basic_auth(&self.config.api_key, "")
            .accept_json()
            .get(url)
            .query(query.to_vec())
            .send()
            .await
            .map_err(ClearbitError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let status = response.status().as_u16();
            let message = body["error"]["message"]
                .as_str()
                .or_else(|| body["error"]["type"].as_str())
                .or_else(|| body["message"].as_str())
                .map_or_else(
                    || format!("Clearbit API error (HTTP {status})."),
                    str::to_owned,
                );
            return Err(ClearbitError::Api {
                status,
                message,
                body,
            });
        }
        Ok(body)
    }

    pub async fn person(&self, email: &str) -> Result<Value> {
        not_empty(email, "The \"email\" argument must not be empty.")?;
        self.get(
            "https://person-stream.clearbit.com/v2/people/find",
            &[("email", email.to_owned())],
        )
        .await
    }

    pub async fn company(&self, domain: &str) -> Result<Value> {
        not_empty(domain, "The \"domain\" argument must not be empty.")?;
        self.get(
            "https://company-stream.clearbit.com/v2/companies/find",
            &[("domain", domain.to_owned())],
        )
        .await
    }

    /// Person and company in one call.
    pub async fn combined(&self, email: &str) -> Result<Value> {
        not_empty(email, "The \"email\" argument must not be empty.")?;
        self.get(
            "https://person-stream.clearbit.com/v2/combined/find",
            &[("email", email.to_owned())],
        )
        .await
    }

    /// The company behind an IP address.
    pub async fn reveal(&self, ip: &str) -> Result<Value> {
        not_empty(ip, "The \"ip\" argument must not be empty.")?;
        self.get(
            "https://reveal.clearbit.com/v1/companies/find",
            &[("ip", ip.to_owned())],
        )
        .await
    }

    pub async fn name_to_domain(&self, name: &str) -> Result<Value> {
        not_empty(name, "The \"name\" argument must not be empty.")?;
        self.get(
            "https://company.clearbit.com/v1/domains/find",
            &[("name", name.to_owned())],
        )
        .await
    }

    pub async fn prospector(&self, domain: &str, filters: &ProspectorSearch) -> Result<Value> {
        not_empty(domain, "The \"domain\" argument must not be empty.")?;
        let query: Vec<(&str, String)> = [
            ("domain", Some(domain.to_owned())),
            ("role", filters.role.clone()),
            ("seniority", filters.seniority.clone()),
            ("title", filters.title.clone()),
            ("page", filters.page.map(|v| v.to_string())),
            ("page_size", filters.page_size.map(|v| v.to_string())),
        ]
        .into_iter()
        .filter_map(|(k, v)| Some((k, v?)))
        .collect();
        self.get("https://prospector.clearbit.com/v1/people/search", &query)
            .await
    }
}

/// Reads `CLEARBIT_API_KEY` and registers a shared [`Clearbit`] (`Inject<Clearbit>`).
pub struct ClearbitServiceProvider;

impl ServiceProvider for ClearbitServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(ClearbitConfig {
            api_key: env.get("CLEARBIT_API_KEY").unwrap_or_default(),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<ClearbitConfig>().clone();
        app.instance(Clearbit::new(config));
    }
}
