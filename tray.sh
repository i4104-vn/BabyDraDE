#!/usr/bin/env bash
# Spawn four fake Status Notifier Items on the session bus so the panel tray
# can be tested (including the >3-icon expansion) without launching any app.
# Every item method is a deliberate no-op: nothing is ever started by a click.
set -euo pipefail

if ! command -v python3 >/dev/null 2>&1; then
    echo "tray.sh: python3 is required" >&2
    exit 1
fi

if ! python3 -c 'import dbus; from dbus.mainloop.glib import DBusGMainLoop' >/dev/null 2>&1; then
    echo "tray.sh: dbus-python (python3-dbus) is required to expose fake tray icons" >&2
    exit 1
fi

exec python3 - <<'PY'
import ctypes
import signal

import dbus
from dbus.mainloop.glib import DBusGMainLoop
from dbus.service import Object, method

ITEM_IFACE = "org.kde.StatusNotifierItem"
PROPS_IFACE = "org.freedesktop.DBus.Properties"
WATCHER_NAME = "org.kde.StatusNotifierWatcher"
WATCHER_PATH = "/StatusNotifierWatcher"

# Four fake items. Titles/icons are display data only; no application is bound
# to them and all activation methods below are inert. Each item needs its own
# object path: a single D-Bus connection cannot export four objects at one path.
ITEMS = [
    ("/org/babydra/FakeTray/Alpha", "Fake Alpha", "network-wireless-symbolic"),
    ("/org/babydra/FakeTray/Beta", "Fake Beta", "battery-full-symbolic"),
    ("/org/babydra/FakeTray/Gamma", "Fake Gamma", "audio-volume-high-symbolic"),
    ("/org/babydra/FakeTray/Delta", "Fake Delta", "system-run-symbolic"),
]

# dbus-python needs a GLib main loop to serve method calls. PyGObject is not
# required: drive the loop directly through libglib via ctypes.
DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()


class FakeTrayItem(Object):
    def __init__(self, path, title, icon):
        Object.__init__(self, bus, path)

        # Status must be Active: the host hides Passive items. No Menu property
        # is exported, so clicks fall back to plain activation (a no-op here).
        self.props = dbus.Dictionary(
            {
                "Id": dbus.String(title),
                "Title": dbus.String(title),
                "Status": dbus.String("Active"),
                "IconName": dbus.String(icon),
                "Category": dbus.String("ApplicationStatus"),
                "ItemIsMenu": dbus.Boolean(False),
            },
            signature="sv",
        )

        # A path identifier makes the watcher bind the item to this connection's
        # sender. If the watcher is not up yet, the host's bus scan finds it.
        try:
            watcher = bus.get_object(WATCHER_NAME, WATCHER_PATH)
            iface = dbus.Interface(watcher, WATCHER_NAME)
            iface.RegisterStatusNotifierItem(
                path,
                reply_handler=lambda: None,
                error_handler=lambda _err: None,
            )
        except dbus.DBusException:
            pass

    @method(ITEM_IFACE, in_signature="ii")
    def Activate(self, x, y):
        pass  # Never launch anything.

    @method(ITEM_IFACE, in_signature="ii")
    def SecondaryActivate(self, x, y):
        pass

    @method(ITEM_IFACE, in_signature="ii")
    def ContextMenu(self, x, y):
        pass

    @method(PROPS_IFACE, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        if interface != ITEM_IFACE:
            raise dbus.exceptions.DBusException(
                f"unknown interface {interface}",
                name="org.freedesktop.DBus.Error.InvalidArgs",
            )
        return self.props

    @method(PROPS_IFACE, in_signature="ss", out_signature="v")
    def Get(self, interface, prop):
        if interface != ITEM_IFACE or prop not in self.props:
            raise dbus.exceptions.DBusException(
                "unknown property",
                name="org.freedesktop.DBus.Error.InvalidArgs",
            )
        return self.props[prop]


items = [FakeTrayItem(path, title, icon) for path, title, icon in ITEMS]

try:
    glib = ctypes.CDLL("libglib-2.0.so.0")
except OSError:
    raise SystemExit("tray.sh: libglib-2.0 is required to run the D-Bus main loop")

glib.g_main_loop_new.restype = ctypes.c_void_p
glib.g_main_loop_new.argtypes = [ctypes.c_void_p, ctypes.c_int]
glib.g_main_loop_run.argtypes = [ctypes.c_void_p]
glib.g_main_loop_quit.argtypes = [ctypes.c_void_p]
loop = glib.g_main_loop_new(None, 0)


def stop(_signum, _frame):
    glib.g_main_loop_quit(loop)


# The C main loop blocks with the GIL released, so use real signal handlers
# instead of relying on KeyboardInterrupt to break out of it.
signal.signal(signal.SIGINT, stop)
signal.signal(signal.SIGTERM, stop)

print("Spawned 4 fake tray icons (no applications launched):", flush=True)
for path, title, _icon in ITEMS:
    print(f"  - {title}  [{path}]", flush=True)
print("Press Ctrl+C to remove them.", flush=True)

try:
    glib.g_main_loop_run(loop)
finally:
    print("Fake tray icons removed.", flush=True)
PY
