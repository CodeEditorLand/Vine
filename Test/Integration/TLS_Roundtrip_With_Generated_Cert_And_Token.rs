//! # Integration::TLS_Roundtrip_With_Generated_Cert_And_Token: a TLS round-trip with a generated certificate and token succeeds

#[tokio::test]
async fn Fn() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	// rustls has no process-wide default provider when both crypto backends
	// are reachable; install the aws-lc-rs provider once for this test binary.
	let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

	let Certified = rcgen::generate_simple_self_signed(vec![
		"localhost".to_string(),
		"127.0.0.1".to_string(),
	])
	.expect("generate cert");

	let Cert_PEM = Certified.cert.pem();

	let Key_PEM = Certified.signing_key.serialize_pem();

	let Dir = TestSupport::Scratch::Dir::Fn("vine-tls", "certs");

	let Cert_Path =
		TestSupport::Scratch::Write::Fn(&Dir, "cert.pem", &Cert_PEM);

	let Key_Path = TestSupport::Scratch::Write::Fn(&Dir, "key.pem", &Key_PEM);

	let Ca_Path = TestSupport::Scratch::Write::Fn(&Dir, "ca.pem", &Cert_PEM);

	// SAFETY: serialized by ENV_LOCK; this file's TLS test owns these vars.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");

		std::env::set_var(TLSCertEnv, Cert_Path.to_string_lossy().as_ref());

		std::env::set_var(TLSKeyEnv, Key_Path.to_string_lossy().as_ref());

		std::env::set_var(TLSCaEnv, Ca_Path.to_string_lossy().as_ref());
	}

	let Server_TLS =
		ServerTLSFromEnv().expect("server tls config").expect("tls enabled");

	let Client_TLS =
		ClientTLSFromEnv().expect("client tls config").expect("tls enabled");

	let Server_ =
		Serve(Some(Server_TLS), SessionInterceptor::FromSession()).await;

	let mut Mountain = MountainServiceClient::new(
		tonic::transport::Endpoint::from_shared(format!(
			"https://{}",
			Server_.Addr
		))
		.expect("https endpoint")
		.tls_config(Client_TLS)
		.expect("channel tls")
		.connect()
		.await
		.expect("tls connect"),
	);

	let Parameter = b"{\"tls\":true}".to_vec();

	let Reply = Mountain
		.process_cocoon_request(With_Token(GenericRequest {
			request_identifier: 11,

			method: "secure".to_string(),

			parameter: Parameter.clone(),
		}))
		.await
		.expect("tls authorized call")
		.into_inner();

	assert_eq!(Reply.request_identifier, 11);

	assert_eq!(Reply.result, Parameter);

	assert_eq!(
		Mountain
			.process_cocoon_request(GenericRequest::default())
			.await
			.expect_err("tls missing token")
			.code(),
		tonic::Code::Unauthenticated
	);

	let mut Wrong = Request::new(GenericRequest::default());

	Wrong
		.metadata_mut()
		.insert(AuthTokenMetadataKey, "wrong-token".parse().expect("ascii"));

	assert_eq!(
		Mountain
			.process_cocoon_request(Wrong)
			.await
			.expect_err("tls wrong token")
			.code(),
		tonic::Code::Unauthenticated
	);

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);

		std::env::remove_var(TLSCertEnv);

		std::env::remove_var(TLSKeyEnv);

		std::env::remove_var(TLSCaEnv);
	}

	TestSupport::Scratch::Clean::Fn(&Dir);
}

use tonic::Request;
use Vine::{
	Generated::{
		GenericRequest,
		mountain_service_client::MountainServiceClient,
	},
	Security::{
		Env::{
			AuthTokenMetadataKey::Const as AuthTokenMetadataKey,
			EnableTLSEnv::Const as EnableTLSEnv,
			TLSCaEnv::Const as TLSCaEnv,
			TLSCertEnv::Const as TLSCertEnv,
			TLSKeyEnv::Const as TLSKeyEnv,
		},
		TLS::{
			ClientTLSFromEnv::Fn as ClientTLSFromEnv,
			ServerTLSFromEnv::Fn as ServerTLSFromEnv,
		},
	},
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::{
	EnvLock::ENV_LOCK,
	Serve::Fn as Serve,
	With_Token::Fn as With_Token,
};
