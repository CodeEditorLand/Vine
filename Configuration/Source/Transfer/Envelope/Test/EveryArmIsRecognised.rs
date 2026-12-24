//! # Vine::Transfer::Envelope::Test::EveryArmIsRecognised: each oneof arm maps to its matching `PayloadKind::Enum`

use super::super::KindOf;

use super::super::PayloadKind;

use super::Support::Notification::Fn as Notification;

use crate::Generated::{
	CancelOperationRequest,
	Envelope,
	GenericRequest,
	GenericResponse,
	envelope::Payload,
};

/// Each oneof arm maps to its matching `PayloadKind::Enum`.
#[test]
fn Fn() {
	assert_eq!(
		KindOf::Fn(&Notification("m", Vec::new())),
		Ok(PayloadKind::Enum::Notification)
	);

	assert_eq!(
		KindOf::Fn(&Envelope {
			channel_id:0,

			payload:Some(Payload::Request(GenericRequest {
				method:"m".into(),

				parameter:Vec::new(),

				request_identifier:1,
			})),
		}),
		Ok(PayloadKind::Enum::Request)
	);

	assert_eq!(
		KindOf::Fn(&Envelope {
			channel_id:0,

			payload:Some(Payload::Response(GenericResponse {
				error:None,

				request_identifier:1,

				result:Vec::new(),
			})),
		}),
		Ok(PayloadKind::Enum::Response)
	);

	assert_eq!(
		KindOf::Fn(&Envelope {
			channel_id:0,

			payload:Some(Payload::Cancel(CancelOperationRequest {
				request_identifier_to_cancel:1,
			})),
		}),
		Ok(PayloadKind::Enum::Cancel)
	);
}
