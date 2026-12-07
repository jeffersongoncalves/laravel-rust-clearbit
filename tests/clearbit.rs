use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_clearbit::{Clearbit, ClearbitConfig, ClearbitError, ProspectorSearch};
use serde_json::json;

fn clearbit() -> Clearbit {
    Clearbit::new(ClearbitConfig {
        api_key: "sk_test".into(),
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn calls_each_host() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "name": "Acme" }));
            let clearbit = clearbit();
            assert_eq!(clearbit.company("acme.com").await?["name"], "Acme");
            clearbit.reveal("1.2.3.4").await?;
            clearbit
                .prospector(
                    "acme.com",
                    &ProspectorSearch {
                        role: Some("engineering".into()),
                        ..ProspectorSearch::default()
                    },
                )
                .await?;

            let sent = http.sent();
            assert_eq!(
                sent[0].url(),
                "https://company-stream.clearbit.com/v2/companies/find?domain=acme.com"
            );
            assert_eq!(sent[0].header("authorization"), Some("Basic c2tfdGVzdDo="));
            assert_eq!(
                sent[1].url(),
                "https://reveal.clearbit.com/v1/companies/find?ip=1.2.3.4"
            );
            assert_eq!(
                sent[2].url(),
                "https://prospector.clearbit.com/v1/people/search?domain=acme.com&role=engineering"
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn errors() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(404)
                    .json(json!({ "error": { "type": "unknown_record", "message": "Unknown email address" } })),
            );
            let clearbit = clearbit();
            assert!(matches!(clearbit.person("").await, Err(ClearbitError::InvalidArgument(_))));
            match clearbit.person("x@y.z").await {
                Err(ClearbitError::Api { status, message, .. }) => {
                    assert_eq!((status, message.as_str()), (404, "Unknown email address"));
                }
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
