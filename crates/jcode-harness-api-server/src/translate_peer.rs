use super::*;

impl BridgeState {
    pub(super) fn peer_user_message_frames(&mut self, event: &Value) -> Vec<ServerFrame> {
        // The daemon excludes the sender. Its peer event has no session id, so
        // never guess which attachment owns it during a switch.
        let (Some(session_id), Some(content)) =
            (self.session_id.as_deref(), event["content"].as_str())
        else {
            return vec![];
        };
        if self.pending_attach_id.is_some() || session_id.is_empty() || content.trim().is_empty() {
            return vec![];
        }
        // Older daemons have no turn_started. Observe completion even if the
        // turn ends before any assistant output arrives.
        if !self.turn_fence.scoped() {
            self.observed_turn_active = true;
            self.activity_version += 1;
        }
        vec![ServerFrame::event(ApiEvent::PeerUserMessage {
            session_id: session_id.into(),
            content: content.into(),
        })]
    }
}
