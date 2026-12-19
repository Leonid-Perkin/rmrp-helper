"""Run under private dbus-run-session and Xvfb with python3-gi and Openbox."""
from gi.repository import Gio, GLib
import os
import subprocess as sp
import sys
import tempfile
import time

bus = Gio.bus_get_sync(Gio.BusType.SESSION)
watcher = "org.kde.StatusNotifierWatcher"
spec = Gio.DBusNodeInfo.new_for_xml(f"""<node><interface name="{watcher}">
<property name="IsStatusNotifierHostRegistered" type="b" access="read"/>
<method name="RegisterStatusNotifierItem"><arg type="s" direction="in"/></method>
</interface></node>""")
items = []


def register(conn, sender, path, interface, method, params, invocation):
    items.append(sender)
    invocation.return_value(None)


bus.register_object("/StatusNotifierWatcher", spec.interfaces[0], register, lambda *args: GLib.Variant("b", True), None)
Gio.bus_own_name_on_connection(bus, watcher, Gio.BusNameOwnerFlags.NONE, None, None)


def call(method, params):
    return bus.call_sync(items[0], "/MenuBar", "com.canonical.dbusmenu", method,
                         params, None, Gio.DBusCallFlags.NONE, 4000, None).unpack()


def visible(expected):
    for _ in range(50):
        shown = sp.run(["xdotool", "search", "--onlyvisible", "--name", "^RMRP-helper"],
                       stdout=sp.DEVNULL).returncode == 0
        if shown == expected:
            return
        time.sleep(0.1)
    raise AssertionError(f"expected visibility {expected}")


with tempfile.TemporaryDirectory() as work:
    for key in ("DATA", "CONFIG", "CACHE"):
        os.environ[f"XDG_{key}_HOME"] = work + "/" + key
    os.environ["LIBGL_ALWAYS_SOFTWARE"] = "1"
    wm = sp.Popen(["openbox"])
    time.sleep(0.7)
    app = sp.Popen([sys.argv[1]])
    try:
        for _ in range(250):
            GLib.MainContext.default().iteration(False)
            if items and sp.run(["xdotool", "search", "--onlyvisible", "--name", "^RMRP-helper"], stdout=sp.DEVNULL).returncode == 0:
                break
            time.sleep(0.05)
        assert items, "no SNI registration"
        visible(True)
        _, (_, _, menu) = call("GetLayout", GLib.Variant("(iias)", (0, -1, ["label"])))
        ids = {props["label"]: key for key, props, children in menu}
        for label in ("Свернуть", "Показать", "Завершить"):
            time.sleep(0.5)
            call("Event", GLib.Variant("(isvu)", (ids[label], "clicked", GLib.Variant("i", 0), 0)))
            if label != "Завершить":
                visible(label == "Показать")
        assert app.wait(timeout=8) == 0
        print("SNI menu passed")
    finally:
        for proc in (app, wm):
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=5)
