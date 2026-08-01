# Configuration

CumaSSH stores profiles in a TOML config file.

## Location

The config file lives in the platform config directory for the cumassh
application. On macOS that is usually the Application Support directory under
the cumassh name. CumaSSH creates the file and its parent directory
automatically on first run.

## First run

When no config file exists, CumaSSH writes an empty, versioned document and
reports the load state as created. When the file already exists, it is loaded
and validated at startup.

## Save behavior

Every profile change rewrites the entire config file. Saves are atomic: the
application serializes the config, writes it to a temporary file next to the
real one, applies restrictive file permissions on Unix-like systems, and then
renames it into place. A partial write therefore never corrupts the main
config if the application is interrupted.

## Structure

The top-level document has a version number, a list of groups, and a list of
profiles.

Each profile stores an identifier, a name, a host, a port, an optional
username, an optional identity file, an optional group reference, tags,
reconnect settings, forwarding rules, and raw OpenSSH options.

## Reconnect defaults

Auto reconnect is disabled by default. The default policy allows up to ten
attempts, waits five seconds before the first retry, waits at most two minutes
between retries, and doubles the wait after each failed attempt. Leaving the
maximum attempts field empty means unlimited retries.

## Forwarding rules

A profile can hold any number of forwarding rules, each of one of three kinds:

- Local forwarding opens a listener on the local machine and routes traffic
  to a target reachable from the SSH server.
- Remote forwarding opens a listener on the SSH server and routes traffic
  back to a target reachable from the local machine.
- Dynamic forwarding opens a SOCKS proxy listener.

Each rule has an optional bind host and a required bind port. Local and remote
rules also require a target host and a target port.

## Raw OpenSSH options

Profiles can pass additional OpenSSH options directly, such as a jump host.
The options are forwarded to the ssh process as-is.

## Runtime defaults

When a profile does not define its own values, CumaSSH injects conservative
OpenSSH defaults for slower networks: a connect timeout of sixty seconds,
keepalive probes every thirty seconds, and a maximum of six missed keepalive
replies before the connection is treated as dead.

## Validation

The config is checked before it is used.

Blocking problems include an empty profile name or host, a port of zero, a
host that starts with a dash, duplicate profile names inside the same group,
invalid reconnect values, and invalid forwarding rules such as a zero port or
a missing target.

Warnings cover a missing identity file, an identity file with loose
permissions, duplicate profile names across groups, a reference to a missing
group, and a low local bind port that may require elevated permissions.

## SSH config import

See the SSH config import document for how host entries from the OpenSSH
client config are turned into profiles.
