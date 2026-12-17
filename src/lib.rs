//! Local-First Developer Utilities compiled from Rust to WebAssembly.

pub mod digest;
pub mod json_diff;
pub mod jwt;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn wasm_inspect_jwt(token: &str) -> Result<String, JsValue> {
    let result = jwt::inspect_jwt(token).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string_pretty(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn wasm_sha256_hex(input: &str) -> String {
    digest::sha256_hex(input)
}

#[wasm_bindgen]
pub fn wasm_hmac_sha256_hex(secret: &str, message: &str) -> Result<String, JsValue> {
    digest::hmac_sha256_hex(secret, message).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn wasm_canonicalize_json(raw: &str) -> Result<String, JsValue> {
    json_diff::canonicalize_json(raw).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn wasm_diff_json_keys(left_raw: &str, right_raw: &str) -> Result<String, JsValue> {
    let diff = json_diff::diff_json_keys(left_raw, right_raw).map_err(|e| JsValue::from_str(&e))?;
    serde_json::to_string_pretty(&diff).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::Engine;

    #[test]
    fn jwt_inspector_decodes_valid_segments() {
        let h = URL_SAFE_NO_PAD.encode(r#"{"alg":"HS256","typ":"JWT"}"#);
        let p = URL_SAFE_NO_PAD.encode(r#"{"sub":"nhkhangit","role":"architect"}"#);
        let token = format!("{h}.{p}.sig");

        let inspected = jwt::inspect_jwt(&token).expect("valid jwt");
        assert_eq!(inspected.header["alg"], "HS256");
        assert_eq!(inspected.payload["role"], "architect");
        assert!(inspected.signature_present);
    }

    #[test]
    fn sha256_and_hmac_match_standard_vectors() {
        // Standard NIST SHA-256("abc") test vector
        assert_eq!(
            digest::sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            digest::sha256_hex("geometal"),
            "b97769e7b5405d1e22fa0ef70d42fd543eb2463f27168b3d6373f2af45d8aaf4"
        );
        let mac = digest::hmac_sha256_hex("key", "payload").expect("hmac");
        assert_eq!(mac.len(), 64);
    }

    #[test]
    fn json_canonicalize_and_diff_work_deterministically() {
        let canonical = json_diff::canonicalize_json(r#"{"b":1,"a":2}"#).expect("canonical");
        assert!(canonical.find("\"a\"").unwrap() < canonical.find("\"b\"").unwrap());

        let diff = json_diff::diff_json_keys(r#"{"a":1,"b":2}"#, r#"{"a":9,"c":3}"#).expect("diff");
        assert_eq!(diff.added, vec!["c"]);
        assert_eq!(diff.removed, vec!["b"]);
        assert_eq!(diff.changed, vec!["a"]);
    }
}
