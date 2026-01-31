use near_sdk::json_types::U128;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::serde_json::{self, json};
use near_sdk::{near, AccountId};

use crate::mpc_types::SignatureResponse;
use crate::{
    BasicMetadata, FastTransfer, MetadataPayload, OmniAddress, TransferId, TransferMessage,
    TransferMessagePayload, UtxoFinTransferMsg,
};

#[near(serializers=[json])]
#[derive(Clone, Debug)]
pub enum OmniBridgeEvent {
    InitTransferEvent {
        transfer_message: TransferMessage,
    },
    SignTransferEvent {
        signature: SignatureResponse,
        message_payload: TransferMessagePayload,
    },
    FinTransferEvent {
        transfer_message: TransferMessage,
    },
    FailedFinTransferEvent {
        transfer_message: TransferMessage,
    },
    UpdateFeeEvent {
        transfer_message: TransferMessage,
    },
    LogMetadataEvent {
        signature: SignatureResponse,
        metadata_payload: MetadataPayload,
    },
    ClaimFeeEvent {
        transfer_message: TransferMessage,
    },
    DeployTokenEvent {
        token_id: AccountId,
        token_address: OmniAddress,
        metadata: BasicMetadata,
    },
    BindTokenEvent {
        token_id: AccountId,
        token_address: OmniAddress,
        decimals: u8,
        origin_decimals: u8,
    },
    FastTransferEvent {
        fast_transfer: FastTransfer,
        new_transfer_id: Option<TransferId>,
    },
    UtxoTransferEvent {
        token_id: AccountId,
        amount: U128,
        utxo_transfer_message: UtxoFinTransferMsg,
        new_transfer_id: Option<TransferId>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Nep297Event<T> {
    pub standard: String,
    pub version: String,
    pub event: String,
    pub data: Vec<T>,
}

const NEP297_PREFIX: &str = "EVENT_JSON:";
const NEP297_STANDARD: &str = "omni-bridge";
const NEP297_VERSION: &str = "1.0.0";

impl OmniBridgeEvent {
    pub fn name(&self) -> &'static str {
        match self {
            Self::InitTransferEvent { .. } => "InitTransferEvent",
            Self::SignTransferEvent { .. } => "SignTransferEvent",
            Self::FinTransferEvent { .. } => "FinTransferEvent",
            Self::FailedFinTransferEvent { .. } => "FailedFinTransferEvent",
            Self::UpdateFeeEvent { .. } => "UpdateFeeEvent",
            Self::LogMetadataEvent { .. } => "LogMetadataEvent",
            Self::ClaimFeeEvent { .. } => "ClaimFeeEvent",
            Self::DeployTokenEvent { .. } => "DeployTokenEvent",
            Self::BindTokenEvent { .. } => "BindTokenEvent",
            Self::FastTransferEvent { .. } => "FastTransferEvent",
            Self::UtxoTransferEvent { .. } => "UtxoTransferEvent",
        }
    }

    fn data(&self) -> serde_json::Value {
        match self {
            Self::InitTransferEvent { transfer_message }
            | Self::FinTransferEvent { transfer_message }
            | Self::FailedFinTransferEvent { transfer_message }
            | Self::UpdateFeeEvent { transfer_message }
            | Self::ClaimFeeEvent { transfer_message } => {
                json!({ "transfer_message": transfer_message })
            }
            Self::SignTransferEvent {
                signature,
                message_payload,
            } => json!({
                "signature": signature,
                "message_payload": message_payload,
            }),
            Self::LogMetadataEvent {
                signature,
                metadata_payload,
            } => json!({
                "signature": signature,
                "metadata_payload": metadata_payload,
            }),
            Self::DeployTokenEvent {
                token_id,
                token_address,
                metadata,
            } => json!({
                "token_id": token_id,
                "token_address": token_address,
                "metadata": metadata,
            }),
            Self::BindTokenEvent {
                token_id,
                token_address,
                decimals,
                origin_decimals,
            } => json!({
                "token_id": token_id,
                "token_address": token_address,
                "decimals": decimals,
                "origin_decimals": origin_decimals,
            }),
            Self::FastTransferEvent {
                fast_transfer,
                new_transfer_id,
            } => json!({
                "fast_transfer": fast_transfer,
                "new_transfer_id": new_transfer_id,
            }),
            Self::UtxoTransferEvent {
                token_id,
                amount,
                utxo_transfer_message,
                new_transfer_id,
            } => json!({
                "token_id": token_id,
                "amount": amount,
                "utxo_transfer_message": utxo_transfer_message,
                "new_transfer_id": new_transfer_id,
            }),
        }
    }

    fn to_nep297_event(&self) -> Nep297Event<serde_json::Value> {
        Nep297Event {
            standard: NEP297_STANDARD.to_string(),
            version: NEP297_VERSION.to_string(),
            event: self.name().to_string(),
            data: vec![self.data()],
        }
    }

    pub fn to_log_string(&self) -> String {
        format!(
            "{NEP297_PREFIX}{}",
            serde_json::to_string(&self.to_nep297_event())
                .expect("failed to serialize OmniBridgeEvent")
        )
    }

    pub fn from_log_str(log: &str) -> Option<Self> {
        if let Some(nep_event) = log.strip_prefix(NEP297_PREFIX) {
            let nep_event: Nep297Event<serde_json::Value> = serde_json::from_str(nep_event).ok()?;

            if nep_event.standard != NEP297_STANDARD || nep_event.version != NEP297_VERSION {
                return None;
            }

            let first_data = nep_event.data.first()?;
            let wrapped = json!({ nep_event.event: first_data });

            serde_json::from_value::<Self>(wrapped).ok()
        } else {
            serde_json::from_str::<Self>(log).ok()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::AccountId;
    use std::str::FromStr;

    #[test]
    fn nep297_log_format_roundtrips() {
        let token_id = AccountId::from_str("token.testnet").unwrap();
        let address_id = AccountId::from_str("addr.testnet").unwrap();
        let omni_address = OmniAddress::Near(address_id.clone());

        let event = OmniBridgeEvent::BindTokenEvent {
            token_id: token_id.clone(),
            token_address: omni_address.clone(),
            decimals: 24,
            origin_decimals: 18,
        };

        let log = event.to_log_string();

        assert!(
            log.starts_with(NEP297_PREFIX),
            "expected NEP-297 prefix in log"
        );

        let parsed = OmniBridgeEvent::from_log_str(&log).expect("log should parse");

        let OmniBridgeEvent::BindTokenEvent {
            token_id: parsed_token_id,
            token_address,
            decimals,
            origin_decimals,
        } = parsed
        else {
            panic!("expected BindTokenEvent");
        };

        assert_eq!(token_id, parsed_token_id);
        assert_eq!(omni_address, token_address);
        assert_eq!(decimals, 24);
        assert_eq!(origin_decimals, 18);
    }
}
