/// ClientAccessKey : A client access key configuration. The configuration contains information about the key. On first creation the configuration also contains the raw `clientSecret` and `accessKey` for use with OAuth and the Authress SDKs.



#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClientAccessKey {
    /// The unique ID of the client.
    #[serde(rename = "keyId", skip_serializing_if = "Option::is_none")]
    pub key_id: Option<String>,
    /// The unique ID of the client.
    #[serde(rename = "clientId", skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    #[serde(rename = "generationDate", skip_serializing_if = "Option::is_none")]
    pub generation_date: Option<String>,
    /// The unencoded OAuth client secret used with the OAuth endpoints to request a JWT using the `client_credentials` grant type. Pass the clientId and the clientSecret to the documented /tokens endpoint.
    #[serde(rename = "clientSecret", skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// An encoded access key which contains identifying information for client access token creation. For direct use with the Authress SDKs. This private access key must be saved on first creation as it is discarded afterwards. Authress only saves the corresponding public key to verify the private access key.
    #[serde(rename = "accessKey", skip_serializing_if = "Option::is_none")]
    pub access_key: Option<String>,
    /// Specify a public key on access key creation to bring your own private key. When left blank, Authress will automatically generate a private and public key pair and then return the private key as part of the request. This property holds the DER-encoded SPKI public key as a base64 string.
    #[serde(rename = "publicKey", skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// The signing algorithm of the key. When specifying a `publicKey` this is optional, when it is not specified it is determined from the key: Ed25519 keys are EdDSA and RSA keys are RS512. Keys that Authress generates are always EdDSA.
    #[serde(rename = "algorithm", skip_serializing_if = "Option::is_none")]
    pub algorithm: Option<String>,
}

impl ClientAccessKey {
    /// A client access key configuration. The configuration contains information about the key. On first creation the configuration also contains the raw `clientSecret` and `accessKey` for use with OAuth and the Authress SDKs.
    pub fn new(client_id: String) -> ClientAccessKey {
        ClientAccessKey {
            key_id: None,
            client_id: Some(client_id),
            generation_date: None,
            client_secret: None,
            access_key: None,
            public_key: None,
            algorithm: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_algorithm_and_public_key() {
        let key: ClientAccessKey = serde_json::from_str(r#"{"clientId":"c1","algorithm":"RS512","publicKey":"MIIB"}"#).unwrap();
        assert_eq!(key.algorithm, Some("RS512".to_string()));
        assert_eq!(key.public_key, Some("MIIB".to_string()));
    }

    #[test]
    fn serializes_algorithm_and_public_key_when_set() {
        let mut key = ClientAccessKey::new("c1".to_string());
        key.algorithm = Some("EdDSA".to_string());
        key.public_key = Some("MCow".to_string());
        let json: serde_json::Value = serde_json::to_value(&key).unwrap();
        assert_eq!(json["algorithm"], "EdDSA");
        assert_eq!(json["publicKey"], "MCow");
    }

    #[test]
    fn omits_algorithm_and_public_key_when_unset() {
        let json: serde_json::Value = serde_json::to_value(ClientAccessKey::new("c1".to_string())).unwrap();
        assert!(json.get("algorithm").is_none());
        assert!(json.get("publicKey").is_none());
    }

    #[test]
    fn deserializes_unknown_algorithm_without_validation() {
        let key: ClientAccessKey = serde_json::from_str(r#"{"clientId":"c1","algorithm":"ML-DSA-44"}"#).unwrap();
        assert_eq!(key.algorithm, Some("ML-DSA-44".to_string()));
    }
}


