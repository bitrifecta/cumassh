# Reconnect Lifecycle

## Policy

Reconnect behavior is configured per profile. Auto reconnect is off by
default. When enabled, the policy defines a maximum number of attempts, an
initial delay, a maximum delay, and a backoff multiplier. Leaving the attempt
limit empty means unlimited retries.

Each retry waits the initial delay, then doubles after each failed attempt,
never exceeding the maximum delay.

## When reconnect happens

A session reconnects automatically when it ends unexpectedly or the backend
reports an error, provided the profile allows it. Reconnect is not scheduled
after a successful remote exit, an intentional close, or once the attempt
limit is reached.

Forwarding-only sessions are the exception. They always schedule reconnects
while ant-ssh is running, even with auto reconnect disabled, unless they are
stopped manually from the forwarding panel.

## What happens during reconnect

The existing tab and its terminal output stay visible. The application
schedules the next attempt, marks the session as reconnecting, and starts a
new connection under the same session when the delay elapses. Forwarding
status follows the same cycle.

## Manual reconnect

Press R while a stopped or failed session is focused to reconnect immediately.
Manual reconnect reuses the existing session and screen and resets the attempt
counter. Pressing Enter on a profile that already has a disconnected session
reconnects that tab instead of creating a new one.

## Cancel

Press Escape while a reconnect is pending to stop it. The session is marked
failed, its output remains visible, and it can be reconnected manually later.

## Limits

Authentication and host-key failures are not classified separately yet, so
they follow the normal retry policy. Countdowns are approximate.
