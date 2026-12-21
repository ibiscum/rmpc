# rmpc-options(1)

Command-line reference for `rmpc`.

## NAME

`rmpc` - Rusty Music Player Client for MPD

## SYNOPSIS

```text
rmpc [GLOBAL_OPTIONS] [COMMAND]
```

## GLOBAL OPTIONS

- `-c, --config <FILE>`  
  Path to config file.
- `-t, --theme <FILE>`  
  Path to theme file.
- `--clean`  
  Start with defaults and skip user config (must be the only argument).
- `-a, --address <ADDRESS>`  
  Override MPD address (`host:port` or socket, depending on config support).
- `-p, --password <PASSWORD>`  
  Override MPD password.
- `--partition <PARTITION>`  
  Partition to connect to at startup.
- `--autocreate`  
  Automatically create partition when missing (requires `--partition`).
- `-v, --version`  
  Print version and exit.
- `-h, --help`  
  Print help.

---

## COMMANDS

Command names are lowercase as shown by `rmpc --help`.

### Informational / config output

- `config [--current]`  
  Print default config, or current config with `--current`.
- `theme [--current]`  
  Print default theme, or current theme with `--current`.
- `version`  
  Print rmpc version and exit.
- `debuginfo`  
  Print optional runtime dependency info.
- `status`  
  Print playback/status info.
- `song [--path <PATH> ...]`  
  Print current song info, or info for one/more provided paths.
- `queue`  
  Print queue songs.
- `outputs`  
  List MPD outputs.
- `decoders`  
  List MPD decoder plugins.
- `listmounts`  
  List mounted storages.
- `listpartitions`  
  List partitions.

### Library / scanning

- `listall [FILES]...`  
  List songs/files from DB (all if omitted).
- `lyricsindex`  
  Index lyrics dir (debug/maintenance use).
- `update [PATH] [--wait]`  
  Trigger MPD update, optionally limited to a path.
- `rescan [PATH] [--wait]`  
  Trigger MPD rescan (includes unmodified files), optionally limited to a path.

### Playback control

- `play [POSITION]`
- `pause`
- `unpause`
- `togglepause`
- `stop`
- `next [-k, --keep-state]`
- `prev [-r, --rewind-to-start[=<SECONDS>]] [-k, --keep-state]`
- `seek <VALUE>`  
  Relative values supported with `+` / `-`.
- `volume [VALUE]`  
  Absolute or relative (`+N`, `-N`), prints current volume if omitted.

### Playback mode toggles

- `repeat <on|off>`
- `random <on|off>`
- `single <on|off|oneshot>`
- `consume <on|off|oneshot>`
- `togglerepeat`
- `togglerandom`
- `togglesingle [--skip-oneshot]`
- `toggleconsume [--skip-oneshot]`

### Queue manipulation

- `clear`
- `add [FILES]... [--skip-ext-check] [-p, --position <POS>]`  
  `<POS>` supports absolute and relative queue positions.
- `remove [-p, --positions <INDEX> ...]`  
  If omitted, indices are read from stdin (one per line).
- `save <NAME>`
- `load <NAMES>...`

### Album art / external sources

- `albumart -o, --output <FILE|->`  
  Save current album art (`-` means stdout).
- `addyt <URL> [-p, --position <POS>]`
- `searchyt <QUERY> [--provider <youtube|soundcloud|nicovideo>] [-i, --interactive] [-l, --limit <N>] [-p, --position <POS>]`

### Output / mount / partition actions

- `toggleoutput <ID>`
- `enableoutput <ID>`
- `disableoutput <ID>`
- `mount <NAME> <PATH>`
- `unmount <NAME>`

### Random add

- `addrandom <song|artist|album|albumartist|genre> <COUNT>`

### Stickers

- `sticker set <URI> <KEY> <VALUE>`
- `sticker get <URI> <KEY>`
- `sticker list <URI>`
- `sticker find <URI> <KEY>`
- `sticker delete <URI> <KEY>`
- `sticker deleteall <URI>`

### Remote control

- `remote [--pid <PID>] indexlrc --path <ABSOLUTE_PATH>`
- `remote [--pid <PID>] status <MESSAGE> [-l, --level <info|error|warn>] [-t, --timeout <MS>]`
- `remote [--pid <PID>] set theme <PATH|->`
- `remote [--pid <PID>] keybind <KEY>`
- `remote [--pid <PID>] switchtab <TAB>`
- `remote [--pid <PID>] query <active-tab ...>`

### Inter-client messaging

- `sendmessage <CHANNEL> <CONTENT>`

---

## NOTES

- Command names and option shapes are derived from clap definitions in [cli.rs](../rmpc/src/config/cli.rs).
- Some internal/hidden commands exist in code (for development/integration) and are intentionally not listed by normal help output.

## SEE ALSO

- [README.md](../README.md)
- [cava_config.md](./cava_config.md)
