//! # Vine::Transfer::Envelope::Test::Support::Notification: a notification envelope carrying a method and parameter

use crate::Generated::{
	Envelope,
	GenericNotification,
	envelope::Payload,
};

pub(crate) fn Fn(Method:&str, Parameter:Vec<u8>) -> Envelope {
	Envelope {
		channel_id:0,

		payload:Some(Payload::Notification(GenericNotification {
			method:Method.to_string(),

			parameter:Parameter,
		})),
	}
}
