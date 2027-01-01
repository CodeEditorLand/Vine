//! # Integration::MountainStub::ImplMountainService: tonic service impl

#[tonic::async_trait]
impl MountainService for MountainStub {
	async fn process_cocoon_request(
		&self,

		Request_: Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		let Request_ = Request_.into_inner();

		Ok(Response::new(GenericResponse {
			request_identifier: Request_.request_identifier,

			result: Request_.parameter,

			error: None,
		}))
	}

	async fn send_cocoon_notification(
		&self,

		_Request: Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty {}))
	}

	async fn cancel_operation(
		&self,

		_Request: Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty {}))
	}

	type OpenChannelFromCocoonStream = EnvelopeStream;

	async fn open_channel_from_cocoon(
		&self,

		_Request: Request<Streaming<Envelope>>,
	) -> Result<Response<Self::OpenChannelFromCocoonStream>, Status> {
		Ok(Response::new(Box::pin(futures::stream::empty())))
	}
}

use futures::Stream;
use tonic::{Request, Response, Status, Streaming};
use Vine::Generated::{
	CancelOperationRequest,
	Empty,
	Envelope,
	GenericNotification,
	GenericRequest,
	GenericResponse,
	mountain_service_server::MountainService,
};

use super::{super::EnvelopeStream::EnvelopeStream, MountainStub};
