<div align="center">

<h1>Windowstyle File Manager</h1>

<p><strong>The Windows 10 Explorer experience, native on Linux.</strong></p>

<p>
A fast, lightweight file manager with the ribbon, breadcrumb bar and layout you already know,<br>
built for Linux desktops and careful with your disk.
</p>

<p>
<img alt="Platform" src="https://img.shields.io/badge/platform-Linux%20x86--64-1f2328?style=flat-square">
<img alt="Display server" src="https://img.shields.io/badge/display-X11%20%7C%20Wayland-1f2328?style=flat-square">
<img alt="Built with Rust" src="https://img.shields.io/badge/built%20with-Rust-1f2328?style=flat-square">
<img alt="License" src="https://img.shields.io/badge/license-MIT-1f2328?style=flat-square">
</p>

<p>
<a href="#features">Features</a> &nbsp;·&nbsp;
<a href="#download-and-run">Download</a> &nbsp;·&nbsp;
<a href="#keyboard-shortcuts">Shortcuts</a> &nbsp;·&nbsp;
<a href="#configuration">Configuration</a>
</p>

</div>

---

## Overview

If you moved from Windows to Linux and miss File Explorer, Windowstyle is built for you. It recreates the Windows 10 ribbon-style Explorer: the same tabs, the same commands, the same keyboard shortcuts and the same way of working.

It runs natively on Linux, shares your desktop's own Trash, and is designed to be gentle on your SSD. There is no background index database and very few disk writes.

<table>
<tr>
<td width="33%" valign="top">

**Familiar**<br>
Ribbon tabs, breadcrumb navigation, eight view modes and the shortcuts you already know.

</td>
<td width="33%" valign="top">

**Native**<br>
A single executable for X11 and Wayland. Integrates with the standard Linux Trash.

</td>
<td width="33%" valign="top">

**Efficient**<br>
Listings and search live in memory. State is saved as one small text file, and only when something changed.

</td>
</tr>
</table>

![Windowstyle main window](screenshots/main-window.png)

![Windowstyle screenshot](screenshots/screenshot2.png)

<h3 align="center">File-Picker with WordCraft Window Open</h3>

![File-Picker with WordCraft Window Open](screenshots/screenshot3.png)

---

## Features

### Ribbon Interface

| | |
|---|---|
| **Tabs** | File, Home, Share and View, with commands grouped as in Windows 10 |
| **Contextual tabs** | Appear for drives, pictures, applications, compressed files and media |
| **Display modes** | Expanded, tabs only, or fully hidden with auto-show |
| **Quick Access Toolbar** | Customizable, placed above or below the ribbon |
| **Key tips** | Press Alt to navigate the ribbon entirely from the keyboard |
| **Adaptive layout** | Ribbon groups collapse into drop-downs when the window narrows |
| **Title bar** | Optional custom title bar with its own minimize, maximize and close buttons |

### Navigation

- **Breadcrumb address bar.** Click any segment, open a sub-folder drop-down from its arrow, or click to type a path.
- **Back, Forward and Up**, with a recent-locations history.
- **Navigation pane** with Quick Access, your standard folders (Desktop, Downloads, Documents, Pictures and more) and This PC.
- **Pin any folder** to Quick Access.
- **Quick Access as a history view.** Opening Quick Access shows your 16 most recently visited folders as large icons in two tidy rows of eight, with your 30 most recently opened files listed right underneath. The folder icons resize with the window, so it is always eight across and two rows tall, and the file list always starts directly below them.
- **Lazy folder tree.** Branches load as you open them, so large drives stay responsive.

### Views

Eight layouts are available: **Extra large icons, Large icons, Medium icons, Small icons, List, Details, Tiles** and **Content**.

- Resizable, sortable columns with a column chooser
- Grouping by name, date modified, type or size, with collapsible group headers
- Each folder can remember its own view, sort order and grouping
- Toggles for hidden items, file name extensions and item check boxes
- Optional Preview pane and Details pane

### Thumbnails

- Real thumbnails for **images and videos**, generated only for items currently on screen
- Video thumbnails use `ffmpeg` when it is installed
- Disk cache capped at roughly 2 GiB, with the oldest entries removed first
- **Audit thumbnails** produces a read-only report of missing, stale, corrupt, unsupported or unreadable entries
- **Generate missing thumbnails** is a separate, explicit action

### File Operations

- Copy, Cut, Paste, Move to, Copy to, Rename and Delete
- New folder and New text file
- Paste shortcut and New shortcut (symbolic links)
- **Name conflict handling.** Choose to replace or keep both.
- **Undo and Redo** for file operations
- **Drag and drop** onto folders and navigation pane entries
- Inline rename with the name pre-selected, type-ahead find and rubber-band selection
- Select all, select none and invert selection
- Copy path, name, folder path or file URL to the clipboard
- Files copied in the manager can be pasted into other applications
- **Open with…** is available from the file context menu to choose an application for a selected item
- **Opens files the way your desktop does.** Double-click, Play and *Open with → Default* use your system's default application for each file type (the same one `xdg-open` would pick), with sensible fallbacks if it is missing. An application you chose with "Remember my choice" still takes priority.
- **Edit** opens the file in your default text editor, so it works even if your `$EDITOR` is a terminal editor
- Executable files have contextual **Run** and **Run in terminal** actions

### Contextual File Commands

The contextual ribbon exposes commands based on the selected item type:

- **Applications and executable files:** the Manage tab exposes **Run as administrator** alongside executable-specific actions.
- **Pictures:** the Manage tab exposes **Rotate left**, **Rotate right**, **Slide show** and **Set as background**.
- **Share tab:** includes **Share**, **E-mail**, **Zip**, **Print** and **Permissions** commands.

These commands are shown only where the selected item type or current context supports them. See **Work in Progress** for commands that are not yet functional in the current host.

### Permissions

The Share tab's **Permissions** command opens a dialog with owner-permission choices:

- **Read only**
- **Write only**
- **Read & write**
- **Executable (read & run)**

The dialog identifies these as owner permissions; the choices do not grant permissions to the group or other users.

### Trash

Windowstyle follows the freedesktop.org Trash specification, so its trash is shared with GNOME, KDE, Thunar and other compliant file managers.

- Restore items, empty the trash, or delete permanently with confirmation
- Works across drives, using a trash folder on each filesystem
- Restoring never overwrites an existing file

### Archives

<table>
<tr>
<th align="left" width="160">Compress to</th>
<td>ZIP &nbsp;·&nbsp; TAR &nbsp;·&nbsp; TAR.GZ &nbsp;·&nbsp; TAR.XZ &nbsp;·&nbsp; TAR.BZ2 &nbsp;·&nbsp; TAR.ZST &nbsp;·&nbsp; 7Z</td>
</tr>
<tr>
<th align="left">Extract</th>
<td>To a folder, or directly into the current folder with Extract here</td>
</tr>
<tr>
<th align="left">Options</th>
<td>Adjustable compression level and password protection for ZIP and 7Z (AES-256 ZIP requires 7-Zip)</td>
</tr>
<tr>
<th align="left">Also supports</th>
<td>Password-protected archives with a password prompt, single-file GZ, XZ, BZ2 and ZST files, and RAR archives when <code>unrar</code> is installed</td>
</tr>
</table>

### Search

- Live **filter-as-you-type** in the current folder
- Search across the current folder and all of its subfolders
- **Fast search** through the system's `plocate` database. Folders on tmpfs are walked directly, and `find` is used when `plocate` is missing or finds nothing. Results list folders first, then shallow levels first. Caches (`.cache`, `node_modules`, `.git`, ...) are skipped, and bulky application data (`.var`, browser profiles, ...) is skipped unless "Search app data" is on. `.config` and `.local` stay searchable. Search runs as you type.
- **Never stops too early.** A search keeps widening until it has at least 28 results, so a short word like `kokoro` is no longer limited to the one folder with that name. It goes in this order: the current folder (`plocate`, then `find`), then deeper levels from the index, then `find` inside the folders you listed as `find_allowed_depth_path` (see Configuration). Once 28 results are found it stops, so searches stay quick.
- **Wildcards.** Type `*` to stand for "anything in between". For example, `levi*mkv` finds `15.Structuralism Levi Strauss (1080p).mkv`. Without a `*`, the text simply has to appear somewhere in the name. To search for a real `*` character, type `\*`. Matching ignores upper and lower case, and `?` is treated as a normal character.
- **Search settings are one click away.** **View → Options** opens `search_paths.conf` straight in your default text editor.

### Properties

A Properties window shows size, size on disk, contents, timestamps and permissions. Folder sizes are calculated in the background and can be cancelled.

Additional filesystem details include the owner UID and GID, hard-link count, inode number and numeric permission mode, alongside the symbolic permission string. Properties also exposes Hidden and Read-only attributes and timestamps for creation, last access and modification where available.

### Appearance

- Light and dark mode. Only the interface changes; images and videos are never tinted.
- More than 100 built-in vector icons that stay sharp at any size
- Replaceable icons: substitute any built-in icon with your own PNG
- Adjustable interface zoom
- Window size and position, columns, view and ribbon layout are remembered between sessions

### Everyday Tools

- **Open terminal here**, using your preferred terminal emulator
- **Edit** in your configured editor, or a common graphical editor
- **E-mail** the selected files with a configurable mail command
- **Open** files with your system's default application
- Frequent places and recent history in the File menu
- **Print** is available from the Share ribbon
- **This PC expanded** is an option in View → Preferences for controlling the initial This PC navigation-tree state

---

## Designed to Be Light

| Principle | What it means |
|---|---|
| **No own search index** | Search uses the system `plocate` database; directory listings live in RAM. |
| **Learns how you work** | Pins, frequently visited folders and your usual next folder are tracked in memory. |
| **Minimal writes** | State is saved to one small text file at shutdown, or after enough change and at least 30 minutes. Nothing is written if nothing changed. |
| **Safe shutdown** | State is saved on exit, before suspend or shutdown, and when the app receives a termination signal. |
| **Live updates** | The window refreshes when files change on disk. Rapid bursts of changes are combined to avoid flicker. |
| **On-demand thumbnails** | Created only for visible items, then saved to the disk cache so they are not generated again. |

---

## Desktop Integration

On first launch Windowstyle asks what it should do. Nothing changes unless you tick it:

- be the default file manager
- answer "Show in folder" requests (`org.freedesktop.FileManager1`)
- provide the Open / Save window through `xdg-desktop-portal`

Reopen the prompt with `windowstyle-file-manager --setup` (**Turn all off** undoes the integration). The last two need PyGObject. The Open / Save option installs one file under `/usr/share` and asks for your password through `pkexec`.

The same can be done from a terminal: `./integration/setup.sh [--default] [--show-in-folder] [--dialogs] [--remove]`.

Applications use the portal dialog only if they ask for it: for GTK 3 apps set `GTK_USE_PORTAL=1`; in Firefox set `widget.use-xdg-desktop-portal.file-picker` to `1`.

---

## Keyboard Shortcuts

Familiar Explorer shortcuts work as you would expect. A selection:

| Action | Shortcut |
|---|---|
| Select all | `Ctrl` `A` |
| Copy / Cut / Paste | `Ctrl` `C` / `Ctrl` `X` / `Ctrl` `V` |
| Undo / Redo | `Ctrl` `Z` / `Ctrl` `Y` |
| Rename | `F2` |
| Refresh | `F5` or `Ctrl` `R` |
| Delete / Delete permanently | `Del` / `Shift` `Del` |
| Properties | `Alt` `Enter` |
| Open selected item | `Ctrl` `Enter` |
| Back / Forward / Up | `Alt` `Left` / `Alt` `Right` / `Alt` `Up` |
| Edit the address | `Ctrl` `L`, `Alt` `D` or `F4` |
| Search | `Ctrl` `E`, `Ctrl` `F` or `F3` |
| New window | `Ctrl` `N` |
| New folder | `Ctrl` `Shift` `N` |
| New text file | `Ctrl` `Shift` `T` |
| Copy path | `Ctrl` `Shift` `C` |
| Copy file name(s) | `Ctrl` `Alt` `C` |
| Copy containing folder path | `Ctrl` `Alt` `Shift` `C` |
| Paste as shortcut | `Ctrl` `Shift` `V` |
| Clear selection | `Ctrl` `Shift` `A` |
| Invert selection | `Ctrl` `I` |
| Hidden items | `Ctrl` `H` |
| File name extensions | `Ctrl` `Shift` `H` |
| Switch view | `Ctrl` `Shift` `1` to `8` |
| Navigation pane | `Alt` `N` |
| Preview pane | `Alt` `P` |
| Minimize or expand the ribbon | `Ctrl` `F1` |
| Open terminal here | `Ctrl` `Alt` `T` |

The complete list is available inside the app.

---

## Download and Install

Windowstyle can be installed either from a prebuilt release or directly from the Git repository. The source-install command below builds the application and installs the executable, desktop launcher and SVG icon for the current user. It does not require `sudo`.

### Install directly from Git

**Requirements:** Git, the stable Rust toolchain (including Cargo), and a 64-bit x86-64 Linux desktop running X11 or Wayland with a working OpenGL driver.

Copy and run:

```bash
set -e

REPO="https://github.com/shlok2721-web/Windowstyle.git"
BUILD_DIR="$(mktemp -d)"
BIN_DIR="$HOME/.local/bin"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
APP_DIR="$DATA_DIR/applications"
ICON_DIR="$DATA_DIR/icons/hicolor/scalable/apps"
APP_NAME="windowstyle-file-manager"
APP="$BIN_DIR/$APP_NAME"

trap 'rm -rf "$BUILD_DIR"' EXIT

git clone --depth 1 "$REPO" "$BUILD_DIR/Windowstyle"
cd "$BUILD_DIR/Windowstyle"

cargo build --release --locked --package fm_app

install -d "$BIN_DIR" "$APP_DIR" "$ICON_DIR"
install -m 755 target/release/file-manager "$APP"
install -m 644 assets/Desktop-icon.svg "$ICON_DIR/file-manager.svg"

cat > "$APP_DIR/$APP_NAME.desktop" <<EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=Windowstyle File Manager
Comment=Windows 10-style file manager for Linux
Exec="$APP" %U
TryExec="$APP"
Icon=file-manager
Terminal=false
StartupNotify=true
Categories=Utility;FileManager;
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" || true
fi

printf '\nWindowstyle was installed successfully.\n'
printf 'Executable: %s\n' "$APP"
printf 'Desktop entry: %s\n' "$APP_DIR/$APP_NAME.desktop"
printf 'Icon: %s\n' "$ICON_DIR/file-manager.svg"
printf '\nIf ~/.local/bin is not already in your PATH, add it to your shell configuration.\n'
```

This installs the files in the standard per-user locations:

| Component | Install location |
|---|---|
| Executable | `~/.local/bin/windowstyle-file-manager` |
| Desktop entry | `~/.local/share/applications/windowstyle-file-manager.desktop` |
| Application icon | `~/.local/share/icons/hicolor/scalable/apps/file-manager.svg` |

If `XDG_DATA_HOME` is set, the desktop entry and icon are placed under that directory instead of `~/.local/share`. The launcher uses the installed executable's absolute path, so it does not depend on the desktop environment inheriting your shell's `PATH`.

After installation, Windowstyle should appear in your desktop environment's application launcher. The installed executable and desktop-entry file share the basename `windowstyle-file-manager` (the desktop entry adds the `.desktop` suffix). You can start it from a terminal with:

```bash
windowstyle-file-manager
```

### Build manually from an existing clone

If you have already cloned the repository, run these commands from its root directory:

```bash
cargo build --release --locked --package fm_app

install -Dm755 target/release/file-manager "$HOME/.local/bin/windowstyle-file-manager"

DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm644 assets/Desktop-icon.svg \\
    "$DATA_DIR/icons/hicolor/scalable/apps/file-manager.svg"

mkdir -p "$DATA_DIR/applications"
cat > "$DATA_DIR/applications/windowstyle-file-manager.desktop" <<EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=Windowstyle File Manager
Comment=Windows 10-style file manager for Linux
Exec="$HOME/.local/bin/windowstyle-file-manager" %U
TryExec="$HOME/.local/bin/windowstyle-file-manager"
Icon=file-manager
Terminal=false
StartupNotify=true
Categories=Utility;FileManager;
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$DATA_DIR/applications" || true
fi
```

### Download a prebuilt release

1. Download the Linux x86-64 archive from the [Releases](../../releases) page.
2. Extract the archive.
3. Run the `file-manager` executable.

The prebuilt archive is a portable build; use the Git installation command above if you want the executable, desktop entry and icon installed automatically.

### Requirements

- 64-bit (x86-64) Linux desktop running X11 or Wayland
- A working OpenGL driver
- For source installation: Git and the stable Rust toolchain

### Optional tools

Windowstyle works on its own. These tools enable additional features:

| Tool | Enables |
|---|---|
| `ffmpeg` | Video thumbnails |
| `7z`, `7zz` or `7za` | 7Z archives and AES-256 encrypted ZIP files |
| `zip` and `unzip` | ZIP creation and extraction |
| `unrar` | Extracting RAR archives |
| `tar` | TAR-based archives |
| A mail client | The E-mail command |
| `dbus-monitor` or `gdbus`, and `systemd-inhibit` | Saving state just before suspend or shutdown on systemd systems |

---

## Configuration

| Item | Location |
|---|---|
| Settings | `~/.config/file-manager/settings.toml` |
| Remembered layout and per-folder views | `~/.config/file-manager/session.toml` |
| Learned behavior | `~/.local/state/file-manager/behavior.txt` |
| Thumbnail cache | `~/.cache/file-manager/` |
| Custom icons | `~/.config/file-manager/icons/` |
| Search rules | `~/.config/file-manager/search_paths.conf` |

Standard XDG locations are respected if you have customized them.

`settings.toml` changes only when you change it: by hand (the running app re-reads it within a couple of seconds), or by an explicit action in the app such as a toggle or renaming a drive. Things the app tracks on its own while you browse (the layout and ribbon state kept by `view.remember` / `ribbon.remember`, and per-folder views) go to `session.toml` instead.

```toml
# Normal delete (Delete key, ribbon, context menu) moves items to the Trash.
# false: every delete is permanent (with a confirmation), including "Replace" on copy/move.
delete_moveto_trash = true

# Also write a drive's new name to the filesystem label when you rename it in the app
# (through udisks, no password for the local session; NTFS needs ntfs-3g and an unmounted drive).
drive-rename-on-disk = false

# Names shown for drives, keyed by filesystem UUID. Set with F2 on a drive in This PC.
[drive-names]
"1234-ABCD" = "Backup"
```

Drives that are connected but not mounted (found with `lsblk`) are listed under This PC; mounting one keeps the name it had.

<details>
<summary><strong>Search rules (<code>search_paths.conf</code>)</strong></summary>

<br>

Open it from **View → Options**. It is created with examples the first time. One rule per line; lines starting with `#` are comments. Paths may start with `~` or `$HOME`, and `--depth N` limits a rule to N levels (1 = the folder's own entries). Without `--depth`, a rule covers the whole folder tree.

```
allowed="~/.local/bin"
banned="/mnt/backup" --depth 3
find_allowed_depth_path="~/Documents"
find_allowed_depth_path="~/projects" --depth 6
```

- **`allowed`**: always searched, even if the folder is not in the `plocate` index or is normally skipped.
- **`banned`**: never searched (unless you search from inside it).
- **`find_allowed_depth_path`**: folders where `find` may be used to fill up a search that the index could not bring to 28 results. It runs last and only inside these folders, so the extra work stays where you choose. Add the places where new or unindexed files tend to appear.

Changes are picked up on the next search.

</details>

<details>
<summary><strong>Using your own icons</strong></summary>

<br>

On first launch, Windowstyle creates a placeholder for every icon in the icons folder, with names such as `Folder.png.inactive`.

To replace an icon, place a valid PNG in that file and rename it to remove the `.inactive` ending, for example `Folder.png`. Restart the application to load it. If a custom file is not a valid PNG, the built-in icon is used instead.

</details>

<details>
<summary><strong>Preferences and options</strong></summary>

<br>

- Dark mode and thumbnails can be toggled from the View menu and Preferences.
- **This PC expanded** is an option in View → Preferences related to the This PC branch state in the navigation pane.
- **View → Options** opens the search rules file (`search_paths.conf`) in your default text editor.
- The e-mail command can be set in the settings file.
- Set the `FM_WRITE_STATS` environment variable to `1` to print how many bytes the application writes to disk.

</details>

---

## Current Limitations

- Linux only
- English interface only
- Columns cannot yet be re-ordered by dragging
- The address bar does not auto-complete paths
- Ctrl and mouse wheel icon zoom is not available
- Long names in the navigation pane are clipped rather than scrolled
- Search covers the current folder and its subfolders. It keeps widening until at least 28 results exist: the current folder via `plocate` then `find`, then deeper levels via `plocate`, then `find` inside the `find_allowed_depth_path` folders of `search_paths.conf`, then "Not found". "Build index" opens a terminal running `sudo updatedb`.

---

## Intellectual Property and Third-Party Concerns

Windowstyle is an independent, community-developed file manager for Linux. It is not affiliated with, endorsed by, or sponsored by Microsoft.

The project aims to provide a familiar file-management experience for users transitioning from Windows to Linux. Certain interface elements or visual assets may resemble those found in other operating systems.

If you are a rights holder or an authorized representative and believe that any icon, image, visual asset, or other material distributed with Windowstyle infringes your intellectual property rights, please contact the repository owner through [GitHub Issues](https://github.com/shlok2721-web/Windowstyle/issues).

I take intellectual property concerns seriously and will review legitimate reports promptly. Where appropriate, disputed material will be removed or replaced to address the concern.

This statement does not claim ownership of third-party intellectual property, imply authorization to use third-party assets, or waive any rights available to their respective owners.

---

## License

Released under the [MIT License](LICENSE).

---

## Work in Progress

The following interface items were visible during testing but are not currently functional in the tested build/host:

- **Picture rotation:** selecting **Rotate left** displayed `RotateLeft is not available in this host`; the image remained unchanged. **Rotate right** is present in the ribbon, but its behavior was not independently verified.
- **Preview pane status:** when a PNG preview was rendered, the pane also displayed **“No preview available.”** The contradictory status message needs correction.

<div align="center">
<br>
<sub>Windowstyle File Manager. The Explorer you know, on the system you chose.</sub>
</div>
