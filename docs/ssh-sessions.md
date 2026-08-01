# SSH Sessions

## Backend

CumaSSH launches the platform ssh executable inside a pseudo-terminal. This
keeps the familiar OpenSSH behavior intact: SSH agents, known-host checks, key
and password prompts, and the per-user OpenSSH config are all handled the same
way as in a normal terminal session.

## Sessions

Opening a profile starts an interactive SSH session in a terminal tab. The
session can be resized, closed, and switched between tabs. Terminal output is
parsed for display, and a scrollback history is kept per session.

Each session has a state: connecting, connected, reconnecting, closing,
exited, or failed. The status bar shows the current state.

## Forward-only sessions

Starting a session from the forwarding panel launches a tunnel-only ssh
process instead of a terminal tab. These hidden sessions keep the profile's
forwarding rules active and reconnect automatically until stopped.

## Reconnect

When a session ends unexpectedly, CumaSSH may schedule an automatic retry
according to the profile's policy. A successful remote exit or an intentional
close does not trigger a retry. A pending retry can be cancelled, and a manual
reconnect starts immediately and reuses the existing tab and screen content.
Pressing Enter on a profile that already has a disconnected session reconnects
that tab instead of creating a new one.

## Reserved keys while a session is focused

While an SSH session owns the keyboard, typed text and most keys are sent to
the remote process. A small set of local shortcuts remains available:

- Ctrl-G returns focus to the profiles list.
- Ctrl-B hides or shows the sidebar.
- Ctrl-W closes the active session.
- Alt-O opens the session switcher.
- Alt-E and Alt-D edit or delete the selected profile.
- Alt-P and Alt-H return focus to profiles.
- Alt-F focuses the forwarding panel.
- The Alt arrow keys move between sessions, and Alt-PageUp, PageDown, Up,
  Down, Home, and End scroll the terminal history.
- Ctrl-T opens a one-key local command prefix for terminals that cannot emit
  Alt chords. The following key is interpreted locally instead of being sent
  to the remote process; pressing Ctrl-T twice sends a literal Ctrl-T.

## Scrollback

Terminal history is kept in memory per session, up to ten thousand rows. The
mouse wheel and trackpad scrolling adjust the scrollback offset of the active
session when no modal is open.
