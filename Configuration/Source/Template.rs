//! # Vine::Template: Vine's crate-specific `V!` lexemes
//!
//! ## Contract
//!
//! - Declares the `V!` local lexicon shapes: `Alias_Handle`, `Alias_Value`, the
//!   three-way `Alias3_Text`/`Alias3_Owned`/`Alias3_Handle`,
//!   `Delivery_NotAdmitted`/`Delivery_Serialization`/`Delivery_Required`, and
//!   `RPC_Error`/`RPC_Formatted`.
//! - `MUST` keep the generic alias shapes (`Alias_Text`, `Alias_Owned`,
//!   `Alias_Number`, `Alias_Valued`) in the shared `Factory` lexicon; this file
//!   adds only shapes specific to Vine's wire.
//! - Refuses an unknown shape, wrong arity, or malformed pipe: the lexicon
//!   emits `compile_error!` at the macro call site (mechanism: `L!`/`V!`
//!   expansion).
//!
//! ## Limits
//!
//! - Does not define the generic alias shapes or field access primitives; those
//!   come from the shared `Factory` lexicon.
//! - Does not validate JSON field types beyond what each shape casts; missing
//!   or mistyped fields fall back to the shape's `unwrap_or` or `None`.
//! - `Alias_Value` defaults a missing field to an empty JSON array, not null.

L! {
	local V

	// Alias_Text, Alias_Owned, Alias_Number and Alias_Valued are shared from
	// the Factory lexicon; Vine keeps only the shapes specific to its wire
	// (handle casts, the resource-state array fallback, three-way aliases,
	// delivery errors, and RPC error formatting).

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
		(#Value).map_err(|Each| crate::Error::VineError::ErrorVineError::RPCError(format!("{}: {}", #Prefix, Each)))
	};

	shape RPC_Formatted(Value, Format, Address) = quote {
		(#Value).map_err(|Each| crate::Error::VineError::ErrorVineError::RPCError(format!(#Format, #Address, Each)))
	};
}

use Lexeme::L;
