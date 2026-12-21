# Cava / VU Meter Setup

This guide explains how to enable the VU meter (Cava visualizer) in rmpc.

## 1) Install `cava` on your host OS

`cava` is an external system binary. It is **not** a Cargo dependency.

Examples:

- Debian/Ubuntu
  ```bash
  sudo apt update && sudo apt install cava
  ```
- Fedora
  ```bash
  sudo dnf install cava
  ```
- Arch/Manjaro
  ```bash
  sudo pacman -S cava
  ```
- openSUSE
  ```bash
  sudo zypper install cava
  ```
- macOS (Homebrew)
  ```bash
  brew install cava
  ```

Verify installation:

```bash
cava -v
```

## 2) Add a Cava pane to your layout

In your tab/layout config, include a pane of type `Cava` (`PaneTypeFile::Cava` in code).

Code reference: [tabs.rs](../rmpc/src/config/tabs.rs).

## 3) Configure Cava input

Set `cava` input settings in your rmpc config under the Cava section.
The relevant fields are defined in [cava.rs](../rmpc/src/config/cava.rs):

- `input.method` (for example: `pulse`, `pipewire`, `alsa`, `fifo`, `coreaudio`, ...)
- `input.source`
- optional audio details (`sample_rate`, `sample_bits`, `channels`, `autoconnect`)

### Example (generic structure)

```yaml
cava:
  framerate: 60
  autosens: true
  sensitivity: 100
  input:
    method: pulse
    source: auto
```

> Use the syntax of your actual config format (YAML/RON), but keep the same field names.

## 4) Restart rmpc (or reload config)

After config changes, restart rmpc or reload configuration so the Cava pane can start.

## 5) Troubleshooting

- If no bars are shown:
  - confirm `cava -v` works in your shell
  - confirm your layout really contains a `Cava` pane
  - check `cava.input.method` and `cava.input.source` are valid for your audio stack
- For FIFO mode, ensure the FIFO path exists and is readable by the running user.

## 6) Remote MPD host + FIFO (concrete setup)

If you connect to MPD via `address: "host:port"`, remember:

- MPD control traffic over TCP is separate from visualizer audio data.
- For FIFO mode, `cava` reads a local FIFO path.
- So `rmpc` + `cava` should run on the same host where MPD writes the FIFO.

### 6.1 MPD `audio_output` (remote host)

Add this to MPD config (for example `/etc/mpd.conf` or `~/.config/mpd/mpd.conf`):

```conf
audio_output {
    type        "fifo"
    name        "Visualizer FIFO"
    path        "/tmp/mpd.fifo"
    format      "44100:16:2"
}
```

Restart MPD and make sure this output is enabled.

### 6.2 rmpc config location on the remote host

rmpc checks (in order):

1. `$XDG_CONFIG_HOME/rmpc/config.ron`
2. `~/rmpc/config.ron` (fallback)

Path resolution is implemented in [paths.rs](../rmpc-shared/src/paths.rs).

### 6.3 rmpc Cava FIFO config (remote host)

In the remote host `config.ron`, set:

```ron
cava: (
    framerate: 60,
    autosens: true,
    sensitivity: 100,
    input: (
        method: Fifo,
        source: "/tmp/mpd.fifo",
        sample_rate: 44100,
        sample_bits: 16,
        channels: 2,
    ),
),
```

### 6.4 Add Cava pane (example tab)

Add a tab/pane with `Pane(Cava)`:

```ron
(
    name: "Visualizer",
    borders: "ALL",
    border_symbols: Rounded,
    pane: Split(
        size: "100%",
        direction: Vertical,
        panes: [
            (pane: Pane(Cava), size: "100%", borders: "ALL", border_symbols: Rounded),
        ],
    ),
),
```

`Pane(Cava)` is defined in [tabs.rs](../rmpc/src/config/tabs.rs).  
Reference full syntax in [example_config.ron](../rmpc/assets/example_config.ron).

