//! # Security::Stub::ImplMountainService: tonic service impl

#[tonic::async_trait]
impl MountainService for Stub {
	async fn process_cocoon_request(
		&self,
		_Request:Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		Ok(Response::new(GenericResponse::default()))
	}

	async fn send_cocoon_notification(
		&self,
		_Request:Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty::default()))
	}

	async fn cancel_operation(
		&self,
		_Request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty::default()))
	}

	type OpenChannelFromCocoonStream = EnvelopeStream;

	async fn open_channel_from_cocoon(
		&self,
		_Request:Request<Streaming<Envelope>>,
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

use super::Stub;
use super::super::EnvelopeStream::EnvelopeStream;
