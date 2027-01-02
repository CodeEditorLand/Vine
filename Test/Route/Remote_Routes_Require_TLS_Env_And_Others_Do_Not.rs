//! # Route::Remote_Routes_Require_TLS_Env_And_Others_Do_Not: TLS env gating

#[test]
fn Fn() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	let Bind: std::net::SocketAddr = "0.0.0.0:50051".parse().unwrap();

	for (Name, Policy) in ROUTES {
		let Is_Remote = Policy.Transport == Transport::Remote;

		if Is_Remote {
			let Error = Require_TLS(Policy).expect_err("remote requires tls");

			assert!(
				format!("{Error}").contains(EnableTLSEnv),
				"{Name}: error names the env: {Error}"
			);

			assert!(
				Assert_Bind(Bind, Name, Policy).is_err(),
				"{Name}: non-loopback bind refused without tls"
			);
		} else {
			assert!(Require_TLS(Policy).is_ok(), "{Name}: tls optional");

			assert!(
				Assert_Bind(Bind, Name, Policy).is_err(),
				"{Name}: non-loopback bind refused"
			);
		}
	}

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");
	}

	for (Name, Policy) in ROUTES {
		assert!(Require_TLS(Policy).is_ok(), "{Name}: tls enabled");

		let Is_Remote = Policy.Transport == Transport::Remote;

		assert_eq!(
			Assert_Bind(Bind, Name, Policy).is_ok(),
			Is_Remote,
			"{Name}: non-loopback bind with tls"
		);
	}

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);
	}
}

use Vine::{
	Route::{
		Security::Guard::{
			Assert_Bind::Fn as Assert_Bind,
			Require_TLS::Fn as Require_TLS,
		},
		Environment::Table::Routes::Const as ROUTES,
		Security::Transport::RouteTransport as Transport,
	},
	Security::Env::EnableTLSEnv::Const as EnableTLSEnv,
};

use super::{Clear_Env::Fn as Clear_Env, EnvLock::ENV_LOCK};
