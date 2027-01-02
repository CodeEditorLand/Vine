//! # Integration::Vine_Client_Pool_Roundtrips_With_Token: the Vine client pool round-trips a request and notification with a token

#[tokio::test]
async fn Fn() {
	let Server_ = Serve(None, SessionInterceptor::FromSession()).await;

	let Identifier = "integration-cocoon".to_string();

	ConnectToSideCar::Fn(
		Identifier.clone(),
		format!("http://{}", Server_.Addr),
	)
	.await
	.expect("connect sidecar");

	let Parameters = json!({ "hello": "world" });

	assert_eq!(
		SendRequest::Fn(&Identifier, "echo".to_string(), Parameters.clone(), 0)
			.await
			.expect("send request"),
		Parameters
	);

	SendNotification::Fn(
		Identifier.clone(),
		"note".to_string(),
		json!({ "n": 1 }),
	)
	.await
	.expect("send notification");

	DisconnectFromSideCar::Fn(Identifier.clone()).expect("disconnect");

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;
}

use serde_json::json;
use Vine::{
	Client::{
		Connection::{ConnectToSideCar, DisconnectFromSideCar},
		Dispatch::{SendNotification, SendRequest},
	},
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::Serve::Fn as Serve;
