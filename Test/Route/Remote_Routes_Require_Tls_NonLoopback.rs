//! # Route::Remote_Routes_Require_Tls_NonLoopback: remote routes require TLS

use Vine::Route::{
	Policy::{
		RemotePolicy::Const as Remote_Policy,
		Struct as Policy,
	},
	PolicyResolve::{
		Policy_By_Name::Fn as Policy_By_Name,
		Policy_Of::Fn as Policy_Of,
	},
	Record::Struct as Record,
	TLS::Enum as TLS,
	Transport::Enum as Transport,
};

#[test]
fn Fn() {
	for Name in ["Remote", "R12", "R20", "R28", "R38"] {
		assert_eq!(Policy_By_Name(Name), Some(Remote_Policy), "route {Name}");
	}

	assert_eq!(Remote_Policy.Transport, Transport::Remote);

	assert_eq!(Remote_Policy.TLS, TLS::Required);

	assert!(!Remote_Policy.LoopbackOnly);

	assert!(Remote_Policy.RequireToken);

	assert_eq!(
		Policy_Of(&Record {
			Route:"Custom".to_string(),

			Shell:"Tauri".to_string(),

			Workbench:"RemoteWeb".to_string(),

			ExtensionHost:"ServerNode".to_string(),

			Transport:"ServerWS".to_string(),

			Compile:vec!["Static".to_string()],
		}),
		Remote_Policy
	);
}
