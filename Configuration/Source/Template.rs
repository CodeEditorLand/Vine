//! # Template: Vine's crate-specific lexemes
//!
//! ## What this is
//!
//! The local `V!` lexicon for Vine's notification parameters. A Vine
//! notification arrives with camelCase and legacy snake_case aliases for the
//! same field; these shapes name that alias motion once.
//!
//! ## Why it exists
//!
//! The extension host sends `groupHandle` while older senders sent
//! `group_handle`, and the same pair exists for handles, provider IDs and
//! group IDs. The shared `Factory::T!` lexicon owns the generic extraction
//! shapes; Vine owns the alias-key shapes because no other Element carries
//! that motion.
//!
//! ## What it refuses
//!
//! - A shape whose fold fails: refused at the shape's name span.
//! - Anything outside the declared shapes: `V!` has only these arms.

use FactoryMacro::L;

L! {
	local V

	shape Alias_Text(Value, Primary, Secondary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.and_then(::serde_json::Value::as_str)
			.unwrap_or(#Fallback)
	};

	shape Alias_Owned(Value, Primary, Secondary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.and_then(::serde_json::Value::as_str)
			.unwrap_or(#Fallback)
			.to_string()
	};

	shape Alias_Number(Value, Primary, Secondary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.and_then(::serde_json::Value::as_u64)
			.unwrap_or(#Fallback)
	};

	shape Alias_Handle(Value, Primary, Secondary) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.and_then(::serde_json::Value::as_u64)
			.map(|Each| Each as u32)
	};

	shape Alias_Value(Value, Primary, Secondary) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.cloned()
			.unwrap_or_else(|| ::serde_json::Value::Array(::std::vec::Vec::new()))
	};

	shape Alias_Valued(Value, Primary, Secondary) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.cloned()
			.unwrap_or(::serde_json::Value::Null)
	};

	shape Alias3_Text(Value, Primary, Secondary, Tertiary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.or_else(|| (#Value).get(#Tertiary))
			.and_then(::serde_json::Value::as_str)
			.unwrap_or(#Fallback)
	};

	shape Alias3_Owned(Value, Primary, Secondary, Tertiary, Fallback) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.or_else(|| (#Value).get(#Tertiary))
			.and_then(::serde_json::Value::as_str)
			.unwrap_or(#Fallback)
			.to_string()
	};

	shape Alias3_Handle(Value, Primary, Secondary, Tertiary) = quote {
		(#Value).get(#Primary)
			.or_else(|| (#Value).get(#Secondary))
			.or_else(|| (#Value).get(#Tertiary))
			.and_then(::serde_json::Value::as_u64)
			.map(|Each| Each as u32)
	};

	shape Delivery_NotAdmitted(Value) = quote {
		(#Value).map_err(|Each| Delivery::NotAdmitted(Each.to_string()))
	};

	shape Delivery_Serialization(Value) = quote {
		(#Value).map_err(|Each| Delivery::NotAdmitted(format!(
			"parameter serialization failed: {}",

			Each
		)))
	};

	shape Delivery_Required(Value, Message) = quote {
		(#Value).ok_or_else(|| Delivery::NotAdmitted(::std::string::String::from(#Message)))
	};

	shape RPC_Error(Value, Prefix) = quote {
		(#Value).map_err(|Each| crate::Error::VineError::RPCError(format!("{}: {}", #Prefix, Each)))
	};

	shape RPC_Formatted(Value, Format, Address) = quote {
		(#Value).map_err(|Each| crate::Error::VineError::RPCError(format!(#Format, #Address, Each)))
	};
}

pub(crate) use V;
