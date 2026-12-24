//! # Integration::Vine_Client_Pool_Roundtrips_Over_Tls

#[tokio::test]
async fn Fn() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

	let Certified = rcgen::generate_simple_self_signed(vec![
		"localhost".to_string(),
		"127.0.0.1".to_string(),
	])
	.expect("generate cert");

	let Cert_Pem = Certified.cert.pem();

	let Key_Pem = Certified.signing_key.serialize_pem();

	let Dir = std::env::temp_dir()
		.join(format!("vine-tls-pool-{}", std::process::id()));

	std::fs::create_dir_all(&Dir).expect("create tls dir");

	let Cert_Path = Dir.join("cert.pem");

	let Key_Path = Dir.join("key.pem");

	let Ca_Path = Dir.join("ca.pem");

	std::fs::write(&Cert_Path, &Cert_Pem).expect("write cert");

	std::fs::write(&Key_Path, &Key_Pem).expect("write key");

	std::fs::write(&Ca_Path, &Cert_Pem).expect("write ca");

	// SAFETY: serialized by ENV_LOCK; this file's TLS tests own these vars.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");

		std::env::set_var(TLSCertEnv, Cert_Path.to_string_lossy().as_ref());

		std::env::set_var(TLSKeyEnv, Key_Path.to_string_lossy().as_ref());

		std::env::set_var(TLSCaEnv, Ca_Path.to_string_lossy().as_ref());
	}

	let Server_ = Serve(
		Some(
			ServerTLSFromEnv()
				.expect("server tls config")
				.expect("tls enabled"),
		),
		SessionInterceptor::FromPolicy(&Remote_Policy),
	)
	.await;

	let Identifier = "integration-tls".to_string();

	ConnectToSideCar::Fn(
		Identifier.clone(),
		format!("https://{}", Server_.Addr),
	)
	.await
	.expect("connect sidecar over tls");

	let Parameters = json!({ "secure": true });

	assert_eq!(
		SendRequest::Fn(&Identifier, "echo".to_string(), Parameters.clone(), 0)
			.await
			.expect("send request over tls"),
		Parameters
	);

	DisconnectFromSideCar::Fn(Identifier.clone()).expect("disconnect");

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);

		std::env::remove_var(TLSCertEnv);

		std::env::remove_var(TLSKeyEnv);

		std::env::remove_var(TLSCaEnv);
	}

	let _ = std::fs::remove_dir_all(&Dir);
}

use serde_json::json;
use Vine::Client::Connection::{ConnectToSideCar, DisconnectFromSideCar};
use Vine::Client::Dispatch::SendRequest;
use Vine::Route::Policy::RemotePolicy::Const as Remote_Policy;
use Vine::Security::Env::{
	EnableTLSEnv::Const as EnableTLSEnv,
	TLSCaEnv::Const as TLSCaEnv,
	TLSCertEnv::Const as TLSCertEnv,
	TLSKeyEnv::Const as TLSKeyEnv,
};
use Vine::Security::TLS::ServerTLSFromEnv::Fn as ServerTLSFromEnv;
use Vine::Server::Security::SessionInterceptor::Struct as SessionInterceptor;

use super::EnvLock::ENV_LOCK;
use super::Serve::Fn as Serve;
