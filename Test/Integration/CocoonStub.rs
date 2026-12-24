//! # Integration::CocoonStub: `CocoonService` stub echoing request bytes

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

/// `CocoonService` stub echoing request id and parameter bytes.
pub(super) struct CocoonStub {
	pub(super) Calls:Arc<AtomicUsize>,
}

#[path = "CocoonStub/ImplCocoonService.rs"]
mod ImplCocoonService;
