use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct JwtInspection {
    pub header: Value,
    pub payload: Value,
    pub signature_present: bool,
}

/// Decodes a JWT's header and payload 100% locally without transmitting tokens over the network.
pub fn inspect_jwt(token: &str) -> Result<JwtInspection, String> {
    let parts: Vec<&str> = token.trim().split('.').collect();
    if parts.len() != 3 {
        return Err("expected 3 dot-separated JWT segments".into());
    }

    let header_bytes = URL_SAFE_NO_PAD
        .decode(parts[0])
        .map_err(|e| format!("invalid base64url header: {e}"))?;
    let payload_bytes = URL_SAFE_NO_PAD
        .decode(parts[1])
        .map_err(|e| format!("invalid base64url payload: {e}"))?;

    let header: Value =
        serde_json::from_slice(&header_bytes).map_err(|e| format!("invalid header JSON: {e}"))?;
    let payload: Value =
        serde_json::from_slice(&payload_bytes).map_err(|e| format!("invalid payload JSON: {e}"))?;

    Ok(JwtInspection {
        header,
        payload,
        signature_present: !parts[2].is_empty(),
    })
}
