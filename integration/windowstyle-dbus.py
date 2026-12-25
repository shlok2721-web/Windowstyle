#!/usr/bin/env python3
"""D-Bus glue that lets other applications use Windowstyle.

  org.freedesktop.FileManager1            "Show in folder" from browsers and other apps
  org.freedesktop.impl.portal.FileChooser Open / Save dialogs through xdg-desktop-portal

Needs PyGObject (python3-gi / python-gobject). Started on demand by D-Bus activation.
"""
import os
import subprocess
import sys

from gi.repository import Gio, GLib

BINARY = os.environ.get("WINDOWSTYLE_BIN") or os.path.expanduser(
    "~/.local/bin/windowstyle-file-manager")
FM_NAME = "org.freedesktop.FileManager1"
FM_PATH = "/org/freedesktop/FileManager1"
PORTAL_NAME = "org.freedesktop.impl.portal.desktop.windowstyle"
PORTAL_PATH = "/org/freedesktop/portal/desktop"

XML = """
<node>
  <interface name="org.freedesktop.FileManager1">
    <method name="ShowFolders"><arg type="as" direction="in"/><arg type="s" direction="in"/></method>
    <method name="ShowItems"><arg type="as" direction="in"/><arg type="s" direction="in"/></method>
    <method name="ShowItemProperties"><arg type="as" direction="in"/><arg type="s" direction="in"/></method>
  </interface>
  <interface name="org.freedesktop.impl.portal.FileChooser">
    <method name="OpenFile">
      <arg type="o" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/>
      <arg type="s" direction="in"/><arg type="a{sv}" direction="in"/>
      <arg type="u" direction="out"/><arg type="a{sv}" direction="out"/>
    </method>
    <method name="SaveFile">
      <arg type="o" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/>
      <arg type="s" direction="in"/><arg type="a{sv}" direction="in"/>
      <arg type="u" direction="out"/><arg type="a{sv}" direction="out"/>
    </method>
    <method name="SaveFiles">
      <arg type="o" direction="in"/><arg type="s" direction="in"/><arg type="s" direction="in"/>
      <arg type="s" direction="in"/><arg type="a{sv}" direction="in"/>
      <arg type="u" direction="out"/><arg type="a{sv}" direction="out"/>
    </method>
  </interface>
  <interface name="org.freedesktop.impl.portal.Request">
    <method name="Close"/>
  </interface>
</node>
"""
NODE = Gio.DBusNodeInfo.new_for_xml(XML)


def launch(*args):
    """Start a window without waiting for it (a running instance takes it over)."""
    child = subprocess.Popen([BINARY, *args], start_new_session=True,
                             stdin=subprocess.DEVNULL)
    GLib.child_watch_add(GLib.PRIORITY_DEFAULT, child.pid, lambda *_: child.poll())


def file_manager_call(_conn, _sender, _path, _iface, method, params, invocation):
    uris, _startup_id = params.unpack()
    paths = [p for p in (Gio.File.new_for_uri(u).get_path() for u in uris) if p]
    try:
        if method == "ShowFolders":
            for path in paths:
                launch(path)
        elif method == "ShowItems":
            # One window per folder, with the first requested item selected.
            first = {}
            for path in paths:
                first.setdefault(os.path.dirname(path.rstrip("/")), path)
            for path in first.values():
                if os.path.isdir(path):
                    # A folder passed as an item is shown inside its parent.
                    launch(os.path.dirname(path.rstrip("/")) or "/")
                else:
                    launch(path)
        else:
            for path in paths:
                launch("--new-instance", "--properties", path)
    except OSError as error:
        invocation.return_dbus_error("org.freedesktop.DBus.Error.Failed", str(error))
        return
    invocation.return_value(None)


def decode_path(value):
    """'ay' options arrive as lists of byte values with a trailing NUL."""
    return os.fsdecode(bytes(value).rstrip(b"\0"))


def picker_args(method, title, options):
    mode = "open"
    if method == "SaveFile":
        mode = "save"
    elif method == "SaveFiles" or options.get("directory"):
        mode = "folder"
    args = [f"--picker={mode}"]
    if title:
        args.append(f"--title={title}")
    if options.get("accept_label"):
        args.append(f"--accept-label={options['accept_label']}")
    if options.get("multiple") and method == "OpenFile":
        args.append("--multiple")

    folder = decode_path(options["current_folder"]) if "current_folder" in options else ""
    name = options.get("current_name", "")
    if method == "SaveFile" and "current_file" in options:
        current = decode_path(options["current_file"])
        folder, name = os.path.dirname(current), os.path.basename(current)
    if name:
        args.append(f"--current-name={name}")

    filters = list(options.get("filters", []))
    current = options.get("current_filter")
    if current:
        if current not in filters:
            filters.append(current)
        args.append(f"--filter-index={filters.index(current)}")
    for label, patterns in filters:
        joined = ";".join(pattern for _kind, pattern in patterns)
        args.append(f"--filter={label.replace('|', '/')}|{joined}")

    args.append(folder if os.path.isdir(folder) else os.path.expanduser("~"))
    return args


def chooser_call(conn, _sender, _path, _iface, method, params, invocation):
    handle, _app_id, _parent, title, options = params.unpack()
    state = {"cancelled": False, "registration": 0}

    def reply(code, uris=()):
        results = {}
        if code == 0:
            results["uris"] = GLib.Variant("as", list(uris))
        if state["registration"]:
            conn.unregister_object(state["registration"])
            state["registration"] = 0
        invocation.return_value(GLib.Variant("(ua{sv})", (code, results)))

    try:
        process = Gio.Subprocess.new(
            [BINARY, *picker_args(method, title, options)],
            Gio.SubprocessFlags.STDOUT_PIPE)
    except GLib.Error as error:
        print(f"windowstyle-dbus: {error.message}", flush=True)
        reply(2)
        return

    def request_call(_c, _s, _p, _i, _m, _params, request_invocation):
        state["cancelled"] = True
        process.force_exit()
        request_invocation.return_value(None)

    state["registration"] = conn.register_object(
        handle, NODE.lookup_interface("org.freedesktop.impl.portal.Request"),
        request_call, None, None)

    def finished(proc, result):
        try:
            _ok, out, _err = proc.communicate_finish(result)
        except GLib.Error:
            reply(2)
            return
        data = out.get_data() if out else b""
        paths = [os.fsdecode(p) for p in data.split(b"\0") if p]
        status = proc.get_exit_status() if proc.get_if_exited() else -1
        if state["cancelled"] or status == 1:
            reply(1)
        elif status != 0 or not paths:
            reply(2)
        else:
            if method == "SaveFiles":
                folder = paths[0]
                paths = [free_name(os.path.join(folder, os.path.basename(decode_path(f))))
                         for f in options.get("files", [])]
            reply(0, [Gio.File.new_for_path(p).get_uri() for p in paths])

    process.communicate_async(None, None, finished)


def free_name(path):
    """SaveFiles gets no per-file confirmation, so never point at an existing file."""
    stem, extension = os.path.splitext(path)
    number = 2
    while os.path.lexists(path):
        path = f"{stem} ({number}){extension}"
        number += 1
    return path


def main():
    # Each activation file asks for one feature, so only that name is claimed.
    loop = GLib.MainLoop()
    conn = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    if "--file-manager" in sys.argv:
        conn.register_object(FM_PATH, NODE.lookup_interface(FM_NAME),
                             file_manager_call, None, None)
        # Another file manager may already own the name; take it over when allowed.
        Gio.bus_own_name_on_connection(conn, FM_NAME, Gio.BusNameOwnerFlags.REPLACE,
                                       None, None)
    if "--portal" in sys.argv:
        conn.register_object(
            PORTAL_PATH, NODE.lookup_interface("org.freedesktop.impl.portal.FileChooser"),
            chooser_call, None, None)
        Gio.bus_own_name_on_connection(conn, PORTAL_NAME, Gio.BusNameOwnerFlags.NONE,
                                       None, None)
    conn.connect("closed", lambda *_: loop.quit())
    loop.run()


if __name__ == "__main__":
    main()
