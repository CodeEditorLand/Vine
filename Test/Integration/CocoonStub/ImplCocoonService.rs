//! # Integration::CocoonStub::ImplCocoonService: tonic service impl

#[tonic::async_trait]
impl CocoonService for CocoonStub {
	async fn process_mountain_request(
		&self,

		Request_: Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		self.Calls.fetch_add(1, Ordering::Relaxed);

		let Request_ = Request_.into_inner();

		Ok(Response::new(GenericResponse {
			request_identifier: Request_.request_identifier,

			result: Request_.parameter,

			error: None,
		}))
	}

	async fn send_mountain_notification(
		&self,

		_Request: Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		self.Calls.fetch_add(1, Ordering::Relaxed);

		Ok(Response::new(Empty {}))
	}

	async fn cancel_operation(
		&self,

		_Request: Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty {}))
	}

	type OpenChannelFromMountainStream = EnvelopeStream;

	async fn open_channel_from_mountain(
		&self,

		_Request: Request<Streaming<Envelope>>,
	) -> Result<Response<Self::OpenChannelFromMountainStream>, Status> {
		Ok(Response::new(Box::pin(futures::stream::empty())))
	}
}

use std::sync::atomic::Ordering;

use futures::Stream;
use tonic::{Request, Response, Status, Streaming};
use Vine::Generated::{
	CancelOperationRequest,
	Empty,
	Envelope,
	GenericNotification,
	GenericRequest,
	GenericResponse,
	cocoon_service_server::CocoonService,
};

use super::{super::EnvelopeStream::EnvelopeStream, CocoonStub};
