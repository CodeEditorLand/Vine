//! # Vine::Boundary::Inspect::Row_Surfaces: generated RPC row reader
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: generated `Surface` names decoded from the
//!   compact `RPC.rs` handler string pool and packed `HANDLER_SURFACE` column,
//!   sorted.
//!
//! ## Limits
//!
//! - Parses generated `RPC.rs` with `syn`; malformed source or a missing
//!   `STRINGS` pool / `HANDLER_SURFACE` column yields no rows.

/// Generated `Surface` names from `RPC.rs` handler rows, sorted.
pub(in crate::Boundary) fn Fn(Text: &str) -> Vec<String> {
	let Ok(File) = syn::parse_file(Text) else {
		return Vec::new();
	};

	let Strings = Read_Pool(&File);

	let Indices = Read_Column(&File, "HANDLER_SURFACE");

	let mut Out: Vec<String> = Indices
		.into_iter()
		.filter_map(|Index| Strings.get(Index).cloned())
		.collect();

	Out.sort();

	Out
}

/// The strings of one generated `const NAME: &[&'static str] = &[...]` pool.
fn Read_Pool(File: &syn::File) -> Vec<String> {
	let Some(Array) = Const_Array(File, "STRINGS") else {
		return Vec::new();
	};

	Array
		.elems
		.iter()
		.filter_map(|Element| match Element {
			syn::Expr::Lit(Literal) => match &Literal.lit {
				syn::Lit::Str(Value) => Some(Value.value()),

				_ => None,
			},

			_ => None,
		})
		.collect()
}

/// The packed `u16` indices of one generated column.
fn Read_Column(File: &syn::File, Name: &str) -> Vec<usize> {
	let Some(Array) = Const_Array(File, Name) else {
		return Vec::new();
	};

	Array
		.elems
		.iter()
		.filter_map(|Element| match Element {
			syn::Expr::Lit(Literal) => match &Literal.lit {
				syn::Lit::Int(Value) => Value.base10_parse::<usize>().ok(),

				_ => None,
			},

			_ => None,
		})
		.collect()
}

/// One generated `const <Name>: &[T] = &[...]` array.
fn Const_Array<'a>(File: &'a syn::File, Name: &str) -> Option<&'a syn::ExprArray> {
	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != Name {
			continue;
		}

		let syn::Expr::Reference(Reference) = &*Constant.expr else {
			continue;
		};

		let syn::Expr::Array(Array) = &*Reference.expr else {
			continue;
		};

		return Some(Array);
	}

	None
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn ReadsGeneratedSynPoolsAndRefusesMalformedOrMissingColumns() {
		let Valid = [
			"// pub const HANDLER_SURFACE: &[u16] = &[0, 0];",
			"#[doc = \"pub const STRINGS: &[&str] = &[\\\"docFake\\\"];\"]",
			"fn Ignored() {}",
			"const _: &str = r#\"pub const HANDLER_SURFACE: &[u16] = &[0];\"#;",
			"pub const STRINGS: &[&'static str] = &[\"zeta\", \"alpha\"];",
			"pub const HANDLER_SURFACE: &[u16] = &[1, 0, 9];",
		]
		.join("\n");

		assert_eq!(
			Fn(&Valid),
			vec![String::from("alpha"), String::from("zeta")]
		);

		let Missing_Strings = "pub const HANDLER_SURFACE: &[u16] = &[0];\n";

		assert!(Fn(Missing_Strings).is_empty());

		let Missing_Column =
			"pub const STRINGS: &[&'static str] = &[\"alpha\"];\n";

		assert!(Fn(Missing_Column).is_empty());

		assert!(Fn("pub const STRINGS: &[&str] = &[\n").is_empty());
	}
}
