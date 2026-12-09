//! COSE object signing and verification for the local operator identity.
//!
//! The operator signs with the session's own DID signing key, not the world
//! runtime's key. The verifier resolves the signer runtime's DID document and
//! checks the `#sign` assertion method. COSE wire shapes are shared with
//! `ma-core`, so runtime-hosted entities and operator clients produce the same
//! objects.

use ma_core::DidDocumentResolver as _;
use ma_zscheme::{SchemeVal, VerifiedCose};

/// Sign a Scheme value with the local identity key.
///
/// A `SchemeVal::Bytes` argument is signed as-is; any other CBOR-encodable
/// value is encoded to CBOR first.
pub fn sign(value: &SchemeVal) -> Result<Vec<u8>, String> {
    let (sender_did, signing_key) = crate::transport::connection::get_session_info()?;
    let data = match value {
        SchemeVal::Bytes(bytes) => bytes.clone(),
        other => {
            let cbor = crate::transport::connection::scheme_val_to_cbor(other);
            let mut out = Vec::new();
            ciborium::ser::into_writer(&cbor, &mut out)
                .map_err(|error| format!("sign: CBOR encode: {error}"))?;
            out
        }
    };

    ma_core::cose::sign_as(&signing_key, &sender_did, &data)
        .map_err(|error| format!("sign: {error}"))
}

/// Verify a `COSE_Sign1` object and return its attesting issuer and inner data.
pub async fn verify(signed: &[u8]) -> Result<VerifiedCose, String> {
    let kid = ma_core::cose::peek_signer(signed).map_err(|error| format!("verify: {error}"))?;
    let base_id = ma_core::Did::try_from(kid.as_str())
        .map_err(|error| format!("verify: {error}"))?
        .base_id();

    let verified =
        if let Ok((sender_did, signing_key)) = crate::transport::connection::get_session_info() {
            if base_id == sender_did {
                ma_core::cose::verify_with_key(signed, &signing_key.verifying_key())
                    .map_err(|error| format!("verify: {error}"))?
            } else {
                let document = crate::transport::connection::ipns_resolver()
                    .resolve(&base_id)
                    .await
                    .map_err(|error| format!("verify: {error}"))?;
                ma_core::cose::verify_with_document(signed, &document)
                    .map_err(|error| format!("verify: {error}"))?
            }
        } else {
            let document = crate::transport::connection::ipns_resolver()
                .resolve(&base_id)
                .await
                .map_err(|error| format!("verify: {error}"))?;
            ma_core::cose::verify_with_document(signed, &document)
                .map_err(|error| format!("verify: {error}"))?
        };

    Ok(VerifiedCose {
        issuer: verified.issuer,
        data: verified.data,
    })
}
