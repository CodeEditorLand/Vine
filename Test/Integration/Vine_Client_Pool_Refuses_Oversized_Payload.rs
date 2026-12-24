//! # Integration::Vine_Client_Pool_Refuses_Oversized_Payload

use serde_json::json;
use Vine::Client::Connection::{ConnectToSideCar, DisconnectFromSideCar};
use Vine::Client::Dispatch::{SendNotification, SendRequest};
use Vine::Server::Security::SessionInterceptor::Struct as SessionInterceptor;

use super::Serve::Fn as Serve;

#[tokio::test]
async fn Fn() {
	let Server_ = Serve(None, SessionInterceptor::FromSession()).await;

	let Identifier = "integration-oversize".to_string();

	ConnectToSideCar::Fn(
		Identifier.clone(),
		format!("http://{}", Server_.Addr),
	)
	.await
	.expect("connect sidecar");

	let Oversize = json!({
		"blob": "x".repeat(Vine::Client::State::Shared::Limits::Message::Const)
	});

	let Request_Error =
		SendRequest::Fn(&Identifier, "echo".to_string(), Oversize.clone(), 0)
			.await
			.expect_err("oversized request refused");

	assert!(
		matches!(
			Request_Error,
			Vine::Error::VineError::Enum::MessageTooLarge { .. }
		),
		"unexpected request error: {Request_Error}"
	);

	let Notify_Error =
		SendNotification::Fn(Identifier.clone(), "note".to_string(), Oversize)
			.await
			.expect_err("oversized notification refused");

	assert!(
		matches!(
			Notify_Error,
			Vine::Error::VineError::Enum::MessageTooLarge { .. }
		),
		"unexpected notification error: {Notify_Error}"
	);

	DisconnectFromSideCar::Fn(Identifier.clone()).expect("disconnect");

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;
}
