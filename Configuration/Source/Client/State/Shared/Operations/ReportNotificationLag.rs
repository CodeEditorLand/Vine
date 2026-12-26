//! # Client::State::Shared::Operations::ReportNotificationLag: report lag
//!
//! ## Contract
//!
//! - `Fn(<SubscriberIdentity>, <SkippedFrames>)`: logs a warning with the
//!   subscriber label and the skipped-frame count.
//!
//! ## Limits
//!
//! - Only logs; the lost frames are not replayed.

/// Reports a notification subscriber falling behind the broadcast channel.
///
/// `NotificationBroadcast::Const` drops the oldest frames when a subscriber
/// lags (`broadcast::error::RecvError::Lagged`); recv loops call this with the
/// skipped-frame count so the loss is visible instead of silent.
///
/// # Parameters
///
/// * `SubscriberIdentity` - label identifying the lagging subscriber.
/// * `SkippedFrames` - number of frames that were dropped.
pub fn Fn(SubscriberIdentity:&str, SkippedFrames:u64) {

	dev_log!(
		"grpc",

		"warn: [VineClient] notification subscriber '{}' lagged; {} frame(s) \
		 dropped by the broadcast channel",
		SubscriberIdentity,

		SkippedFrames
	);
}

use crate::dev_log;
