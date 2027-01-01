//! # Vine::Transfer::Envelope::Test::EveryArmIsRecognised: each oneof arm maps to its matching `PayloadKind::EnvelopePayloadKind`

/// Each oneof arm maps to its matching `PayloadKind::EnvelopePayloadKind`.
#[test]
fn Fn() {
	assert_eq!(
		KindOf::Fn(&Notification("m", Vec::new())),
		Ok(PayloadKind::EnvelopePayloadKind::Notification)
	);

	assert_eq!(
		KindOf::Fn(&Envelope {
			channel_id: 0,

			payload: Some(Payload::Request(GenericRequest {
				method: "m".into(),

				parameter: Vec::new(),

				request_identifier: 1,
			})),
		}),
		Ok(PayloadKind::EnvelopePayloadKind::Request)
	);

	assert_eq!(
		KindOf::Fn(&Envelope {
			channel_id: 0,

			payload: Some(Payload::Response(GenericResponse {
				error: None,

				request_identifier: 1,

				result: Vec::new(),
			})),
		}),
		Ok(PayloadKind::EnvelopePayloadKind::Response)
	);

	assert_eq!(
		KindOf::Fn(&Envelope {
			channel_id: 0,

			payload: Some(Payload::Cancel(CancelOperationRequest {
				request_identifier_to_cancel: 1,
			})),
		}),
		Ok(PayloadKind::EnvelopePayloadKind::Cancel)
	);
}

use super::{
	super::{KindOf, PayloadKind},
	Support::Notification::Fn as Notification,
};
use crate::Generated::{
	CancelOperationRequest,
	Envelope,
	GenericRequest,
	GenericResponse,
	envelope::Payload,
};
