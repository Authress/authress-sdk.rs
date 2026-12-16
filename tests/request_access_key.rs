use authress::models::ClientAccessKey;
use authress::{AuthressClient, AuthressSettings};
use mockito::Matcher;
use serde_json::json;

const ACCESS_KEYS_PATH: &str = "/v1/clients/sc_fixture/access-keys";

fn client_for(server: &mockito::ServerGuard) -> AuthressClient {
    AuthressClient::new(&AuthressSettings::new(server.url(), "access_key".to_string()))
}

#[tokio::test]
async fn sends_only_public_key_and_algorithm_as_json() {
    let mut server = mockito::Server::new_async().await;
    let mock = server.mock("POST", ACCESS_KEYS_PATH)
        .match_header("content-type", "application/json")
        .match_body(Matcher::Json(json!({ "publicKey": "MCowBQYDK2VwAyEA", "algorithm": "RS512" })))
        .with_status(201)
        .with_header("content-type", "application/links+json")
        .with_body("{}")
        .create_async().await;

    let mut key = ClientAccessKey::default();
    key.public_key = Some("MCowBQYDK2VwAyEA".to_string());
    key.algorithm = Some("RS512".to_string());
    let result = client_for(&server).service_clients.request_access_key_with_public_key("sc_fixture".to_string(), key).await;

    assert!(result.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn never_sends_read_only_properties() {
    let mut server = mockito::Server::new_async().await;
    let mock = server.mock("POST", ACCESS_KEYS_PATH)
        .match_header("content-type", "application/json")
        .match_body(Matcher::Json(json!({ "publicKey": "MCowBQYDK2VwAyEA" })))
        .with_status(201)
        .with_header("content-type", "application/links+json")
        .with_body("{}")
        .create_async().await;

    let key = ClientAccessKey {
        key_id: Some("abcd".to_string()),
        client_id: Some("sc_fixture".to_string()),
        generation_date: Some("2024-01-15T12:00:00.000Z".to_string()),
        client_secret: Some("secret".to_string()),
        access_key: Some("x".to_string()),
        public_key: Some("MCowBQYDK2VwAyEA".to_string()),
        algorithm: None,
    };
    let result = client_for(&server).service_clients.request_access_key_with_public_key("sc_fixture".to_string(), key).await;

    assert!(result.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn request_access_key_sends_no_body() {
    let mut server = mockito::Server::new_async().await;
    let mock = server.mock("POST", ACCESS_KEYS_PATH)
        .match_body(Matcher::Exact(String::new()))
        .with_status(201)
        .with_header("content-type", "application/links+json")
        .with_body("{}")
        .create_async().await;

    let result = client_for(&server).service_clients.request_access_key("sc_fixture".to_string()).await;

    assert!(result.is_ok());
    mock.assert_async().await;
}

#[tokio::test]
async fn response_exposes_all_seven_properties() {
    let mut server = mockito::Server::new_async().await;
    server.mock("POST", ACCESS_KEYS_PATH)
        .with_status(201)
        .with_header("content-type", "application/links+json")
        .with_body(r#"{"keyId":"abcd","clientId":"sc_fixture","publicKey":"MCowBQYDK2VwAyEA","algorithm":"EdDSA","generationDate":"2024-01-15T12:00:00.000Z","clientSecret":"secret","accessKey":"sc_fixture.abcd.acc_fixture.key"}"#)
        .create_async().await;

    let key = client_for(&server).service_clients.request_access_key("sc_fixture".to_string()).await.unwrap();

    assert_eq!(key.key_id, Some("abcd".to_string()));
    assert_eq!(key.client_id, Some("sc_fixture".to_string()));
    assert_eq!(key.public_key, Some("MCowBQYDK2VwAyEA".to_string()));
    assert_eq!(key.algorithm, Some("EdDSA".to_string()));
    assert_eq!(key.generation_date, Some("2024-01-15T12:00:00.000Z".to_string()));
    assert_eq!(key.client_secret, Some("secret".to_string()));
    assert_eq!(key.access_key, Some("sc_fixture.abcd.acc_fixture.key".to_string()));
}

#[tokio::test]
async fn response_with_only_key_id_deserializes_with_other_properties_absent() {
    let mut server = mockito::Server::new_async().await;
    server.mock("POST", ACCESS_KEYS_PATH)
        .with_status(201)
        .with_header("content-type", "application/links+json")
        .with_body(r#"{"keyId":"abcd"}"#)
        .create_async().await;

    let key = client_for(&server).service_clients.request_access_key("sc_fixture".to_string()).await.unwrap();

    assert_eq!(key, ClientAccessKey { key_id: Some("abcd".to_string()), ..Default::default() });
}
