//! # Integration::RendererStub::ImplRendererService: tonic service impl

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
	renderer_service_server::RendererService as RendererServiceTrait,
};

use super::RendererStub;
use super::super::EnvelopeStream::EnvelopeStream;

#[tonic::async_trait]
impl RendererServiceTrait for RendererStub {
	async fn call(
		&self,
		Request_:Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		self.Calls.fetch_add(1, Ordering::Relaxed);

		let Request_ = Request_.into_inner();

		Ok(Response::new(GenericResponse {
			request_identifier:Request_.request_identifier,

			result:Request_.parameter,

			error:None,
		}))
	}

	async fn notify(
		&self,
		_Request:Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		self.Notifications.fetch_add(1, Ordering::Relaxed);

		Ok(Response::new(Empty {}))
	}

	async fn cancel(
		&self,
		_Request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		self.Cancels.fetch_add(1, Ordering::Relaxed);

		Ok(Response::new(Empty {}))
	}

	type OpenStreamStream = EnvelopeStream;

	async fn open_stream(
		&self,
		Request_:Request<Streaming<Envelope>>,
	) -> Result<Response<Self::OpenStreamStream>, Status> {
		let mut Inbound = Request_.into_inner();

		let Frame = Inbound.message().await?.unwrap_or_default();

		let (RequestIdentifier, ChannelID) = match Frame.payload {
			Some(Vine::Generated::envelope::Payload::Request(Request_)) => {
				(Request_.request_identifier, Frame.channel_id)
			},

			_ => (0, Frame.channel_id),
		};

		let Reply = Envelope {
			channel_id:ChannelID,

			payload:Some(Vine::Generated::envelope::Payload::Response(
				GenericResponse {
					request_identifier:RequestIdentifier,

					result:b"ok".to_vec(),

					error:None,
				},
			)),
		};

		Ok(Response::new(Box::pin(futures::stream::iter(vec![Ok(Reply)]))))
	}

	type WatchStream = EnvelopeStream;

	async fn watch(
		&self,
		Request_:Request<GenericNotification>,
	) -> Result<Response<Self::WatchStream>, Status> {
		let Notification = Request_.into_inner();

		let Reply = Envelope {
			channel_id:7,

			payload:Some(Vine::Generated::envelope::Payload::Notification(
				GenericNotification {
					method:Notification.method,

					parameter:b"{\"event\":true}".to_vec(),
				},
			)),
		};

		Ok(Response::new(Box::pin(futures::stream::iter(vec![Ok(Reply)]))))
	}
}
