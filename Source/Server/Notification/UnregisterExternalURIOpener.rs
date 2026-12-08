//! `external_uri_opener` provider-unregistration atom.

use serde_json::Value;

use crate::{
	Host::VineHost,
	Server::Notification::Support::UnregisterByHandle,
};

/// Handles : `external_uri_opener` provider-unregistration atom..
pub async fn UnregisterExternalURIOpener(Host:&dyn VineHost, Parameter:&Value) {
	UnregisterByHandle::UnregisterByHandle(
		Host,
		Parameter,
		"external_uri_opener",
	);
}
