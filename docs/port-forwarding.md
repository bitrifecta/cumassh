# Port Forwarding

## Supported rules

CumaSSH supports three forwarding kinds per profile:

- Local forwarding opens a listener on the local machine and sends traffic to
  a target host reachable from the SSH server.
- Remote forwarding opens a listener on the SSH server and sends traffic back
  to a target host reachable from the local machine.
- Dynamic forwarding opens a SOCKS proxy listener.

Each rule has an optional bind host and a required bind port. Local and remote
rules also require a target host and a target port.

## Managing rules

Press F to focus the forwarding panel for the selected profile. The panel lets
you move between rules, add a new rule to the selected profile, edit or delete
the selected rule, and start or stop the profile's forwarding session.

The rule form asks for a direction (local, remote, or dynamic), a bind host, a
bind port, and, for local and remote rules, a target host and target port. The
direction can be cycled or chosen directly. Dynamic rules ignore the target
fields.

## Runtime behavior

Pressing start launches a dedicated ssh process in tunnel mode with the
profile's forwarding rules, so no remote shell is opened and no terminal tab
is created. Pressing start again stops the hidden session and its forwards.

Opening a normal terminal session for the profile applies the same forwarding
rules to that interactive process. If such a session is already running, the
panel uses it as the indicator instead of starting a duplicate tunnel.

Forwarding-only sessions always reconnect while CumaSSH is running, even if
the profile's auto reconnect is disabled, unless they are stopped manually.

The panel shows one status per rule: configured, starting, active,
reconnecting, failed, or stopped. Editing a rule changes the saved config
only. A running tunnel must be restarted or reconnected to pick up the change.

## Failure handling

When OpenSSH reports a forwarding error, CumaSSH recognizes common cases such
as an unavailable address or port, a permission error while binding, and a
remote forwarding rejection. It shows a concise message alongside the raw
output. Strict exit-on-forward-failure behavior is enabled so broken tunnels
fail loudly instead of hiding behind an otherwise healthy session.

## Validation

A rule cannot have a bind port of zero, a local or remote rule cannot be
missing its target, and two local or dynamic rules in the same profile cannot
bind the same local address. Low local bind ports may require elevated
permissions and produce a warning.

## Limits

Running tunnels cannot have individual rules hot-swapped; apply changes by
restarting the session. Status is derived from the process lifecycle rather
than a separate listener probe.
