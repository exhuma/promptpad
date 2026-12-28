# promptpad User Guide

promptpad is a scratchpad for the prompts you want to give to a coding agent.
You collect them while the agent is still busy, and copy them over one by one
when it is ready.

![The main window with buckets on the left and prompts on the right][main]

Prompts live in "buckets", for example one per project. Everything stays on
your computer. There is no account and no server.

## Installing

Download the file for your system from the [releases page][releases]:

- **Windows**: the file ending in `-setup.exe`. There is also an `.msi`, if you
  prefer that.
- **Debian and Ubuntu**: the `.deb` file. Install it with
  `sudo apt install ./<file>.deb`.
- **Fedora and openSUSE**: the `.rpm` file.
- **Other Linux systems**: the `.AppImage` file. Make it executable, then run
  it.
- **macOS**: the `.dmg` file.

The installers are not signed, so Windows and macOS may warn you about an
unknown publisher. The Windows version number also looks a bit different
(`26.9.29000` for `2026.9.29`), because Windows installers don't accept a year
as first number.

At the time of this writing, promptpad is mainly used on Linux. The Windows and
macOS versions are built automatically, but have not been tested by hand.

## Your First Prompt

1. Start promptpad and press `n`. Type a name for the bucket and press `Enter`.
2. Press `→` to go to the prompts, then `n` for a new prompt.
3. Type the text and press `Esc` when you are done. It is saved while you type.
4. Press `c` to copy the prompt, and paste it into your agent.

All of this works with the mouse as well.

## Quick Capture

Press `Ctrl+Shift+Space` in any application to open a small window on top of
your work:

![The quick capture window with a bucket and a text field][capture]

Type the prompt and press `Ctrl+Enter` to save it. It goes into the bucket shown
at the top, which is the one that you used last. Press `Shift+Tab` to choose
another one.

`Esc` closes the window without saving. The text is still there the next time,
until you save it or quit promptpad.

Quick capture only works while promptpad is running. For this reason, closing
the main window does not quit it. To quit, use the menu of the icon in the
system tray.

## Navigate and Edit

promptpad is always in one of two modes. The status bar shows which one by name
and colour:

- **Navigate** (green): single keys are commands, for example `d` to duplicate
  a prompt.
- **Edit** (amber): you are typing into a text.

`Enter` or a click into a text starts editing, and `Esc` stops it.

![A prompt with an amber frame while it is edited][edit]

## Changing the Order

Press `Alt+↑` or `Alt+↓` to move a prompt. You can also drag it with the mouse.

## Deleting and Undoing

Press `x` to delete the prompt or the bucket that has the focus. A bucket with
prompts in it asks first, because they are deleted with it:

![The question before a bucket with three prompts is deleted][delete]

`u` undoes the last change, and pressing it again goes back further. This
covers deletes, moves, duplicates and new prompts. The list of changes is
forgotten when you quit promptpad.

> **Note:** Deleted prompts and buckets are only hidden. Their text stays in the
> data folder, so don't rely on this to get rid of a password.

## All Shortcuts

Press `?` to see this list in the application. On macOS, use `Cmd` in place of
`Ctrl`, except for quick capture.

| Keys | Action |
|---|---|
| **Everywhere** | |
| `Ctrl+Shift+Space` | Quick capture, from any application |
| `Tab` / `Shift+Tab` | Next / previous area: buckets, prompts, status bar |
| `Ctrl+N` | New prompt, also while editing |
| `u` or `Ctrl+Z` | Undo deletes, moves, duplicates and new prompts |
| `U` or `Ctrl+Shift+Z` | Redo |
| `?` or `F1` | Show the shortcuts |
| **Prompts** | |
| `↑` `↓` or `k` `j` | Previous / next prompt |
| `Home` / `End` | First / last prompt |
| `Enter` | Edit |
| `c`, `y` or `Ctrl+C` | Copy to the clipboard |
| `d` | Duplicate, and edit the copy |
| `n` | New prompt (it goes away again if left empty) |
| `x` or `Del` | Delete |
| `Alt+↑` `Alt+↓` or `K` `J` | Move the prompt up / down |
| `←` or `h` | Go to the buckets |
| **Buckets** | |
| `↑` `↓` or `k` `j` | Open the previous / next bucket |
| `Enter`, `→` or `l` | Go to the prompts |
| `n` | New bucket |
| `x` or `Del` | Delete the bucket and its prompts |
| **While editing** | |
| `Esc` or `Ctrl+Enter` | Stop editing |
| `Ctrl+Z` | Undo typing |

## Where Is My Data?

The disk icon in the status bar shows the folder. Press it to copy the path.
Each bucket is one JSON file in the `buckets` folder. To back up your prompts,
copy the whole folder.

## Known Limits

- Starting promptpad a second time while it is running fails, because the
  first one already owns the quick capture shortcut. Open the main window from
  the tray icon instead.
- The quick capture shortcut can't be changed. promptpad also doesn't start if
  another application already uses it.
- Buckets can't be renamed.
- There is no search and no sync between computers.

[main]: images/main-window.png
[capture]: images/quick-capture.png
[edit]: images/edit-mode.png
[delete]: images/delete-bucket.png
[releases]: https://github.com/exhuma/promptpad/releases
