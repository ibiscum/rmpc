use crate::{
    errors::MpdError,
    from_mpd::{FromMpd, LineHandled},
};

#[derive(Debug, Clone, Copy, strum::Display, Eq, Hash, PartialEq, enum_map::Enum)]
#[strum(serialize_all = "snake_case")]
pub enum IdleEvent {
    Player,   /* the player has been started, stopped or seeked or tags of
               * the currently playing song have changed (e.g.
               * received from stream) */
    Mixer,    // the volume has been changed
    Playlist, // the queue (i.e. the current playlist) has been modified
    Options,  // options like repeat, random, crossfade, replay gain
    Database, // the song database has been modified after update.
    Update,   /* a database update has started or finished. If the database
               * was modified during the update, the database
               * event is also emitted. */
    StoredPlaylist, /* a stored playlist has been modified, renamed,
                     * created or deleted */
    Output,       /* an audio output has been added, removed or modified (e.g.
                   * renamed, enabled or disabled) */
    Partition,    // a partition was added, removed or changed
    Sticker,      // the sticker database has been modified.
    Subscription, // a client has subscribed or unsubscribed to a channel
    Message,      /* a message was received on a channel this client is
                   * subscribed to; this event is only
                   * emitted when the queue is empty */
    Neighbor, // a neighbor was found or lost
    Mount,    // the mount list has changed
}

impl FromMpd for Vec<IdleEvent> {
    fn next_internal(&mut self, key: &str, value: String) -> Result<LineHandled, MpdError> {
        if key != "changed" {
            return Ok(LineHandled::No { value });
        }

        match value.as_str() {
            "mixer" => self.push(IdleEvent::Mixer),
            "player" => self.push(IdleEvent::Player),
            "options" => self.push(IdleEvent::Options),
            "database" => self.push(IdleEvent::Database),
            "update" => self.push(IdleEvent::Update),
            "stored_playlist" => self.push(IdleEvent::StoredPlaylist),
            "playlist" => self.push(IdleEvent::Playlist),
            "output" => self.push(IdleEvent::Output),
            "partition" => self.push(IdleEvent::Partition),
            "sticker" => self.push(IdleEvent::Sticker),
            "subscription" => self.push(IdleEvent::Subscription),
            "message" => self.push(IdleEvent::Message),
            "neighbor" => self.push(IdleEvent::Neighbor),
            "mount" => self.push(IdleEvent::Mount),
            _ => return Ok(LineHandled::No { value }),
        }
        Ok(LineHandled::Yes)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::IdleEvent;
    use crate::from_mpd::{FromMpd, LineHandled};

    #[test]
    fn changed_lines_map_to_all_known_idle_events() {
        let cases = [
            ("mixer", IdleEvent::Mixer),
            ("player", IdleEvent::Player),
            ("options", IdleEvent::Options),
            ("database", IdleEvent::Database),
            ("update", IdleEvent::Update),
            ("stored_playlist", IdleEvent::StoredPlaylist),
            ("playlist", IdleEvent::Playlist),
            ("output", IdleEvent::Output),
            ("partition", IdleEvent::Partition),
            ("sticker", IdleEvent::Sticker),
            ("subscription", IdleEvent::Subscription),
            ("message", IdleEvent::Message),
            ("neighbor", IdleEvent::Neighbor),
            ("mount", IdleEvent::Mount),
        ];

        for (raw, expected) in cases {
            let mut events: Vec<IdleEvent> = Vec::new();
            let handled = events.next_internal("changed", raw.to_string()).unwrap();
            assert!(matches!(handled, LineHandled::Yes));
            assert_eq!(events, vec![expected]);
        }
    }

    #[test]
    fn unknown_changed_value_returns_no_and_does_not_mutate() {
        let mut events = vec![IdleEvent::Player];
        let handled = events.next_internal("changed", "unknown".to_string()).unwrap();
        assert!(matches!(handled, LineHandled::No { value } if value == "unknown"));
        assert_eq!(events, vec![IdleEvent::Player]);
    }

    #[test]
    fn non_changed_key_returns_no_even_for_known_value() {
        let mut events: Vec<IdleEvent> = Vec::new();
        let handled = events.next_internal("event", "player".to_string()).unwrap();
        assert!(matches!(handled, LineHandled::No { value } if value == "player"));
        assert_eq!(events, vec![]);
    }

    #[test]
    fn preserves_order_and_duplicates_for_changed_lines() {
        let mut events: Vec<IdleEvent> = Vec::new();
        events.next_internal("changed", "player".to_string()).unwrap();
        events.next_internal("changed", "database".to_string()).unwrap();
        events.next_internal("changed", "player".to_string()).unwrap();

        assert_eq!(
            events,
            vec![IdleEvent::Player, IdleEvent::Database, IdleEvent::Player]
        );
    }
}
