"""Drive a fresh release binary on an isolated 1600x1080 Xvfb screen at 1x."""
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile
import time


def xdo(*args):
    return sp.check_output(["xdotool", *map(str, args)], timeout=8).strip()


def key(keys):
    xdo("key", "--clearmodifiers", keys)
    time.sleep(0.18)


def click(x, y):
    xdo("mousemove", "--window", window, x, y, "click", 1)
    time.sleep(0.22)


def fill(x, y, value):
    click(x, y)
    key("ctrl+a")
    sp.run(["xclip", "-selection", "clipboard", "-loops", "1"],
           input=str(value).encode(), check=True)
    key("ctrl+v")


def clipboard():
    return sp.check_output(["xclip", "-selection", "clipboard", "-o"], timeout=3).decode()


def capture(name):
    if snapshots:
        xdo("mousemove", 1, 1)
        time.sleep(0.4)
        sp.run(["import", "-window", window, snapshots / (name + ".png")], check=True)


def launch():
    global window, app
    app = sp.Popen([binary])
    window = xdo("search", "--sync", "--onlyvisible", "--pid", app.pid,
                 "--name", "^RMRP-helper").splitlines()[0].decode()
    xdo("windowactivate", "--sync", window)
    xdo("windowsize", window, 1280, 900)
    time.sleep(1)


def close():
    key("alt+F4")
    assert app.wait(timeout=8) == 0


def scenario(root):
    launch()
    key("ctrl+f")
    xdo("type", "--delay", "60", "30.2")
    time.sleep(0.8)
    key("Return")
    key("ctrl+shift+n")
    assert clipboard() == "30.2"
    click(423, 223)  # OOC
    time.sleep(0.6)
    capture("filter")
    click(319, 223)  # all categories
    time.sleep(0.6)
    click(490, 685)  # article 30, Criminal Code
    click(1010, 78)
    assert "30.2." in clipboard() and "пятнадцати" in clipboard()
    click(985, 116)
    click(1110, 116)
    time.sleep(2)
    capture("reference")
    if snapshots:
        for w, h in [(900, 720), (600, 720), (360, 720)]:
            xdo("windowsize", window, w, h)
            time.sleep(0.5)
            capture(f"article-{w}")
        xdo("mousemove", "--window", window, 160, 555, "click", "--repeat", 7, 5)
        time.sleep(0.5)
        capture("pinned")
        click(185, 116)
        assert clipboard() == "30"
        xdo("windowsize", window, 1280, 900)
        time.sleep(0.6)

    click(80, 204)
    fill(300, 354, "Review")
    capture("favorites")
    click(80, 250)
    click(364, 78)
    capture("calculator")
    click(329, 359)
    draft = clipboard()
    assert "ПРОЕКТ ПРОТОКОЛА" in draft and "УК РФ" in draft
    click(80, 349)
    fill(300, 338, "Alex First")
    click(280, 209)
    fill(304, 377, "Pavel Test")
    fill(311, 436, "7788")
    key("ctrl+f")  # editing must keep focus
    key("ctrl+a")
    key("ctrl+c")
    assert clipboard() == "7788"
    capture("profiles")
    click(80, 300)
    click(299, 242)
    fill(307, 345, "Check")
    fill(308, 446, "RP")
    fill(310, 483, "/me показал жетон. {имя}")
    capture("binder")
    if snapshots:
        xdo("windowsize", window, 360, 760)
        time.sleep(0.6)
        capture("binder-360")
        xdo("windowsize", window, 1280, 900)
        time.sleep(0.6)
    click(301, 600)
    assert clipboard() == "/me показал жетон. Pavel Test"
    click(80, 396)
    click(339, 144)
    click(494, 218)
    capture("settings")
    archive = root / "backup.json"
    fill(301, 584, archive)
    click(293, 620)
    saved = archive.read_bytes()
    settings = json.loads(saved)["settings"]
    assert settings["light"] and settings["dense"]
    assert [p["name"] for p in settings["profiles"]] == ["Alex First", "Pavel Test"]
    assert settings["active"] == 1 and settings["profiles"][1]["static_id"] == "7788"
    assert settings["favorites"][0]["folder"] == "Review"
    assert settings["templates"][0]["title"] == "Check"
    click(251, 144)  # change to dark, then try to overwrite the archive
    click(293, 620)
    assert archive.read_bytes() == saved
    bad = root / "bad.json"
    bad.write_text('{"format":"rmrp-helper-settings","version":1,"settings":{"profiles":[]}}')
    fill(300, 584, bad)
    click(300, 657)
    capture("error")
    legacy = json.loads(saved)
    del legacy["settings"]["dense"]
    del legacy["settings"]["system_theme"]
    legacy["settings"].pop("window_layout")
    legacy["settings"]["profiles"][1]["name"] = "Legacy"
    old = root / "legacy.json"
    old.write_text(json.dumps(legacy))
    fill(300, 584, old)
    click(300, 657)
    time.sleep(0.4)
    capture("confirm")
    click(480, 508)
    time.sleep(0.5)
    restored = root / "restored.json"
    fill(300, 584, restored)
    click(292, 620)
    data = json.loads(restored.read_bytes())["settings"]
    assert data["light"] and not data["dense"] and not data["system_theme"]
    assert data["profiles"][1]["name"] == "Legacy"
    assert data["favorites"] == settings["favorites"] and data["templates"] == settings["templates"]
    click(494, 218)
    fill(346, 182, "1.25")
    key("Return")
    time.sleep(0.6)
    close()
    launch()
    state = next((root / "data").glob("*/app.ron")).read_text()
    for value in ("Legacy", "Review", "Check", "dense:true", "light:true", "scale:1.25"):
        assert value in state, value
    xdo("windowsize", window, 1500, 1000)  # 1200 logical points at 125%
    time.sleep(0.6)
    click(100, 374)
    capture("restart")
    if snapshots:
        click(89, 192)
        capture("list-1200-125")
        click(100, 374)

    click(376, 750)
    assert clipboard() == "/me показал жетон. Legacy"
    close()
    print("X11 scenarios passed")


def review_round_trip(root):
    # Test with new storage on both sides. Never reuse the first scenario's scale.
    def fresh(name):
        for kind in ("data", "config", "cache"):
            path = root / name / kind
            path.mkdir(parents=True)
            os.environ["XDG_" + kind.upper() + "_HOME"] = str(path)
        launch()

    fresh("source")
    key("ctrl+f")
    xdo("type", "--delay", "60", "30.2")
    time.sleep(1)
    key("Return")
    click(490, 685)
    click(1110, 116)
    click(80, 250)
    fill(320, 238, "пятнадцати лет лишения свободы")
    click(322, 305)
    capture("decision")
    click(364, 78)
    fill(467, 248, "TempOnly")
    fill(507, 285, "2288232")
    click(329, 359)
    draft = clipboard()
    assert all(value in draft for value in ("TempOnly", "2288232", "a74b8475", "пятнадцати"))
    path = root / "draft.txt"
    fill(322, 423, path)
    click(292, 460)
    assert path.read_text() == draft
    click(80, 396)
    archive = root / "decisions.json"
    fill(301, 584, archive)
    click(293, 620)
    time.sleep(0.5)
    close()
    saved = archive.read_text()
    state = next((root / "source/data").glob("*/app.ron")).read_text()
    for value in ("TempOnly", "2288232"):
        assert value not in state and value not in saved
    data = json.loads(saved)
    assert data["version"] == 2
    proof = data["settings"]["reviews"][0]["proof"]
    assert proof["checked_utc"] and len(proof["catalog_sha256"]) == 64
    fresh("destination")
    click(80, 396)
    fill(300, 584, archive)
    click(300, 657)
    time.sleep(0.6)
    click(480, 508)
    time.sleep(0.6)
    close()
    launch()
    click(80, 250)
    capture("decision-restored")
    click(364, 78)
    click(329, 359)
    restored = clipboard()
    assert proof["checked_utc"] in restored and "пятнадцати" in restored
    assert "TempOnly" not in restored and "2288232" not in restored
    close()
    print("X11 review archive, draft, privacy and restart passed")


binary = Path(sys.argv[1]).resolve()
snapshots = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else None
if snapshots:
    snapshots.mkdir(exist_ok=True, parents=True)
app = None
with tempfile.TemporaryDirectory() as work:
    root = Path(work)
    for name in ("data", "config", "cache"):
        (root / name).mkdir()
        os.environ["XDG_" + name.upper() + "_HOME"] = str(root / name)
    os.environ.pop("WAYLAND_DISPLAY", None)
    os.environ["LIBGL_ALWAYS_SOFTWARE"] = "1"
    wm = sp.Popen(["openbox"])
    try:
        time.sleep(0.7)
        scenario(root)
        review_round_trip(root)
    except Exception:
        if app and app.poll() is None and "window" in globals():
            capture("failed")
        raise
    finally:
        for proc in (app, wm):
            if proc and proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=5)
