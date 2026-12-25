#!/bin/sh
# Turn on the desktop integration you choose, for this user only.
#
#   setup.sh [--default] [--show-in-folder] [--dialogs]   turn features on (no flags: all)
#   setup.sh --remove                                     turn everything off again
#
# The app runs this from its setup prompt; it can also be run from the repository after
# `cargo build --release -p fm_app`. WINDOWSTYLE_SOURCE_BIN and WINDOWSTYLE_ASSETS override
# where the program and its companion files come from.
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
SOURCE_BIN=${WINDOWSTYLE_SOURCE_BIN:-$HERE/../target/release/file-manager}
ASSETS=${WINDOWSTYLE_ASSETS:-$HERE}
ICON=$ASSETS/Desktop-icon.svg
[ -f "$ICON" ] || ICON=$HERE/../assets/Desktop-icon.svg
DATA=${XDG_DATA_HOME:-$HOME/.local/share}
CONFIG=${XDG_CONFIG_HOME:-$HOME/.config}
BIN=$HOME/.local/bin/windowstyle-file-manager
LIB=$HOME/.local/lib/windowstyle
SERVICE=$LIB/windowstyle-dbus.py
PORTAL_FILE=/usr/share/xdg-desktop-portal/portals/windowstyle.portal
PREVIOUS=$LIB/previous-default

WANT_DEFAULT=0 WANT_SHOW=0 WANT_DIALOGS=0 REMOVE=0
[ $# -gt 0 ] || set -- --default --show-in-folder --dialogs
for arg in "$@"; do
    case $arg in
        --default) WANT_DEFAULT=1 ;;
        --show-in-folder) WANT_SHOW=1 ;;
        --dialogs) WANT_DIALOGS=1 ;;
        --remove) REMOVE=1 ;;
        *) echo "Unknown option: $arg" >&2; exit 2 ;;
    esac
done

# Ask for administrator rights with a graphical prompt when there is one.
as_root() {
    if command -v pkexec >/dev/null 2>&1; then
        pkexec "$@"
    elif [ -t 0 ]; then
        sudo "$@"
    else
        echo "Administrator rights are needed: install polkit (pkexec), or run setup.sh in a terminal." >&2
        return 1
    fi
}

reload_services() {
    pkill -f windowstyle-dbus.py 2>/dev/null || true
    command -v dbus-update-activation-environment >/dev/null 2>&1 &&
        dbus-update-activation-environment --systemd WAYLAND_DISPLAY DISPLAY XDG_CURRENT_DESKTOP || true
    busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ReloadConfig >/dev/null 2>&1 || true
    systemctl --user restart xdg-desktop-portal.service 2>/dev/null || true
}

if [ "$REMOVE" = 1 ]; then
    rm -f "$DATA/dbus-1/services/org.freedesktop.FileManager1.service" \
          "$DATA/dbus-1/services/org.freedesktop.impl.portal.desktop.windowstyle.service"
    if [ -s "$PREVIOUS" ]; then
        xdg-mime default "$(cat "$PREVIOUS")" inode/directory
    fi
    # Drop only our own line; other portal settings stay.
    for file in "$CONFIG"/xdg-desktop-portal/*portals.conf; do
        [ -f "$file" ] && sed -i '/^org\.freedesktop\.impl\.portal\.FileChooser=windowstyle$/d' "$file"
    done
    [ ! -f "$PORTAL_FILE" ] || as_root rm -f "$PORTAL_FILE"
    reload_services
    echo "Windowstyle desktop integration turned off."
    exit 0
fi

if [ "$WANT_SHOW" = 1 ] || [ "$WANT_DIALOGS" = 1 ]; then
    python3 -c 'from gi.repository import Gio' 2>/dev/null || {
        echo "PyGObject is required (python3-gi on Debian/Ubuntu, python-gobject on Arch)." >&2
        exit 1
    }
fi

[ "$SOURCE_BIN" -ef "$BIN" ] || install -Dm755 "$SOURCE_BIN" "$BIN"
install -Dm755 "$ASSETS/windowstyle-dbus.py" "$SERVICE"
install -Dm644 "$ICON" "$DATA/icons/hicolor/scalable/apps/file-manager.svg"

mkdir -p "$DATA/applications" "$DATA/dbus-1/services"
cat > "$DATA/applications/windowstyle-file-manager.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Windowstyle File Manager
Comment=Windows 10-style file manager for Linux
Exec="$BIN" %U
TryExec=$BIN
Icon=file-manager
Terminal=false
Categories=Utility;FileManager;
MimeType=inode/directory;
Actions=setup;

[Desktop Action setup]
Name=Set up Windowstyle
Exec="$BIN" --setup
EOF

write_service() {
    cat > "$DATA/dbus-1/services/$1.service" <<EOF
[D-BUS Service]
Name=$1
Exec=/usr/bin/env "WINDOWSTYLE_BIN=$BIN" python3 "$SERVICE" $2
EOF
}

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$DATA/applications" || true
if [ "$WANT_DEFAULT" = 1 ]; then
    current=$(xdg-mime query default inode/directory 2>/dev/null || true)
    if [ -n "$current" ] && [ "$current" != windowstyle-file-manager.desktop ]; then
        printf '%s\n' "$current" > "$PREVIOUS"
    fi
    xdg-mime default windowstyle-file-manager.desktop inode/directory
fi

if [ "$WANT_SHOW" = 1 ]; then
    write_service org.freedesktop.FileManager1 --file-manager
    # Stop a file manager that currently holds the name.
    nautilus -q >/dev/null 2>&1 || true
fi

if [ "$WANT_DIALOGS" = 1 ]; then
write_service org.freedesktop.impl.portal.desktop.windowstyle --portal

# The portal description belongs in the system directory (the only step needing sudo).
PORTAL=$(mktemp)
cat > "$PORTAL" <<EOF
[portal]
DBusName=org.freedesktop.impl.portal.desktop.windowstyle
Interfaces=org.freedesktop.impl.portal.FileChooser
EOF
chmod 644 "$PORTAL"
as_root install -Dm644 "$PORTAL" "$PORTAL_FILE"
rm -f "$PORTAL"

# Choose it for file dialogs, keeping every other portal setting as it is now.
CONFIG="$CONFIG" DATA="$DATA" python3 - <<'PY'
import configparser, os, shutil

config, data = os.environ["CONFIG"], os.environ["DATA"]
desktops = [d.lower() for d in os.environ.get("XDG_CURRENT_DESKTOP", "").split(":") if d]
names = [f"{d}-portals.conf" for d in desktops] + ["portals.conf"]
dirs = ([config]
        + os.environ.get("XDG_CONFIG_DIRS", "/etc/xdg").split(":")
        + ["/etc", data]
        + os.environ.get("XDG_DATA_DIRS", "/usr/local/share:/usr/share").split(":")
        + ["/usr/share"])
current = next((p for p in (os.path.join(d, "xdg-desktop-portal", n)
                            for d in dirs for n in names) if os.path.isfile(p)), None)

parser = configparser.ConfigParser(interpolation=None)
parser.optionxform = str
if current:
    parser.read(current)
if not parser.has_section("preferred"):
    parser.add_section("preferred")
    parser.set("preferred", "default", "*")
parser.set("preferred", "org.freedesktop.impl.portal.FileChooser", "windowstyle")

target = os.path.join(config, "xdg-desktop-portal", names[0])
os.makedirs(os.path.dirname(target), exist_ok=True)
if os.path.isfile(target) and not os.path.exists(target + ".bak"):
    shutil.copy2(target, target + ".bak")
with open(target, "w") as handle:
    parser.write(handle, space_around_delimiters=False)
print("Wrote", target)
PY

fi

reload_services
echo "Done. Log out and back in if something does not change."
