# Keybindings

These are the keybindings implemented in the current TUI.

## Global

| Key | Action |
| --- | --- |
| `q` | Quit when no modal is open |
| `Ctrl-C` | Quit |
| `Ctrl-B` | Hide or show the profile sidebar |
| `?` | Open help |
| `F1` | Open help |
| `:` | Open command palette |
| `o` | Open session switcher when terminal input is not capturing keys |
| `E` | Edit selected profile from any non-terminal focus |
| `D` | Delete selected profile from any non-terminal focus after confirmation |
| `Alt-E` | Edit selected profile |
| `Alt-D` | Delete selected profile after confirmation |
| `x` | Open diagnostics |
| `i` | Preview `~/.ssh/config` import |
| `Tab` | Move focus to the next area |
| `Shift-Tab` | Move focus to the previous area |
| `f` | Focus the forwarding panel for the selected profile |

## Profile List

| Key | Action |
| --- | --- |
| `j` | Move selection down |
| `Down` | Move selection down |
| `k` | Move selection up |
| `Up` | Move selection up |
| `/` | Open profile search |
| `u` | Clear active search |
| `n` | Create profile |
| `a` | Add forwarding rule to selected profile |
| `e` | Edit selected profile |
| `E` | Edit selected profile |
| `d` | Delete selected profile after confirmation |
| `D` | Delete selected profile after confirmation |
| `s` | Start or stop the selected profile's hidden forwarding session |
| `Enter` | Start selected profile connection |

## Forwarding Panel

| Key | Action |
| --- | --- |
| `j` | Move forwarding rule selection down |
| `Down` | Move forwarding rule selection down |
| `k` | Move forwarding rule selection up |
| `Up` | Move forwarding rule selection up |
| `a` | Add forwarding rule |
| `e` | Edit selected forwarding rule |
| `d` | Delete selected forwarding rule after confirmation |
| `s` | Start or stop the selected profile's hidden forwarding session |
| `Enter` | Start or stop the selected profile's hidden forwarding session |
| `E` | Edit selected profile instead of selected forwarding rule |
| `D` | Delete selected profile instead of selected forwarding rule |

## Session Focus

When a live session is focused, normal text and terminal keys are sent to the remote PTY.

| Key | Action |
| --- | --- |
| Printable text | Send to active session |
| `Enter` | Send carriage return |
| `Backspace` | Send delete/backspace byte |
| Arrows | Send terminal cursor escape sequence |
| `Ctrl-C` | Send interrupt to the remote session |
| `Ctrl-G` | Return focus to profiles |
| `Ctrl-B` | Hide or show the profile sidebar |
| `Ctrl-W` | Close active session |
| `r` | Manually reconnect a stopped or reconnecting session |
| `Esc` | Cancel pending reconnect when the session is reconnecting |
| `Alt-O` | Open session switcher |
| `Alt-E` | Edit selected profile |
| `Alt-D` | Delete selected profile after confirmation |
| `Alt-P` or `Alt-H` | Return focus to profiles |
| `Alt-F` | Focus forwarding panel |
| `Alt-S` | Keep focus on sessions |
| `Alt-:` | Open command palette |
| `Alt-?` | Open help |
| `Alt-Left` | Previous session tab |
| `Alt-Right` | Next session tab |
| `Alt-PageUp` | Scroll terminal up one page |
| `Alt-PageDown` | Scroll terminal down one page |
| `Alt-Up` or `Alt-K` | Scroll terminal up one row |
| `Alt-Down` or `Alt-J` | Scroll terminal down one row |
| `Alt-Home` or `Alt-G` | Scroll to oldest retained terminal output |
| `Alt-End` or `Alt-Shift-G` | Return terminal to live output |
| Mouse wheel / trackpad scroll up | Scroll active terminal history up |
| Mouse wheel / trackpad scroll down | Scroll active terminal history down toward live output |

`Ctrl-T` opens a one-key local command prefix while a live session is focused. It remains as a fallback for terminals that do not emit `Alt` chords reliably. The next key is handled by CumaSSH instead of being sent to the remote PTY.

| Prefix Key | Action |
| --- | --- |
| `Ctrl-T`, then `Tab` | Move focus to the next area |
| `Ctrl-T`, then `Shift-Tab` | Move focus to the previous area |
| `Ctrl-T`, then `p` or `h` | Move focus to profiles |
| `Ctrl-T`, then `f` | Move focus to forwarding |
| `Ctrl-T`, then `o` | Open session switcher |
| `Ctrl-T`, then `s` | Keep focus on sessions |
| `Ctrl-T`, then `Left` or `[` | Previous session tab |
| `Ctrl-T`, then `Right` or `]` | Next session tab |
| `Ctrl-T`, then `PageUp` | Scroll terminal up one page |
| `Ctrl-T`, then `PageDown` | Scroll terminal down one page |
| `Ctrl-T`, then `Up` or `k` | Scroll terminal up one row |
| `Ctrl-T`, then `Down` or `j` | Scroll terminal down one row |
| `Ctrl-T`, then `Home` or `g` | Scroll to oldest retained terminal output |
| `Ctrl-T`, then `End` or `G` | Return terminal to live output |
| `Ctrl-T`, then `:` | Open command palette |
| `Ctrl-T`, then `?` | Open help |
| `Ctrl-T`, then `Esc` | Cancel local command prefix |
| `Ctrl-T`, then `Ctrl-T` | Send a literal `Ctrl-T` to the remote PTY |
| `Ctrl-T`, then `Ctrl-B` | Send a literal `Ctrl-B` to the remote PTY |

Mouse and trackpad scrolling is local to CumaSSH when no modal is open. It changes the active session's scrollback offset and does not send scroll escape sequences to the remote process.

## Session Switcher

The session switcher lists interactive terminal sessions only. Forwarding-only tunnel sessions are hidden from this modal and from terminal tabs.

| Key | Action |
| --- | --- |
| `Alt-O` | Open switcher while a live session is focused |
| `o` | Open switcher when a live session is not capturing input |
| `Ctrl-T`, then `o` | Open switcher while a live session is focused |
| `j` | Move selection down |
| `Down` | Move selection down |
| `Tab` | Move selection down |
| `k` | Move selection up |
| `Up` | Move selection up |
| `Shift-Tab` | Move selection up |
| `Enter` | Activate selected terminal session |
| `q` | Close switcher |
| `Esc` | Close switcher |

## Search Modal

| Key | Action |
| --- | --- |
| Printable text | Append to query |
| `Backspace` | Remove last query character |
| `Enter` | Close search and keep filter |
| `Esc` | Close search and keep filter |

## Command Palette

| Key | Action |
| --- | --- |
| Printable text | Filter commands |
| `Backspace` | Remove last query character |
| `Up` | Move command selection up |
| `Down` | Move command selection down |
| `Tab` | Move command selection down |
| `Shift-Tab` | Move command selection up |
| `Enter` | Run selected command |
| `Esc` | Close palette |

## Diagnostics Modal

| Key | Action |
| --- | --- |
| `q` | Close diagnostics |
| `Esc` | Close diagnostics |

## SSH Config Import Preview

| Key | Action |
| --- | --- |
| `Enter` | Import non-duplicate profiles |
| `i` | Import non-duplicate profiles |
| `q` | Cancel import |
| `Esc` | Cancel import |

## Profile Form

| Key | Action |
| --- | --- |
| Printable text | Edit current field |
| `Backspace` | Delete from current field |
| `Tab` | Move to next field |
| `Enter` | Move to next field |
| `Down` | Move to next field |
| `Shift-Tab` | Move to previous field |
| `Up` | Move to previous field |
| `Space` | Toggle auto reconnect when that field is active |
| `F2` | Save profile |
| `Ctrl-S` | Save profile |
| `Esc` | Cancel form |

Reconnect numeric fields use milliseconds for delays. Empty max attempts means unlimited attempts.

## Forwarding Form

| Key | Action |
| --- | --- |
| Printable text | Edit current field |
| `l` | Select local direction when direction is active |
| `r` | Select remote direction when direction is active |
| `d` | Select dynamic direction when direction is active |
| `Backspace` | Delete from current field |
| `Tab` | Move to next field |
| `Enter` | Move to next field |
| `Down` | Move to next field |
| `Shift-Tab` | Move to previous field |
| `Up` | Move to previous field |
| `Space` | Cycle forwarding direction when direction is active |
| `F2` | Save forwarding rule |
| `Ctrl-S` | Save forwarding rule |
| `Esc` | Cancel form |

## Delete Confirmation

| Key | Action |
| --- | --- |
| `y` | Confirm delete |
| `n` | Cancel delete |
| `Esc` | Cancel delete |

The same confirmation keys are used for forwarding rule deletion.

Quit confirmation uses the same `y`, `n`, and `Esc` pattern when active sessions are open.

## Help Modal

| Key | Action |
| --- | --- |
| `Esc` | Close modal |
| `q` | Close modal |
| `?` | Close modal |

## Design Notes

Terminal pass-through is the default while a live session is focused. New app-level shortcuts should use a small reserved set or a future prefix mode so remote shells and editors keep their expected bindings.
