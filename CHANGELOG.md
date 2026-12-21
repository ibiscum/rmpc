# Changelog

All notable changes to this project will be documented in this file.

## [0.13.0-ibiscum.1]

### Added

- Added focused regression coverage for `ui/dirstack` path conversion/display behavior, stack helper
  methods, state navigation/scroll edge cases, and walk traversal edge cases.

### Changed

### Fixed

- Removed duplicate `mime_guess` package entries from `Cargo.lock` that broke all-features test
  resolution with a lockfile parse error.
- `ui/dirstack::Path` no longer defines duplicate `len` and `starts_with` methods after merge
  conflict resolution, restoring successful `rmpc` test compilation.
- `rmpc-shared::Env` now keeps `remove` API signatures consistent across feature sets and treats
  non-UTF8 lookup keys in the `test-impl` backend as not-present; added unix regression coverage.
- `rmpc-shared::paths` now has focused regression coverage for relative XDG fallback behavior,
  empty-`HOME` fallback suppression, and `absolute_env_var_expand_path` non-absolute/tilde paths.
- `rmpc-shared::string_ext` now has focused regression coverage for mixed-string regex escaping
  stability and all-whitespace trailing-trim behavior.
- `rmpc-shared::Version` now classifies empty dot-separated components (for example `.1.2`,
  `1..2`, `1.2.`) as invalid-format errors; added focused regression coverage.
- `rmpc-shared::Version` parsing now accepts SemVer prerelease/build suffixes (for example
  `1.2.3-ibiscum.1` and `1.2.3+build.7`) while still parsing/storing the numeric core version.
- `rmpcd::inhibit::backend::set_backend` now has focused async regression coverage for inhibit/
  uninhibit transitions, no-op behavior when state already matches playback, and failure-state
  preservation when backend calls return errors.
- `rmpcd::inhibit::logind` now uses a small internal state helper for inhibition FD lifecycle and
  has focused regression coverage for default/inhibited/cleared state behavior.
- `rmpcd::inhibit::IdleInhibitor` now has focused regression coverage for disabled no-op behavior
  and backend orchestration outcomes (no backends, successful aggregation, all-backend failures).
- `rmpcd::inhibit::screensaver` now keeps inhibition state until DBus uninhibit succeeds (no
  premature cookie drop on failure) and has focused regression coverage for cookie state lifecycle.
- `rmpcd::AsyncClient` reconnect handling now defers queued non-shutdown messages instead of
  dropping them during reconnect attempts, and replays them after reconnect; added focused
  regression coverage for reconnect-drain behavior and shutdown acknowledgment.
- `rmpcd::Ctx` now has a constructor that consistently initializes
  `last_written_album_art_song_uri` to `None`, and added focused regression coverage for that
  initialization invariant.
- `rmpcd::event_loop` now clears album-art state when the current song transitions to `None`
  (instead of leaving stale art), and has focused regression coverage for song-identity matching
  and `Some`→`None` transition detection.
- MPD address resolution now applies CLI/environment/config precedence independently for address and
  password, so `--password` works even without `--address`; added focused regression coverage for
  CLI-password-only and CLI-address-with-fallback-password scenarios.
- MPD client `clear_playlist` now sends `playlistclear` instead of `rm` (which deletes playlists),
  reconnect now uses the same binary-limit value as initial connect, and added focused regression
  coverage for clear-vs-delete playlist command mapping.
- MPD client reconnect handling now has focused regression coverage for handshake/command flow with
  default binary limit, and added targeted regression coverage for `search(ignore_diacritics)`
  command-list fallback behavior plus `list_stickers_multiple` mixed success/error recovery and
  length guarantees.
- MPD error parsing now classifies unknown numeric ACK error codes consistently (including values
  above `u8`) as unknown-code errors, and `rmpc-mpd::errors` now has direct regression coverage for
  ACK parse success/failure branches, `detail_or_display`, and I/O-error→`MpdError` mapping.
- `rmpc-mpd::filter` docs now consistently reference `CustomQuery`, and added focused regression
  coverage for `NotExact`/`NotRegex`/`CustomQuery`/`with_type` query generation, special-character
  escaping in values, and the empty-filter query contract.
- `rmpc-mpd::from_mpd` now has direct regression coverage for `split_line` delimiter/whitespace
  behavior and `FromMpd::next` key-lowercasing, unknown-key success path, and error propagation;
  also clarified the one-space trimming contract after `:`.
- `rmpc-mpd::mpd_client` now emits `load <playlist>` without forced `0:` range when no position is
  provided, formats positioned `load` ranges without stray spaces, rejects empty
  `stringnormalization enable/disable` feature lists with explicit errors in all builds, and adds
  focused command-builder regression coverage for load formatting, version gates, normalization
  commands, and find/search query command shape.
- `rmpc-mpd::proto_client` now propagates initial binary-read errors instead of swallowing them,
  tightens `OK`/`list_OK` token detection to avoid false-positive `OK*` value classification, and
  preserves non-newline-terminated value lines; added focused regression coverage for these paths
  and for read-buffer reinitialization policy decisions.
- `rmpc-mpd::queue_position` now returns explicit sign-without-number errors for `+`/`-` inputs,
  and adds focused regression coverage for `as_mpd_str` output plus parse failure paths (empty
  input, sign-only, and invalid numbers).
- `rmpc-mpd::single_or_range` now guards against inclusive-end overflow during
  `RangeInclusive`→exclusive conversion and rejects invalid `range(start, end)` inputs where
  `end <= start`; added focused regression coverage for formatting, range conversions, overflow, and
  invalid-range panics.
- `rmpc` config conversion call sites now pass borrowed address strings to
  `rmpc_mpd::address::resolve`, keeping cross-crate signatures consistent and fixing all-features
  test-build type errors in config parsing paths.
- `Dir::remove_all_marked` now removes marked entries in descending-index order so adjacent marked
  rows are no longer skipped during deletion.
- `DirOrSong` directory formatting now renders empty names as `Untitled`, aligning list rendering,
  filtering, and formatted output behavior.
- `DirStack::insert_or_append` now selects the first item when appending into an existing empty
  directory that becomes non-empty, matching `insert` selection behavior.
- `DirState::select` now keeps selection as `None` when content length is explicitly zero.
- Lua HTTP error logging in `rmpcd` now records structured transport/status metadata without logging
  raw reqwest error text, preventing accidental query-string leakage in logs.
- Block image backend truecolor detection is now case-insensitive for `COLORTERM` values, and
  added regression coverage for env-based truecolor checks, tiny-cell rendering, and backend
  create/hide paths.
- Album art facade no longer leaves queued image requests stuck when `ImageMethod::None` is used.
- iTerm2 image backend now has regression coverage for display escape-sequence framing, tmux
  position fallback, invalid-image error propagation, and hide passthrough behavior.
- Kitty image backend now guards against placeholder-grid overflows instead of panicking, and has
  regression coverage for chunk framing, placeholder bounds errors, static-image creation paths,
  and hide sequence emission.
- Image `clear_area` now flushes after restore/reset commands so color and cursor restoration are
  emitted in the same call, with regression coverage for emitted control sequences and zero-sized
  areas.
- Sixel image backend now uses shared helpers for tmux limit/position handling, removes dead
  zero-repeat encoding branch, and has regression coverage for sixel data framing, repeat encoding,
  position fallback, and invalid-image errors.
- Ueberzug image backend now persists refreshed daemon PIDs after spawn/restart, and has regression
  coverage for socket-path and JSON payload formatting contracts.
- Input buffer tests now align assertion messages with actual expected behavior and add focused
  regression coverage for push insertion, grapheme-aware span rendering windows, and helper
  grapheme boundary functions.
- Input key-event mapping now has direct regression coverage for movement/delete shortcuts,
  unmapped keys, and current multi-modifier precedence behavior.
- Input manager now uses explicit buffer replacement in `create_buffer` and has regression coverage
  for mode resets, insert-vs-normal input handling, and buffer wrapper forwarding behavior.
- `Ctx` now has direct regression coverage for sticker-fetch queueing semantics, supported-mode
  gating, and disconnected `query_sync` error handling; also simplifies `StickersSupport`→`bool`
  conversion and fixes a crossbeam comment typo.
- Main-entry helper coverage now includes MPD_HOST credential masking and config hot-reload gating
  helper behavior used by debug/startup paths.
- Build script artifact directory resolution now returns explicit I/O errors instead of panicking
  on missing manifest parent paths, and man/completion generation reuses that shared helper.
- `rmpc-shared` env abstraction now has direct `test-impl` regression coverage for `var`/`var_os`,
  `remove`/`clear`, and lock-scoped mutation behavior.
- `rmpc-shared` path helpers now have direct `test-impl` regression coverage for XDG/home
  resolution, config path selection, canonicalized standard-config-dir checks, and `theme_paths`
  ordering/panic contract.
- `rmpc-shared` path helper docs/comments were clarified for `theme_paths` panic conditions and
  `absolute_env_var_expand_path` return semantics, without behavior changes.
- `rmpc-shared` string extension helpers now have direct regression coverage for regex escaping
  semantics, UTF-8 lossy conversion behavior (valid/invalid/empty input), and in-place trailing
  whitespace trimming (including Unicode whitespace).
- `rmpc-shared::Version` parsing now rejects leftover dot-separated segments (for example
  `1.2.3.4`) and has focused regression coverage for parse strictness/edge cases and display
  roundtrips.
- Menu modal `InputSection` now has direct regression coverage for confirm/selection/mouse/close
  state transitions, and double-click now explicitly returns the non-closing result while still
  entering insert mode.
- Menu modal `ListSection` now handles empty-section up/down navigation as non-handled (allowing
  section switching), applies case-insensitive filter matching for highlight checks, and has direct
  regression coverage for navigation/click/confirm/double-click/preferred-height behavior.
- Menu modal helpers now normalize trimmed custom ratings before writing stickers and reject
  whitespace-only new-playlist names; added focused regression coverage for rating/name input
  normalization helpers.
- Browser widget now resets hidden-column hit-test areas before each render to avoid stale mouse
  regions, aligns preview-child viewport sizing to preview-column height, and has focused
  regression coverage for both behaviors.
- Button widget state handling now clamps selected index to the last valid button, safely handles
  zero-button group renders, and resynchronizes area slots with button count; added focused
  regression coverage for selection wrapping/clamping and render edge cases.
- Button group state now treats `prev()` consistently with zero-button `next()` behavior (no-op),
  exposes read-only `button_count()` access, and adds focused regression coverage for hit-testing
  (`get_button_idx_at`) and zero-button navigation edge cases.
- Header widget now applies base theme text style consistently across left/center/right segments,
  and has focused regression coverage for property template text ordering plus empty-row/tiny-area
  render safety.
- Input widget now aligns border-focus styling with active input-buffer state, removes redundant
  no-op area shrinking, and adds focused regression coverage for placeholder precedence, active
  border styling, and tiny-area render safety.
- Widgets module now has focused regression coverage for shared line-offset alignment math
  (`get_line_offset`) across left/center/right alignment and saturation edge cases.
- Progress bar `use_track_when_empty` now only replaces start/end symbols when progress is truly
  empty, with added regression coverage for that contract plus zero-sized and width-one render edge
  cases.
- Scan-status widget now exposes a read-only `get_str(&self)` API (no unnecessary mutability), and
  has focused regression coverage for idle state, valid spinner symbol output, and bucket-based
  rotation behavior.
- Scrolling-line widget now removes dead render-state accumulation, explicitly documents left-edge
  rendering while scrolling, and adds focused regression coverage for zero-sized areas, non-scrolling
  alignment, progress-driven scrolling, and separator wrapping.
- Tabs widget now keeps rendered area slots synchronized when titles are replaced, aligns tab start
  offsets to the block inner area, and reliably clears stale trailing tab hit-areas when width is
  exhausted; added focused regression coverage for these render/layout contracts.
- Virtualized table widget now avoids temporary in-viewport selection aliasing when the persisted
  selected index is outside the rendered offset window, and has focused regression coverage for
  slice virtualization plus offset/selection restoration contracts.
- Volume widget now uses shared/clamped meter quantization for both string and render paths,
  handles out-of-range values without slicing panics, and adds focused regression coverage for
  boundary rendering and zero-sized area safety.
- Browser pane mouse handling now applies double-click selection to the clicked current-row item
  before opening, avoids preview-click fallback selection to index 0 for out-of-range rows, and
  adds focused regression coverage for preview row index bounds handling.
- Dir-or-song sorting tests now correctly exercise reversed modified-time ordering in the
  non-grouped path, and adds focused regression coverage for lsinfo-to-browser conversion across
  playlist visibility modes plus constructor/accessor invariants.
- UI module now logs parse failures consistently for global command execution paths, and adds
  focused regression coverage for tab cycling helpers and level color/style mappings.
- Song-ext ellipsizing now respects the configured ellipsis symbol in narrow-width fallback and
  handles zero-width truncation deterministically; added focused regression coverage for timestamp
  formatting precision and ellipsize edge cases.
- Tab-screen resize bookkeeping now keeps per-pane areas (not full-tab area) for post-resize
  focus/navigation decisions, and adds focused regression coverage for pane adjacency/closest
  selection filtering.
- Bumped `rmpc-mpd` crate version to `0.0.2-ibiscum.1` and aligned workspace dependency metadata
  so `rmpc` continues compiling against the updated local crate version.
- `rmpc-mpd` current-song parsing now rejects non-finite/negative duration values without panic,
  and adds focused regression coverage for core field parsing, repeated metadata accumulation,
  ignored deprecated `time`, and malformed input error handling.
- `rmpc-mpd` decoder parsing now keeps suffix/mime lists deterministically sorted for all decoders
  (including the last parsed plugin) and adds focused regression coverage for multi-plugin parsing,
  pre-plugin error handling, and unknown-key passthrough behavior.
- `rmpc-mpd` idle-event parsing now validates the expected `changed` key before accepting events,
  and adds focused regression coverage for full token mapping, unknown-token passthrough, and
  duplicate/order preservation.
- Documentation now explicitly notes that the VU meter requires the external `cava` binary to be
  installed on the host OS.
- Added dedicated Cava setup guide at `docs/cava_config.md` covering installation, pane setup,
  configuration fields, and troubleshooting for displaying the VU meter.
- Fixed Cava guide links to use repository-relative paths and removed an accidentally created empty
  nested `tabs.rs` path artifact.
- Expanded Cava guide with a concrete remote-host FIFO setup: MPD `audio_output` snippet, remote
  rmpc config path locations, FIFO `cava` input example, and `Pane(Cava)` tab example.
- Added `docs/rmpc-options.md`, a man-page-style command-line reference covering global options
  and command/subcommand option usage.

## [0.12.0] - 2026-12-06

### Added

### Changed

### Fixed

## [0.12.0] - 2026-12-06

### Added

### Changed

### Fixed

## [0.12.0] - 2026-12-06

### Added

- `JumpToCurrent()` navigation action to select the currently playing song in the Queue and browser
  panes
- `preserve_order` option to `AddOptions`. Setting it to `false` makes adding of songs much faster
  but ignores the client side browser sorting.
- `FileExtension` falls back to the underlying file's extension (`RealUri`, MPD 0.25) for songs
  inside a CUE sheet
- `directories_hidden_dirs` config option to hide directories with the given names from the
  `Directories` pane
- Added `ActiveOutputs` and `ActiveOutput` status properties showing the enabled outputs
- Added `current` option to `Save()` keybind to save the currently playing song
- Added a new vertical volume slider pane.
- **Breaking** `ExternalCommand` can now have arguments supplied at runtime. This will break your
  existing keybinds if they contained either `{` or `}`. You will now need to escape these by
  doubling them up: `{{` and `}}`.
- `extra_yt_dlp_args` to pass in more things to yt-dlp if required
- `scroll_speed` to `song_table_format`
- `album_art.custom_loader` to allow for more flexibility when choosing the album art image
- added `CopyToClipboard()` action
- `on_exit` config option to execute a command when exiting rmpc, similar to `on_song_change`
- Added option to directly clear rating in the `Rate` keybind
- Added `quit_closes_modal`
- `remove` to the CLI allowing you to remove songs from the queue
- `Pause` and `Unpause` actions
- `inverted_bar_as_mask` option to cava
- `coreaudio` cava input method for macOS
- `Sort` queue keybind
- `AlbumArtist` added to song properties.
- Added `queue_disable_current_item_style_timeout_ms`
- `album_sort_by` now sorts by `Date` first and `Name` second if `Date` is configured
- Added additional styling properties for symbols: `marker_style`, `marker_current_style`,
  `song_current_style`, `dir_current_style`, `playlist_current_style`, `marker_highlighted_style`,
  `song_highlighted_style`, `dir_highlighted_style` and `playlist_highlighted_style`
- Added alignment config to lyrics
- Song info modal now respects `duration_format`
- Add `-v`/`--version` args to cli
- `SelectAlbum` queue keybind
- More flexibility to `Browser` panes. They can now be configured to any arbitrary levels of nesting
  instead of hardcoded `["root_tag", "album"]`
- Added `Sticker` browser pane showing songs that have the selected sticker. The sticker needs to be
  tracked externally by for example [rmpcd plugin](https://github.com/rmpc-org/rmpcd-lastplayed).
- Added `ScrollFocusedToTop`, `ScrollFocusedToMiddle` and `ScrollFocusedToBottom` Vim-style
  navigation keybinds

### Changed

- **Breaking** Removed `JumpToCurrent` keybind in the queue section. Use the new `JumpToCurrent()`
  keybind in the navigation section instead.
- **Breaking** Some color styling options have changed, mainly in relation to `text_color`, you
  might have to update your theme to get to the old appearance
- **Breaking** `config.artists` is now ignored in the `Browser` panes. Use the configuration in the
  `Browser` pane directly to replicate the old behavior.
- **Breaking** `separator` has been removed from `Browser` pane configuration. This feature should
  not be needed since MPD and rmpc both support multiple values for a single tag. Tag your files
  properly and there should be no need for this feature.
- Improved error message when invalid `default_album_art_path` path is provided
- Environment variables are now resolved when parsing paths in the config file or theme
- Sixel is no longer hard limited to 1MB of data. Set `input-buffer-size` in your tmux config to
  alleviate the limitation.
- `ContextMenu` moved from `<C-z>` to `<C-x>` to not conflict with putting the job to background
- Raise MSRV to 1.97.1
- Rmpc will no longer enable config hot reload if the config file is specified with the
  `--config`/`-c` flags and is not located in one of the standard directories used by rmpc.
- `Volume` pane not letting users use only partially default symbols, if you want to disable the
  start/end symbols, set them to `None` explicitly instead of leaving them out.

### Fixed

- `core/client.rs` now closes `handle_client_request` before the local test module so the
  function correctly returns `Result<WorkDone, anyhow::Error>` instead of implicitly returning `()`
- CLI command execution now consistently surfaces failures when adding absolute paths without MPD
  socket config and when `addyt` fails to enqueue a downloaded file; added regression tests for
  `run_external_blocking` argument-placeholder validation paths
- CLI command handlers in `core/command.rs` now return typed `Result` errors instead of calling
  `std::process::exit` directly, while main preserves the same command-specific exit codes
- Disabled automatic docs dispatch-on-push workflow trigger in this fork, keeping manual
  dispatch only to avoid unintentionally triggering upstream docs-site automation
- Disabled automatic release workflow tag-push trigger in this fork, keeping manual dispatch only
  so local tags cannot trigger upstream release automation
- Disabled automatic CI pull-request trigger in this fork, keeping manual dispatch only so local
  PR activity cannot trigger upstream CI automation
- Updated friendly-fork runbook with actual remotes (`origin` = `ibiscum/rmpc`,
  `upstream` = `mierak/rmpc`) and `master`-based release examples for this repository
- Added a short upstream-sync sequence to the friendly-fork runbook for fetching from `upstream`
  and merging into `develop`
- Key parser now avoids unavailable `winnow` permutation combinators and oversized `alt` tuples,
  restoring workspace test compilation for `config/keys/key.rs`
- Clippy `needless_range_loop` warnings in LRC parser stress tests by iterating over slices instead
  of indexing with range loops
- Queue `SortByColumn` action description now reports a one-based column number to match config input
- Key serialization now preserves Shift-Tab semantics by formatting `BackTab` as `<S-Tab>`
- Key config conversion tests now cover invalid queue action propagation and cross-map override/clear behavior
- Border symbol-set library conversion now resolves inherited sets that reference other library entries (including forward references)
- Removed unused `console-subscriber` workspace dependency to eliminate workspace manifest warnings
- Cava gradient preprocessing now enforces a 101-color (0..=100) invariant, and zero-height gradient color lookups no longer divide by zero
- `HeaderConfig::default()` now matches `HeaderConfigFile::default()` output, and header conversion/serde regression tests now cover empty rows, nested conversion errors, and required row sections
- `LevelStyles::default()` now matches `LevelStylesFile::default()`, with regression tests for level mapping, modifier preservation, and invalid-style error propagation
- `LyricsConfig::default()` now matches `LyricsConfigFile::default()`, with regression tests for field mapping and serde defaulting
- Theme config conversion now validates header/browser column width vector lengths and reports invalid symbol style colors instead of silently ignoring them
- Progress bar config now validates symbol vector length (must be exactly 3 or 5), aligns runtime/file defaults, and has regression coverage for invalid lengths, style errors, and `use_track_when_empty`
- Property conversion now preserves `style: None` as `None` and rejects duplicate `Transform::Replace` match keys; added regression tests for status/property/tag conversion edge cases
- Queue-table property conversion now preserves `style: None`, rejects duplicate replace keys, and has regression tests for width precedence/validation and label-kind restrictions
- Scrollbar config now validates symbol vector length (must be exactly 4), aligns runtime/file defaults, and has regression coverage for invalid lengths and style conversion errors
- Theme style parsing now accepts `none` as a reset color alias, uses explicit HEX parse error context, and has expanded regression coverage for `ToConfigOr`, color parsing edge cases, and color mapping
- Volume slider config now aligns runtime/file defaults, clarifies optional boundary symbol docs, and adds regression tests for symbol preservation, style modifier mapping, style conversion errors, and serde defaults
- Scheduler jobs now use `(run_at, id)` ordering/equality for deterministic tie handling, document non-propagating callback failures, and include direct unit coverage for construction, ordering, and error-path execution
- Scheduler queue ordering now uses `(run_at, id, kind)` for deterministic tie handling between one-shot and repeated tasks, and scheduler tests now cover cancel/drop-cancel, stop-discard, and restart lifecycle behavior
- Repeated scheduler jobs now require a non-zero interval, use `(run_at, id)` ordering/equality for deterministic ties, document non-propagating callback failures, and include direct unit coverage for scheduling and error paths
- Added direct scheduler time-provider tests for non-decreasing `now()` behavior and trait-object usage consistency
- Client worker health state is now per-client-task instead of global static state, initial connection now applies MPD read/write timeouts consistently, and client request dedupe logic has direct unit coverage
- Cava not following terminal resizes after a modal was closed while playback was paused or stopped
- Cava and album art drawing over other panes at their old position for ~0.5s while the terminal is
  being resized
- Album art and other background work no longer waits for lyrics indexing to finish on startup
- Tag browser items whose songs were not loaded yet being skipped when added to the queue, MPD now
  adds them itself
- `Bits()` reporting the channel count as bit depth during DSD playback. MPD formats DSD audio as
  `dsd64:2` or `384000:dsd:2`, neither of which parsed; DSD now reports its real sample rate, 1 bit
  and the channel count, and the float bit depth marker (`f`) no longer breaks the other fields
- `SampleRate()`, `Bits()` and `Channels()` status properties ignoring their `default:`, unlike
  `Bitrate` and `Crossfade`
- Kitty image backend never displaying images whose encoded data fits into a single 4096 byte chunk,
  because the first chunk always claimed more data would follow (`m=1`)
- Benign error log when reading a sticker that does not exist
- Theme hot reload not working when it was set using the `theme.ron` form
- Issue with Iterm2 image protocol not rendering images sometimes
- Moved `Update` and `Rescan` back to `u` and `U` respectively because they were conflicting with
  other keybinds
- Fixed a benign error when deleting items from the queue really fast
- Attempt to fix sync issues with cava visualiser
- `preview_metadata_group_style` not being applied in the search pane
- modals ignoring `text_color`
- Fixed potential panic in sorting when mixing numerical and non numerical values for some song
  properties
- password and address override parameter not working for rmpc's CLI
- Config hot reload ignoring disable flag
- `debuginfo` command no longer shows incorrect errors about missing components
- also consider `all` when verifying tmux passthrough
- add `iTerm.app` into emulator env variable detection
- `PREV_SONG` in `on_song_change` is now correctly tracked with consume on
- `current_item_style` and `highlighted_item_style` merge on top of `text_color` in modals and
  search
- `fg` from `current_item_style` and `highlighted_item_style` in queue rows now correctly applies
  when using `Reversed`
- The queue should not leave empty space in the table anymore
- rmpc will now handle focused events and attempt to resize the TUI if needed
- Loading a playlist with missing songs will now load the existing songs instead of nothing
- The borders of browser panes are no longer affected by the scrollbar track being set
- Adding a directory to the queue now orders its songs by `directories_sort` instead of relying on
  MPD's default order
- `addyt` sometimes failing when files with identical file name already exist in the dir
- Sixel image disappearing when switching tmux panes
- Improve responsiveness when cava is starting/quitting, especially when reloading config
- MPD's error no longer parsing command index into u8 which has insufficient space
- AlbumArt no longer double rendering on config reload
- Improve rendering performance of the Queue pane
- Remove dependency on flake-utils in Nix flake and use channels tarball
- Reading of album art from the directory to be compatible with MPD 25

## [0.11.0] - 2026-02-01

### Added

- `AfterCurrentAlbum` and `BeforeCurrentAlbum` to `AddOptions` keybind
- `order` option to `album_art`, sets whether to check embedded image or cover image file first
- Added hot reload for lyrics and corresponding `enable_lyrics_hot_reload` config option
- `enable_lyrics_index` to disable `lyrics_dir` indexing on startup
- Support abstract socket in `MPD_HOST` and config file on Linux
- Improved text input fields, supports shortcuts similar to default bash, like ctrl+w to delete a
  word, ctrl+f/b to move forward/backwards etc.
- `clear` options to keybinds, keep the default keybinds and only override the specified keybinds if
  false
- Triggering `JumpToCurrent` twice will now center the currently playing song
- Keybinds now support sequences of keys instead of a single key chord. Existing keybinds should
  work the same.
- Added `SortByColumn(_)` to sort the queue by the given column. Clicking the table header also
  sorts the queue by the given column.
- Added `load` and `save` commands to the CLI
- Added more config options to pane definitions, you can now define border titles, their style,
  position as well as fully custom border symbol sets
- Added `Bits()`, `SampleRate()` and `Channels()` properties to song and status
- Downloads from ytdlp not show inside a modal letting you have some basic control over them as well
- Added `auto_open_downloads` to config to control whether the download modal should open
  automatically after starting a ytdlp download
- Added `scroll_amount` config option
- Added `Added()` and `LastModified()` song properties
- Added `NotExact` and `NotRegex` search options
- Added `--clean` aragument
- Added `background_color` to pane configs

### Changed

- **Breaking** Keybinds now only override the defaults. Meaning your configured keybinds are
  combined with the default ones. Set `clear` to true to keep the old behavior.
- **Breaking** `show_song_table_header` has been removed. The queue header is now in a separate
  `QueueHeader` pane. You will need to update your config to include it in your tabs.
- **Breaking** `draw_borders` has been deprecated. The `Tabs` pane is no longer affected by this,
  use the borders configuration on the pane itself instead. This now only affects borders in the
  browser panes and this will be romeved in the future as well.
- **Breaking** `current_item_style` and `highlighted_item_style` now merge on top of the item's
  style instead of having defaults, specify all the style properties (fg, bg, modifiers) to keep the
  old look
- **Breaking** progress bar's `use_track_when_empty` now defaults to true
- `duration_format` is now a string template and configurable for song durations. Use `"%m:%S"` for
  classic format, `"%M:%S"` for zero-padded minutes, or custom templates with tokens like `%d/%D`
  (days), `%h/%H` (hours), `%m/%M` (minutes), `%s/%S` (seconds), `%t` (total seconds)
- `Queue` pane no longer has empty space on the sides
- Moved docs to a new [repository](https://github.com/rmpc-org/rmpc-org.github.io) and
  [domain](https://rmpc.mierak.dev/)
- Rmpc now checks for embedded image first and cover image in a file second by default, this can be
  configured with the new `album_art.order` option
- The queue table should now be more performant for a very large number of items
- Default keybinds have been updated. This will not affect you if have a properly setup config file.
- Default theme has been updated. This will not affect you if have a properly setup config file.
- Improved how config and theme files are read. Config file will now properly try all available
  paths instead of just the first one. When theme file is not found it will now correctly present an
  error instead of silently falling back to the default theme.
- Improved rendering of the `Block` backend, it should now be less noisy
- Synchronized lyrics now prefer showing more future lyrics rather than more past lyrics

### Fixed

- Ignore rare phantom inputs from querying terminal for protocol support on startup
- Fix directories pane not fetching data after using the `Confirm` action to enter a directory
- Album art (sixel and iterm2) sometimes being aligned to an incorrect pane when in tmux splits
- Album art (sixel and iterm2) not rendering after detaching and reattaching from tmux session
- `highlighted_item_style` having unstyled spaces between columns in the queue table
- rmpc not correctly removing keyboard enhancement flags
- Unfocusable panes being unable to receive mouse events when put inside a tab
- Tabs now respect changes in `components` when they change via remote ipc
- Album art will now be completely disabled when zellij is detected and image method is set to
  `Auto`. You can still force other image backend via config.
- yt-dlp integration will now try to issue a database update if the downloaded file cannot be found,
  should fix cases with `cache_dir` being set inside MPD's music directory
- Added missing confirmation when deleting playlist/songs from playlist
- Some very minor speedups in queue with very large queue sizes
- `ScanStatus` not working
- A harmless error about stickers not being supported will no longer show up when previewing a song
  in a browser pane for the first time will no longer show up
- Ellipsis in Queue now properly works on the fully constructed property instead of on its parts
- Fixed the `Block` image backend being cut off a bit
- ueberzug image backend failing on first start

### Removed

- `Save` and `AddToPlaylist` queue actions. These have been undocumented and mostly unused. Use the
  `Save()` navigation action instead.

## [0.10.0] - 2025-11-11

### Added

- Added --interactive: interactive picker (TUI list / CLI prompt) with --limit N for `searchyt`.
- Added youtube song by name support: `searchyt "query"` (uses first YouTube result; TUI supported).
- Added interactive scrollbar support to browser panes and search pane results:
- Added `rmpc remote keybind` command to emulate key presses in running instances
- Added `rmpc remote switch-tab` command to switch tabs directly without relying on keybinds
- Added new `Volume` pane with mouse control support.
- Added `Transform` properties and `Truncate` transformation
- Added `sendmessage` cli command for inter client communication
- Support for youtube playlists
- Added configurable kebyind for adding items to the Queue - `AddOptions`
- Multiple marked items can now be moved inside playlists
- New `song_table_album_separator` theme property
- Add `queue` cli command to print contents of the current queue
- New `Partition` keybind to facilitate partition switching and management
- New `Partition` status property to show rmpc's current partition
- `PREV_SONG` and `PREV_ELAPSED` env variables in `on_song_change`
- New `ContextMenu()` action
- Support Kitty's keyboard protocol
- Remote query command
- Config option for global lyrics offset - `lyrics_offset_ms`
- add `exec_on_song_change_at_start` config option
- Added `album_date_tags` config option to specify priority order of metadata tags for album dates
- Added an ability to specify relative/absolute theme path in config file
- Added `keep_state_on_song_change` and equivalent flag to cli
- Added `ignore_leading_the` when sorting entries in browsers
- More information about the system to debuginfo
- Stickers are now usable in `browser_song_format`
- Rating support, rating can be set on a song. The rating can be displayed in the queue table and
  browser panes as well as searched for in the Search pane
- Liked state support, songs can now be liked, disliked or set to neutral and searched for in the
  Search pane
- Added `Replace` transform
- Added section filter to docs search
- `search_button` config option for search pane
- Configurable `Save()` keybind in the navigation section
- Added `SeekToStart` global action to seek to the beginning of the currently playing track
- `DeleteFromPlaylist` action to delete songs in browsers panes from selected playlist
- Added `CrossfadeUp` and `CrossfadeDown` global actions
- `listall` command to cli
- `use_track_when_empty` to progress bar, renders track symbol instead of start/end when they are
  empty

### Changed

- **Breaking**: TabName equality comparison is now case-insensitive.
- **Breaking**: `$SELECTED_SONGS` in queue now contains marked songs as well
- Add support for soundcloud on `searchyt`
- Improved `.lrc` lyrics files parser performance and fixed parsing issues
- Normalized duration formatting across `QueueTimeTotal` and `QueueTimeRemaining` properties for
  both standard (MM:SS/H:MM:SS) and verbose formats
- Confirm action in browsers, which either opens a directory or adds the hovered song to the queue
  no longer exhibits the latter behavior. It now instead replaces the queue with all songs in the
  directory.
- Removed `Add`, `Insert`, `AddAndReplace`, `AddAll`, `InsertAll` and `AddAllReplace` from the code.
  They are now mapped to the new `AddOptions` action. Existing configs are not affected and will
  continue to work.
- Scrolling behavior to be more natural - scrolling now actually scrolls the area instead of simply
  going to the next item
- Scrollbars now represent the viewport position instead of the currently selected item position
- Remote commands now check for `$PID` env variable, meaning `--pid` argument is no longer needed
  for remote commands inside scripts triggered by rmpc
- `AddToPlaylist` binding handles marked songs rather than only the one under your cursor.
- Paused playback state is now kept by default when using the `NextTrack/PreviousTrack` keybinds.
  Use `keep_state_on_song_change` to disable this
- Default theme now includes lyrics pane above the album art on queue tab
- Browsers now properly use case insensitive sorting
- Refactored and improved image backend detection
- `JumpToCurrent` now jumps to last playing song in stopped state
- Directories now keep their state when going back out of them
- Nord theme update

### Fixed

- Config deserialization errors are now printed to stderr during startup, making them visible even
  when subsequent initialization steps fail
- Fixed `QueueTimeRemaining` not updating remaining time
- `ModalClosed` event now correctly gets dispatched only after all modals were closed
- Preview no longer disappears in search when returning to the search form while the results are
  scrolled down
- Adding entries without album adding not intended songs when using split by date
- Volume parsing if MPD's volume was set to higher value than 255 via external means
- Fix improper handling of remote theme change
- Tilde not being expanded for yt-dlp on non-linux platforms
- Remove mention of `tab_bar.enabled` from docs
- Konsole terminal now does not autodetect to Kitty image protocol, it instead uses ueberzugpp if
  available and Block if not
- Fix Iterm2 image protocol sometimes rendering too late
- Fix playlists not using playlist style and icon in the Playlists pane
- Order of added songs when adding them from browser panes
- Marked items in Queue not being cleared on database update
- Improved behavior if rmpc happens to panic at certain time
- Group not falling back to its default value
- Panic when only one tab is defined in the config

### Deprecated

- `Save` keybind in the queue section. Use the new configurable `Save()` keybind in the navigation
  section instead

## [0.9.0] - 2025-06-23

### Added

- `theme.modal_backdrop` adds a visual backdrop to modals
- rmpc will now reload config changes automatically
- remote command to change theme
- `on_resize` which is called whenever rmpc is resized
- `--theme` cli argument to override theme in the config file
- new `Browser` pane
- Add ability to scroll and cycle `Property` panes when they do not fit their area
- `browser_song_sort` which is a list of properties which defines how the songs are sorted in the
  browser panes
- `directories_sort` to configure how the directories pane is sorted
- `FileExtension` property
- Better error message inside a modal when reading of config fails
- Support for multiple entries in one tag. In formats they get separated by `format_tag_separator`
  and in metadata lists they are listed as multiple entries.
- Add new widget `ScanStatus` that indicates if the MPD database is being updated.
- Add new global keybinds for Update and Rescan actions.
- Addrandom CLI command and `AddRandom` action which displays a modal allowing you to add random
  songs to the queue
- Introduced `preview_label_style` and `preview_metadata_group_style` in theme config
- Added support for soundcloud and nicovideo to `addyt`
- Added `AddReplace` and `AddAllReplace` actions which work smimilarly to `Add` and `AddAll` but
  replace the current queue instead of appending
- Added `Insert` and `InsertAll` actions which work similarly to `Add` and `AddAll` but insert after
  the playing song
- Added `Shuffle` queue action allowing you to shuffle the whole queue or selected range(s)
- Added `QueueLength` status property which displays number of songs in the current queue
- Added `QueueTimeTotal` and `QueueTimeRemaining` status properties which display sum of time of
  songs in your queue and of the remaining songs respectively
- Add Nord community theme
- Add `center_current_song_on_change` to center song in the queue when it changes
- Added `togglerandom`, `togglesingle`, `togglerepeat` and `toggleconsume` CLI commands
- Added `ToggleSingleOnOff` and `ToggleConsumeOnOff` global actions which skip oneshot for their
  respective mode
- Added `ActiveTab` status property showing the name of currently active tab
- Added `--rewind-to-start` CLI argument for the previous action, allowing users to rewind to the
  start of the currently playing song when navigating to the previous track.
- Sort keybinds in the help modal
- Include song metadata in `ExternalCommand` env
- Added `Block` AlbumArt Support
- Add `level_styles` config option for various status message levels
- Add filtering to the keybinds modal
- Added info modal to the playlist
- Added initial partition support which allows you to connect to partition specified as a CLI
  argument
- Added `listpartitions` CLI
- Added Start and End Boundaries to ProgressBar increasing its Customizability
- Added components to the theme. Components are user-defined reusable parts of TUI.
- Added `rewind_to_start_sec` config option. If elapsed time is past the configured value, the song
  will be rewound to start instead.
- Added `reflect_changes_to_playlist` config option. This makes changes to the queue reflect to the
  stored playlist if any.
- Added `multiple_tag_resolution_strategy` to choose which tag value to display when multiple values
  are present
- Added `maps_three_symbols` test for progress bar. This will help avoid any errors while changing
  progress bar code in future
- Added `PopConfigErrorModal` so theat the config error modals are automatically removed when the
  config reloads and is found correct
- Added style configuration for dir and song symbols in browsers
- Added `lyrics` config option `timestamp` for showing line timestamp
- Added new `Cava` pane
- Added `mpd_idle_read_timeout_ms`
- Added FAQ section to the docs
- Directories pane now displays playlists located in your music directory. Also added
  `show_playlists_in_browser` to hide them.
- Added ratio size. This size is relative to its parent size.
- Added `plugin` field to Outputs modal and command
- Fixed order when adding multiple items with `Insert` and `InsertAll`
- Added `Position` property which shows song's position in the Queue
- `Close` action now clears marked items

### Changed

- **Breaking**: Songs are no longer sorted by their `browser_song_format`. The new
  `browser_song_sort` is used instead
- **Breaking**: Some tags can now be arrays of values instead of a single value if multiple values
  are in the given id3 tag when listing song metadata via cli.
- **Breaking**: For CLI which return song info: `last-modified` and `added` are no longer in songs'
  metadata, they are at the top level object instead now
- **Breaking**: `ShowInfo` queue action has been moved to `navigation`. It is now more general and
  works in playlists as well.
- The first lyrics will now only be highlighted once reached
- `Filename` property no longer includes file extension, use `FileExtension` if you want to keep it
- Migrate to Rust 2024 and raise MSRV to 1.85
- refactor `DirOrSong` to a separate file
- Lyrics will be wrapped if it is longer than the pane width
- Refactored yt-dlp to make it easier to add support for more hosts
- `scrollbar` theme option now also accepts `None` as a valid value to hide all scrollbars in rmpc
- `TogglePause` in both the keybind and CLI to issue play if the current state is stopped
- Made lyrics index matching more lenient
- Changed the logging path from `/tmp/rmpc.log` to `/tmp/rmpc_${UID}.log`
- Allow spaces between values in RGB colors and improved error messages

### Fixed

- Lyrics with fractions of seconds which weren't to 2s.f. being parsed incorrectly
- Lyrics with metadata fields containing ']' not being indexed
- Album art staying on the old one when in tmux and not visible
- Fixed catpuccin theme not being up to date in the docs
- Handle invalid utf8 characters
- Improve reconnection behavior of MPD client
- Improve performance of the queue table by not calculating rows that are not visible
- Tilde not being expanded in `default_album_art_path`
- Filter overlapping song table when `show_song_table_header` was set to false
- Remove extra space at the start of every lyrics line in case the lrc file had space between
  timestamp and content
- Styles for `Group` not working in the queue table
- Allow playlist with no metadata for preview. Happens in entries from http for example.

## [0.8.0] - 2025-02-16

### Added

- Support for repeating lyrics in lrc
- `vertical_align` and `horizontal_align` to album art config, supports kitty, sixel and iterm2
- Support for fixed Pane size in Tabs
- Support for displaying MPD stickers in the header and queue table
- Support for manipulation of MPD stickers via CLI
- Support for globs/multiple files and songs outside music database (with socket connection) in the
  `add` cli command
- Added new `layout` config option which allows to move around the base components
- `PageUp` and `PageDown` actions
- Configurable timeout for connection to MPD
- `$PID`, `$VERSION` to external commands
- `$HAS_LRC`, `$LRC_PATH` to `on_song_change`
- `remote` command to cli which allows for IPC with running rmpc instances
- Example script to automatically download lyrics from [https://lrclib.net/](https://lrclib.net/)
- Added `max_fps` to config
- Introduced `StateV2` property as a replacement for `State`. It has additional config properties
  compared to its predecessor.
- Introduced `RandomV2`, `ConsumeV2`, `RepeatV2` and `SingleV2` properties as a replacement for
  their respective earlier versions. They have additional config properties compared to their
  predecessors.
- `borders` configuration in the tabs configuration
- A new `Property` pane

### Changed

- Increased default album art `max_size_px` to `(1200, 1200)`.
- Improved navigation between Pane splits by including recency bias
- CLI now parses only the required part of the config
- Status messages will now disappear automatically even when idle
- Lyrics should now sync better because they are now scheduled precisely instead of periodically
- MSRV to 1.82
- Song metadata is now split into groups

### Fixed

- `ToggleConsume` and `ToggleSingle` causing playback to stop
- Styling not being applied to Bitrate and Crossfade props
- Refactored and greatly simplified image backends
- Potential infinite loop in lyrics indexing
- `lsinfo` parsing playlist entries incorrectly
- Missing border in tabs with `border_type: Single`
- Properly escape strings in mpd protocol
- Preview for songs outside of the music database not working in playlists
- AddToPlaylist not working for local songs
- rmpc waiting potentially forever for MPD's response
- Adding songs which do not belong to any album not working in `Artists` and `AlbumArtists` panes
  not working
- Songs metadata not being sorted in preview column
- Prevent album art rendering when modal is open
- Fix panic when `ProgressBar` pane had insufficient height
- Middle mouse click not working in search when browsing songs

### Deprecated

- **Breaking**: `border_type` in tabs config. It has been replaced by the new and more powerful
  `borders`
- **Breaking**: `theme.tab_bar.enabled`. It has been replaced by layout configuration.
- `State` header property
- `Random`, `Consume`, `Repeat` and `Single` header properties

## [0.7.0] - 2024-12-24

### Added

- JumpToCurrent Queue action to make the cursor jump to the currently playing song
- Mouse support for modal popups
- List available decoder plugins from MPD via `ShowDecoders` action or `rmpc decoders`
- Ability to add and instantly play song under cursor. Bound to `Confirm` action
- Theme: add `symbols.ellipsis` to customize the ellipsis when text need to be truncated
- A new `Lyrics` pane used to display synchronized lyrics.
- Missing default keybind for the Album Artists tab
- Allow stop action to work in paused state
- Select functionality to the queue, selected songs can be moved up and down in the queue at the
  same time using the MoveUp/Down actions
- Selected songs in queue can now be removed all at once from the Queue with the Delete action
- InvertSelection action
- Show album date in the `Artists` and `AlbumArtists` panes
- Config options to sort albums by date or name and to hide or show album date in in the `Artists`
  and `AlbumArtists` panes
- Rmpc will now try to reconnect and reinitialize on losing connection to mpd

### Changed

- Queue table now remembers cursor position when you switch tabs
- Browser panes now remember cursor position in the root level when you switch tabs
- Refactor and split utils module
- Set binary limit to 5MB
- Disabled album arts for songs over http(s). Can be brought back by changing
  `album_art.disabled_protocols`
- Improves the usability and clarity of the queue deletion confirmation modal
- `width_percent` config option in `song_table_format`. Replaced by `width`.
- Deletion of a playlist now requires user confirmation
- Default keybinds for tabs to make space for the Album Artists tab
- Swapped default single and consume keybinds
- Clear album art and song in the header when the playback stops
- Refactored confirm modal into a generic one
- Refactored rename playlist and save queue modal into a generic modal with single input
- Refactored add to playlist modal into generic select modal
- Refactored MPD client out of a UI thread. Rmpc now also requires only single connection to MPD.

### Fixed

- Songs not being sorted below directories in the Directories pane
- Scrolloff issues in Playlists pane after rename/move
- Few typos in UI and internal messages
- Click to select and rendering issues in SongInfo and Decoder modals
- Read stream not being emptied after encountering error while reading MPD's response
- Rows not wrapping in the keybinds modal when the screen is too small
- Unchecked panic inside the volume widget when volume exceeds certain value
- Several things that should have happened on song change were happening on every `Player` event,
  ie. seeking
- Improved handling of errors while reading MPD's response
- Adjust scrollbar position in browser panes when `track` symbol is empty
- Scrolloff not applying on the very first render

### Deprecated

- `width_percent` config option in `song_table_format`. It will continue to work for now, but will
  be removed in the future.

## [0.6.0] - 2024-10-28

### Added

- Arrow keys as secondary navigation keybinds alongside hjkl
- Support for basic control with mouse. Check docs for more info.
- Scrolloff option to keep some context the various lists/tables
- Update/rescan CLI commands to refresh MPD's database
- Support MPD password via config, env vars and CLI
- ShowInfo action to queue pane. Displays metadata of the song under cursor in a modal popup.
- ShowCurrentSongInfo global action. Displays metadata of the song currently playing song in a modal
  popup.

### Changed

- Removed left/right arrows as default keybinds for next/previous tab. You can still put these back
  by editing your config.
- Filtering is now incremental
- Up/Down actions do not wrap around anymore. You can get the previous behavior back with the
  `wrap_navigation` config option
- Allow seeking while paused

### Fixed

- Rmpc now logs warnings and errors in CLI mode to stderr
- try to clean up after yt-dlp in case it fails
- Album art not clearing properly after direct tab switch
- Events being duplicated when panes were present in multiple tabs
- Ueberzugpp redrawing album art while in an inactive TMUX window/session
- Fix improper scrollbar rendering with some symbols being empty
- Removed duplicated tags in metadata view of a song

## [0.5.0] - 2024-09-27

### Added

- Added ability to bind external scripts, they are executed with info about MPD and rmpc in
  environment variables
- Added `--path` filter to `song` command
- Added ability to configure the search screen
- Added this changelog
- Added `tabs` config, which lets you customize what tabs you want to use and even mix and match
  them.
- Rmpc now respects `MPD_HOST` and `MPD_PORT` environment variables.
- Display current_match_idx/total_matches in the browser screens when using a filter

### Changed

- Allow `-1` as a valid volume value in response to status command for improved backwards
  compatibility
- Improved logging of MPD command parsing failures
- Refactored how image protocol backends request render by moving channels to context
- Make some things more robust by checking commands supported by MPD server
  (albumart/readpicture/getvol)
- Check MPD protocol version for single command
- `version` and `debuginfo` commands now always display `CARGO_PKG_VERSION`

### Deprecated

- `QueueTab`, `DirectoriesTab`, `ArtistsTab`, `AlbumsTab`, `PlaylistsTab` and `SearchTab` actions
  are now deprecated. They will continue to work with the default config, but you should migrate to
  `FocusTab(<tabname>)`

### Removed

- `album_art_position` and `album_art_width_percent` from theme config. They have been replaced by
  `tabs` config. All their functionality can still be achieved by using the new `tabs`.

### Fixed

- Do not query album art if it is disabled
- Panic with zero-width browser column
- Browsers now keep their filter when pushed down on the stack

## [0.4.0] - 2024-08-26

### Added

- Added groups to property formatters
- Added support for sixel image protocol
- Added `AddAll` keybind
- Added ability to execute a script on song change with info about current song

### Fixed

- Fixed filename property behavior in property formatters
- Added missing text color to default theme

### Removed

- Commit date to help nix pkg

## [0.3.0] - 2024-08-12

### Added

- Added support for iterm2 inline image protocol
- Added support for ueberzugpp album art backend
- Added basic manpage and cli completions
- Made song format configurable in browsers screens
- Implemented basic runtime dependency checking and debuginfo command
- Added option to follow current song in the queue table
- Added AUR and nix to install methods
- Added aarch64 and musl targets

### Fixed

- Compilation issues for tests in release mode
- Modals over album art not clearing properly
- Fixed TMUX passthrough testing

## [0.2.1] - 2024-07-27

### Added

- Handling of terminal resize events

### Fixed

- Fixed yt-dlp download format

## [0.2.0] - 2024-07-26

### Added

- Added keybinds help modal
- Implement command mode/cli
- Added outputs config modal/cli
- Added get volume, status info, song info commands
- Added initial youtube playback support
- Introduced worker queue

### Fixed

- Fixed warning message when kitty image protocol is not supported

### Changed

- Made image compression/serialization asynchronous

## [0.1.2] - 2024-07-01

## [0.1.1] - 2024-06-22

## [0.1.0] - 2024-06-21

[unreleased]: https://github.com/mierak/rmpc/compare/v0.12.0...HEAD
[0.12.0]: https://github.com/mierak/rmpc/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/mierak/rmpc/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/mierak/rmpc/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/mierak/rmpc/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/mierak/rmpc/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/mierak/rmpc/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/mierak/rmpc/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/mierak/rmpc/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/mierak/rmpc/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/mierak/rmpc/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/mierak/rmpc/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/mierak/rmpc/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/mierak/rmpc/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/mierak/rmpc/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/mierak/rmpc/releases/tag/v0.1.0
