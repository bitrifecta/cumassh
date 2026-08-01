# Diagnostics and Command Palette

## Command palette

Press the colon key to open the command palette. Type to filter the commands,
use the arrow keys to move the selection, press Enter to run the selected
command, and press Escape to close. The palette offers help, profile search,
profile creation, the forwarding panel, diagnostics, SSH config import, and
quit.

While a live SSH session has focus, its input is still sent to the remote
process.

## Diagnostics view

Press X to open diagnostics. It shows the backend in use, the config file
location and load state, profile, session, and forwarding counts, the active
session state, and a list of recent events.

Recent events are kept in memory only and are sanitized before display.
Values shaped like passwords, passphrases, secrets, tokens, private keys, and
identity-agent material are redacted. The app never logs full environment
data or key contents.

## Quit confirmation

Quitting asks for confirmation when any session is still open. Confirm with Y
or cancel with N or Escape. While a session has focus, the interrupt key is
sent to the remote process rather than closing the app.
