use rmpc_mpd::commands::{Song, Status};

pub struct Ctx {
    pub current_song: Option<Song>,
    pub status: Status,
    pub queue: Vec<Song>,
    pub album_art: Option<Vec<u8>>,
    pub last_written_album_art_song_uri: Option<String>,
}

impl Ctx {
    pub fn new(current_song: Option<Song>, status: Status, queue: Vec<Song>, album_art: Option<Vec<u8>>) -> Self {
        Self { current_song, status, queue, album_art, last_written_album_art_song_uri: None }
    }
}

#[cfg(test)]
mod tests {
    use super::Ctx;
    use rmpc_mpd::commands::{Song, State, Status, Volume};

    #[test]
    fn new_initializes_album_art_uri_cache_as_empty() {
        let current_song = Some(Song::default());
        let status = Status { state: State::Play, volume: Volume::new(77), ..Status::default() };
        let queue = vec![Song::default()];
        let album_art = Some(vec![1, 2, 3]);

        let ctx = Ctx::new(current_song.clone(), status.clone(), queue.clone(), album_art.clone());

        assert_eq!(ctx.current_song, current_song);
        assert_eq!(ctx.status.state, status.state);
        assert_eq!(ctx.status.volume, status.volume);
        assert_eq!(ctx.queue, queue);
        assert_eq!(ctx.album_art, album_art);
        assert_eq!(ctx.last_written_album_art_song_uri, None);
    }
}
