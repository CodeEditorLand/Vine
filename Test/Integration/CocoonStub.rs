//! # Integration::CocoonStub: `CocoonService` stub echoing request bytes

/// `CocoonService` stub echoing request id and parameter bytes.
pub(super) struct CocoonStub {
	pub(super) Calls:Arc<AtomicUsize>,
}

#[path = "CocoonStub/ImplCocoonService.rs"]
mod ImplCocoonService;

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
