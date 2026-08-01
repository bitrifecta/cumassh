# ant-ssh

[![CI](https://github.com/bitrifecta/ant-ssh/actions/workflows/ci.yml/badge.svg)](https://github.com/bitrifecta/ant-ssh/actions/workflows/ci.yml)

ant-ssh is an SSH client for the terminal. It keeps saved connections in
editable profiles, runs several interactive sessions at once, reconnects
automatically when a connection drops, and manages local, remote, and dynamic
port forwarding, all driven from the keyboard.

It wraps the platform ssh binary inside a pseudo-terminal, so SSH agents,
host keys, auth prompts, and the per-user OpenSSH config keep behaving the way
you expect from a normal terminal session.

![ant-ssh overview](assets/screenshot.gif)

## Status

Early-stage software. It is usable for day-to-day development, but the config
layout and interface may still change before a stable release.

## Features

- TOML-backed profiles with search, grouping, tags, create, edit, and delete.
- Multiple interactive sessions with a session switcher.
- Auto-reconnect with a per-profile backoff policy for interactive sessions.
- Hidden tunnel-only sessions for port forwarding with unlimited reconnect.
- Local, remote, and dynamic OpenSSH forwarding.
- Mouse scrollback in session output.
- Command palette and diagnostics view.
- Preview and import of host entries from the OpenSSH config.

## Requirements

- A Unix-like system (Linux or macOS).
- An ssh binary on the path.
- A terminal emulator with alternate-screen and mouse support.

## Installation

### Install script

The latest GitHub release can be installed by piping the installer script
from this repository's install directory into a shell. A specific version can
be requested by setting the version variable before running the script, and
the install directory can be overridden.

### From source

Clone the repository, then build a release binary with cargo. A stable Rust
toolchain is required. The optimized binary is written to the release
directory under the target folder.

## Usage

Run the ant-ssh command. On first run it creates its config file in the
platform config directory, which on macOS is usually the Application Support
directory under the ant-ssh name.

## Configuration

Profiles live in a TOML file. A minimal profile needs a name and a host, and
can include a port, a username, and an identity file. Reconnect behavior is
configured per profile with an enable flag, an attempt limit, initial and
maximum delays, and a backoff multiplier. Forwarding rules and raw OpenSSH
options, such as a jump host, are stored on the profile as well.

See the configuration document for the full schema and the sample config for
a complete example.

## Keybindings

Press the question mark or F1 key inside ant-ssh to open the in-app help. The
complete reference is in the keybindings document.

While an SSH session is focused, input is sent to the remote process. A local
key prefix is available for terminals that cannot emit Alt chords.

## Port forwarding

Forwarding rules are stored per profile. Starting a session from the
forwarding panel launches a hidden tunnel instead of a terminal tab. These
tunnels reconnect until stopped. See the port-forwarding document.

## Documentation

- [Configuration](docs/configuration.md)
- [Keybindings](docs/keybindings.md)
- [SSH sessions](docs/ssh-sessions.md)
- [Reconnect lifecycle](docs/reconnect-lifecycle.md)
- [Port forwarding](docs/port-forwarding.md)
- [SSH config import](docs/ssh-config-import.md)
- [Diagnostics](docs/diagnostics.md)
- [Sample config](docs/sample-config.toml)

## Development

Run the formatter check, clippy with warnings treated as errors, and the test
suite before opening a pull request.

## Contributing

Issues and pull requests are welcome. For larger changes, open an issue first
to discuss the approach. Keep changes focused and include tests for
behavioral changes.

## Security

Do not include secrets, passwords, private keys, or real production host
details in issues. Report security-sensitive findings privately.

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE).
