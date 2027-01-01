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

All of this works with the mouse as well. The menu bar contains the most
important actions. To open it with the keyboard, press `F10`. You can also read
this guide in promptpad, with *Help → User Guide*.

## Navigate and Edit

promptpad is always in one of two modes. The status bar shows which one by
name:

- **Navigate**: single keys are commands, for example `d` to duplicate a
  prompt.
- **Edit**: you are typing into a text. The mode in the status bar, the frame
  of the text and the edge of the window turn teal.

`Enter` or a click into a text starts editing, and `Esc` stops it.

![A prompt with a teal frame and styled Markdown while it is edited][edit]

## Markdown

You write prompts in Markdown, and promptpad styles it while you type:
headings are larger, `**bold**` is bold and `*italic*` is italic, code is on a
grey background, and list markers, quotes and links stand out. The `**`, `#`
and other marks stay in the text, only dimmed. Links are not clickable.

In a list, `Enter` starts the next item, with the next number or an empty
`- [ ]` box. `Enter` on an empty item ends the list. `Tab` moves an item in
under the one above, and `Shift+Tab` moves it back out. In a list, `Tab`
stays in the text even when the item cannot move. Press `Esc` first to leave
the text. Outside a list, `Enter` is a plain new line and `Tab` switches
between buckets and prompts as usual.

Copying gives you the text exactly as you typed it, marks included, so your
agent gets plain Markdown.

## Quick Capture

Press `Ctrl+Shift+Space` in any application to open a small window on top of
your work:

![The quick capture window with a bucket and a text field][capture]

Type the prompt and press `Ctrl+Enter` to save it. It goes into the bucket shown
at the top, which is the one that you used last. Press `Ctrl+Tab` to choose
the next bucket, or `Ctrl+Shift+Tab` for the previous one. The cursor stays in
the text.

The text is Markdown, and the keys for lists work as in the main window (see
"Markdown" above). Outside a list, `Shift+Tab` moves to the list of buckets.

`Esc` closes the window without saving, also in the middle of a list. The text
is still there the next time, until you save it or quit promptpad.

Quick capture only works while promptpad is running. For this reason, closing
the main window, with its button or with `Esc`, does not quit it. Press
`Ctrl+Alt+P` to get the window back. To quit, choose *File → Quit* or use the
menu of the icon in the system tray.

## Changing the Order

Press `Alt+↑` or `Alt+↓` to move a prompt. You can also drag it with the mouse.

## Collapsing Prompts

To scan a long bucket, press `Space` to collapse the prompt that has the focus
so that only its title shows. Press it again to expand the prompt.
`Shift+Space` collapses all prompts of the bucket, or expands them all if they
are all collapsed already. The small arrow on a prompt does the same with the
mouse.

promptpad remembers which prompts are collapsed. Editing a collapsed prompt
expands it. Copying and duplicating always use the full text.

## Searching

Press `Ctrl+K` or choose *Edit → Search Prompts* to search the prompts of all
buckets. Type a part of the text. Upper and lower case don't matter. Each
prompt that contains it shows with its title, its bucket and the text around
the first match:

![The search for “test” with four prompts from four buckets][search]

Press `↑` or `↓` to choose a prompt and `Enter` to open it in its bucket, or
click it. `Esc` closes the search and takes you back to where you were.
`Ctrl+K` does not work while you edit a text: press `Esc` first, or use the
menu.

Deleted prompts and buckets are not searched.

## Renaming a Bucket

Press `F2` in the list of buckets, or choose *Edit → Rename Bucket*. `Enter`
saves the new name, and `Esc` keeps the old one.

## Deleting and Undoing

Press `x` to delete the prompt or the bucket that has the focus. A bucket with
prompts in it asks first, because they are deleted with it:

![The question before a bucket with four prompts is deleted][delete]

`u` undoes the last change, and pressing it again goes back further. This
covers deletes, moves, renames, duplicates and new prompts. The list of changes
is forgotten when you quit promptpad.

> **Note:** Deleted prompts and buckets are only hidden. Their text stays in the
> data folder, so don't rely on this to get rid of a password.

## Settings

Press `Ctrl+,` or choose *File → Settings*. Changes apply immediately.

![The settings with the shortcuts, the storage folder and updates][settings]

**Shortcuts in all applications**: press the button with the current keys, then
the new ones. A shortcut needs at least `Ctrl`, `Alt` or the Windows key
(`Super`), except for the function keys. "Turn off" gives the keys back to other
applications.

**Storage folder**: this is where your prompts are kept. What happens with
another folder depends on what is in it:

- An *empty* folder gets a copy of your data. The old folder stays where it is
  as a backup. You can delete it once you have seen that everything arrived.
- A folder which already contains promptpad data is opened as it is. Nothing is
  copied, and your previous data stays in the old folder.
- Any other folder is refused, so that your files don't get mixed up.

You can put the folder on a disk that is not always connected. If it is missing
when promptpad starts, promptpad says so and lets you try again.

A later version of promptpad may store the data in another format. An older
version then refuses to open it, because it could lose something when saving.
Install the newer version again in this case.

> **Warning:** If the folder is synchronised between computers, only run
> promptpad on one of them at a time. Otherwise, one computer may overwrite the
> changes of the other.

**New versions**: on start, promptpad asks GitHub whether a newer version is
out, test versions included. If there is one, the status bar says so, for
example "promptpad 2027.1.2 is available". Click it, or reach it with `Tab`,
to open its page in your browser. The settings have the same button. Nothing
is installed for you, and none of your data goes with the request. Clear
"Check for new versions on start" to turn this off.

## Where Is My Data?

The settings show the folder and let you copy its path. Each bucket is one JSON
file in the `buckets` folder. To back up your prompts, copy the whole folder.

## All Shortcuts

Press `?` to see this list in the application. On macOS, use `Cmd` in place of
`Ctrl`, except for the two which work in any application. You can change those
two in the settings.

| Keys | Action |
|---|---|
| **Everywhere** | |
| `Ctrl+Shift+Space` | Quick capture, from any application |
| `Ctrl+Alt+P` | Show promptpad, from any application |
| `Tab` | Switch between buckets and prompts |
| `F10` | Open the menu |
| `Ctrl+,` | Settings |
| `Ctrl+N` | New prompt, also while editing |
| `Ctrl+K` | Search the prompts of all buckets |
| `u` or `Ctrl+Z` | Undo deletes, moves, renames, duplicates and new prompts |
| `U` or `Ctrl+Shift+Z` | Redo |
| `?` or `F1` | Show the shortcuts |
| `Esc` | Close the window; promptpad keeps running |
| **Prompts** | |
| `↑` `↓` or `k` `j` | Previous / next prompt |
| `Home` / `End` | First / last prompt |
| `Enter` | Edit |
| `c`, `y` or `Ctrl+C` | Copy to the clipboard |
| `Space` | Collapse or expand the prompt |
| `Shift+Space` | Collapse all prompts, or expand all if all are collapsed |
| `d` | Duplicate, and edit the copy |
| `n` | New prompt (it goes away again if left empty) |
| `x` or `Del` | Delete |
| `Alt+↑` `Alt+↓` or `K` `J` | Move the prompt up / down |
| `←` or `h` | Go to the buckets |
| **Buckets** | |
| `↑` `↓` or `k` `j` | Open the previous / next bucket |
| `Enter`, `→` or `l` | Go to the prompts |
| `n` | New bucket |
| `F2` | Rename the bucket |
| `x` or `Del` | Delete the bucket and its prompts |
| **While editing** | |
| `Esc` or `Ctrl+Enter` | Stop editing; the text is saved |
| `Enter` in a list | Next item; on an empty item, end the list |
| `Tab` / `Shift+Tab` in a list | Move the item in / out |
| `Ctrl+Z` | Undo typing |
| `Ctrl+Shift+Z` | Redo typing |

## Known Limits

- On Linux with Wayland, the shortcuts for all applications depend on the
  desktop. They work with KDE. Others may not pass the keys on.
- If a new shortcut does nothing although promptpad accepted it, your desktop
  probably uses the same keys.
- On Linux, the first key you press after opening the menu with `Alt` and a
  letter may get lost. This is a bug in WebKitGTK, which draws the window. `F10`
  is not affected.
- There is no sync between computers.

[main]: images/main-window.png
[capture]: images/quick-capture.png
[edit]: images/edit-mode.png
[search]: images/search.png
[delete]: images/delete-bucket.png
[settings]: images/settings.png
[releases]: https://github.com/exhuma/promptpad/releases
