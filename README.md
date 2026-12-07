![Laravel Rust Clearbit](banners/laravel-rust-clearbit.png)

# Laravel Rust Clearbit

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-clearbit?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-clearbit/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-clearbit/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-clearbit/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-clearbit?style=flat-square)](LICENSE.md)

[Clearbit](https://clearbit.com/) API client for [Laravel for Rust](https://laravel.com/rust): person, company and combined enrichment, Reveal (IP to company), Name to Domain and Prospector.

Rust port of [jeffersongoncalves/laravel-clearbit](https://github.com/jeffersongoncalves/laravel-clearbit). The resource objects are flattened into methods (`clearbit.company(domain)` instead of `company()->find(domain)`).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-clearbit = { git = "https://github.com/jeffersongoncalves/laravel-rust-clearbit" }
```

```rust
providers.add(laravel_rust_clearbit::ClearbitServiceProvider);
```

| Env | Default | |
|---|---|---|
| `CLEARBIT_API_KEY` | empty | Secret key (basic-auth user) |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_clearbit::{Clearbit, ProspectorSearch};

async fn enrich(clearbit: Inject<Clearbit>) -> laravel::Result<()> {
    let ann = clearbit.combined("ann@acme.com").await?;
    let acme = clearbit.company("acme.com").await?;
    let visitor = clearbit.reveal("203.0.113.7").await?;
    let domain = clearbit.name_to_domain("Acme Inc").await?;
    let people = clearbit
        .prospector("acme.com", &ProspectorSearch { role: Some("engineering".into()), ..ProspectorSearch::default() })
        .await?;
    Ok(())
}
```

| Call | Endpoint |
|---|---|
| `person(email)` | `person-stream.clearbit.com/v2/people/find` |
| `company(domain)` | `company-stream.clearbit.com/v2/companies/find` |
| `combined(email)` | `person-stream.clearbit.com/v2/combined/find` |
| `reveal(ip)` | `reveal.clearbit.com/v1/companies/find` |
| `name_to_domain(name)` | `company.clearbit.com/v1/domains/find` |
| `prospector(domain, filters)` | `prospector.clearbit.com/v1/people/search` |

Every call returns the API's JSON as `serde_json::Value`; `get(url, query)` reaches any other endpoint.

## Errors

`Result<Value, ClearbitError>`: `InvalidArgument` (empty argument; nothing was sent), `Api { status, message, body }` with Clearbit's `error.message`, `error.type` or `message`, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
