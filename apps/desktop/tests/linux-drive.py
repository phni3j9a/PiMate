"""Drive the isolated 1280x800 Mutter monitor and inspect only the mock RC."""
from contextlib import contextmanager
import csv
import io
import json
import os
import signal
import socket
from pathlib import Path
import subprocess
import sys
import time

import dbus
from PIL import Image, ImageChops

assert Path.cwd() == Path.home() and os.environ['XDG_RUNTIME_DIR'] == str(Path.home()/'run')
# Small OCR crops are faster single-threaded, especially alongside other isolated clients.
os.environ['OMP_THREAD_LIMIT'] = '1'
# A separate Wayland surface advertises text/uri-list, like a file manager.
if sys.argv[1] == 'drag-source':
    import gi
    gi.require_version('Gtk', '3.0')
    from gi.repository import Gtk, Gdk
    image = Path('dropped.png').resolve()
    Image.new('RGB', (96, 96), (26, 192, 107)).save(image)
    win = Gtk.Window(title='Image drop fixture')
    area = Gtk.EventBox(); area.set_size_request(190, 100)
    color = Gdk.RGBA(); color.parse('#c31d68')
    area.override_background_color(Gtk.StateFlags.NORMAL, color)
    area.drag_source_set(Gdk.ModifierType.BUTTON1_MASK, [], Gdk.DragAction.COPY)
    area.drag_source_add_uri_targets()
    area.connect('drag-data-get', lambda _,ctx,data,info,t: data.set_uris([image.as_uri()]))
    win.add(area); win.show_all(); Gtk.main(); sys.exit()

mode = sys.argv[1]
bus = dbus.SessionBus()
remote = 'org.gnome.Mutter.RemoteDesktop'
root = dbus.Interface(bus.get_object(remote, '/org/gnome/Mutter/RemoteDesktop'), remote)
def session():
    device = dbus.Interface(bus.get_object(remote, root.CreateSession()), remote + '.Session')
    device.Start()
    return device


seat = session()
pointer = session() if mode == 'hotplug' else seat


def key(sym):
    seat.NotifyKeyboardKeysym(sym, True)
    time.sleep(.05)
    seat.NotifyKeyboardKeysym(sym, False)
    time.sleep(.1)


def move(x, y):
    pointer.NotifyPointerMotionRelative(3000., 3000.)
    time.sleep(.15)
    pointer.NotifyPointerMotionRelative(float(x-1279), float(y-799))
    time.sleep(.15)


@contextmanager
def new_clipboard_offer():
    # wl-copy/wl-paste temporarily take keyboard focus on Mutter. Wait for the
    # compositor's offer to PiMate before injecting a key or opening wl-paste.
    with open('app.log', 'rb') as trace:
        trace.seek(0, os.SEEK_END)
        yield
        deadline = time.monotonic() + 5
        seen = b''
        while b'.selection(wl_data_offer@' not in seen:
            assert time.monotonic() < deadline, 'no new Wayland clipboard offer to PiMate'
            time.sleep(.02)
            seen += trace.read()


def click(x, y):
    move(x, y)
    pointer.NotifyPointerButton(272, True)
    pointer.NotifyPointerButton(272, False)
    time.sleep(.35)


if mode == 'prime':
    key(0xffe1)
    Path('ready').touch()
    time.sleep(140)
    sys.exit()

out = Path(sys.argv[2])
bus.request_name('org.gnome.Screenshot')
ss = 'org.gnome.Shell.Screenshot'
shot = dbus.Interface(bus.get_object(ss, '/org/gnome/Shell/Screenshot'), ss)


def snap(name):
    path = Path(name + '.png').resolve()
    path.unlink(missing_ok=True)
    ok, _ = shot.Screenshot(False, False, str(path))
    assert ok
    image = Image.open(path).convert('RGB')
    image.thumbnail((960, 600))
    image.save(out / (name + '.webp'), quality=84)
    return Image.open(path).convert('RGB')


def prompts():
    path = Path('lab/run/received-prompts.jsonl')
    return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []


key(0xff1b)  # dismiss shell overview
link = next(s for s in Path('demo.log').read_text().splitlines() if s.startswith('pimate://pair?'))
before_link = Path('app.log').stat().st_size
subprocess.run(['wl-copy', '--type', 'text/plain;charset=utf-8'], input=link.encode(), check=True)
image = snap('initial')
ACCENT = (21, 111, 168)  # theme.rs の accent（ライト）


def blob(image, color, box=(0, 0, 1280, 800), solid=False):
    """Centre and left edge of the pixels painted in exactly this colour (a filled button).
    `solid` skips thin lines of the same colour: the focus ring around the dialog's Cancel."""
    pixels = image.load()
    found = [(px, py) for py in range(box[1], box[3]) for px in range(box[0], box[2]) if pixels[px, py] == color]
    if solid:
        found = [(px, py) for px, py in found
                 if 4 <= px < 1276 and 4 <= py < 796 and pixels[px-4, py-4] == color and pixels[px+4, py+4] == color]
    assert found, f'no {color} in {box}'
    xs, ys = [f[0] for f in found], [f[1] for f in found]
    return (min(xs)+max(xs))//2, (min(ys)+max(ys))//2, min(xs)


# Find the window by its base surface (theme.rs: base), not by a Mutter window placement.
# (x, y) is the window's top-left; the panel starts 8px inside it and its header is 48px tall.
BASE = {'light': (240, 241, 243), 'dark': (12, 14, 18)}
def base_edges(image):
    pixels = image.load()
    bar = [(x, y) for y in range(800) for x in range(1280) if pixels[x, y] in BASE.values()]
    return min(x for x, y in bar), min(y for x, y in bar), max(x for x, y in bar) + 1


x, y, _ = base_edges(image)
# Pair page: the only filled button is step 3 "貼り付け" / "つなぐ"; "登録を読み直す" sits below the Tailscale guide.
paste_x, paste_y, _ = blob(image, ACCENT)
RELOAD = (-52, 222)  # 「登録を読み直す」: 貼り付けボタンの中心から


def confirm():
    """The dialog's filled button (the paste button behind the scrim is dimmed), Cancel on its left,
    when it was drawn, and the name and address above them (small type: enlarge it for OCR)."""
    deadline = time.monotonic() + 4
    # Wait for a painted dialog, not just for the injected click. Restrict the search
    # to its centre so the Connect button on the underlying page cannot pass this check.
    while True:
        image = snap('confirm')
        drawn = time.monotonic()
        try:
            cx, cy, left = blob(image, ACCENT, (480, 300, 880, 620), solid=True)
            break
        except AssertionError:
            if drawn >= deadline: raise
            time.sleep(.1)
    image.crop((cx-330, cy-100, cx+90, cy-40)).resize((1260, 180)).save('target.png')
    target = subprocess.check_output(['tesseract', 'target.png', 'stdout', '--psm', '6'], text=True)
    return (cx, cy), (left-50, cy), drawn, target


# Returning to Pair and focusing the empty field must not read the clipboard.
click(paste_x - 120, paste_y)
with open('app.log', 'rb') as trace:
    trace.seek(before_link)
    assert b'.receive(' not in trace.read(), 'Pair read the clipboard before an explicit paste'
seat.NotifyKeyboardKeysym(0xffe3, True); key(ord('v')); seat.NotifyKeyboardKeysym(0xffe3, False)

if mode == 'check':
    # Stop only the daemon started by our namespace. Paste must still redraw while reload waits.
    daemon = int(os.environ['PRIVATE_KEYRING_PID'])
    os.kill(daemon, signal.SIGSTOP)
    try:
        started = time.monotonic()
        click(paste_x+RELOAD[0], paste_y+RELOAD[1])  # reload
        click(paste_x, paste_y)  # paste
        _, cancel, drawn, target = confirm()
        drawn_after = drawn - started
        def ocr(name):
            return subprocess.check_output(['tesseract', name+'.png', 'stdout', '--psm', '11'], text=True)
        assert '127.0.0.1' in target and drawn_after < 5, 'UI blocked on reload'
        click(*cancel)  # the notice appears under the paste button, behind the dialog
        time.sleep(5)
        # The notice makes the centred steps taller, so look for the paste button again.
        paste_x, paste_y, _ = blob(snap('storage-timeout'), ACCENT)
        assert 'storage' in ocr('storage-timeout').lower(), 'missing timeout notice'
    finally:
        os.kill(daemon, signal.SIGCONT)
click(paste_x, paste_y)
click(*confirm()[0])
time.sleep(2)
image = snap('list')
# English OCR locates the demo in the (sorted, variable-length) list.
words = csv.DictReader(io.StringIO(subprocess.check_output(['tesseract','list.png','stdout','--psm','11','tsv'], text=True)), delimiter='\t')
# First-Step repeats the Pi list in the page; select the stationary sidebar row.
word = next(w for w in words if 'android' in w['text'].lower() and int(w['left']) < x+272)
if mode == 'package':
    print('Package: paired with loopback Host, demo /android visible')
    sys.exit(0)
click(int(word['left'])+8, int(word['top'])+6)
time.sleep(.8)
# Select only the first characters in the heading, while 50 ms deltas are arriving.
# Read the beginning deliberately, even if wrapping tables have already pushed it out of view.
move(x+550, y+200)
deadline = time.monotonic() + 7
while time.monotonic() < deadline:
    pointer.NotifyPointerAxisDiscrete(0, -16)
    time.sleep(.25)
    image = snap('heading')
    image.crop((x+350,y+58,x+1050,y+290)).resize((1400,464)).save('heading-ocr.png')
    words = csv.DictReader(io.StringIO(subprocess.check_output(['tesseract','heading-ocr.png','stdout','-l','jpn','--psm','11','tsv'],text=True)),delimiter='\t')
    heading = next((w for w in words if '開発' in w['text']), None)
    if heading:
        break
else:
    raise AssertionError('stream heading not visible after scrolling to the beginning')
move(x+350+int(heading['left'])//2+2, y+58+(int(heading['top'])+int(heading['height'])//2)//2)
pointer.NotifyPointerButton(272, True)
pointer.NotifyPointerMotionRelative(56.,0.)
time.sleep(.12)
pointer.NotifyPointerButton(272, False)
a = snap('stream-start')
time.sleep(2)
b = snap('stream-later')
assert ImageChops.difference(a,b).crop((x+400,y+55,x+1140,y+570)).getbbox(), 'no visible stream update'
with new_clipboard_offer():
    seat.NotifyKeyboardKeysym(0xffe3, True)
    key(ord('c'))
    seat.NotifyKeyboardKeysym(0xffe3, False)
copied = subprocess.check_output(['wl-paste','--no-newline'],text=True,timeout=2)
assert copied.strip() and copied in '開発用の会話' and copied != '開発用の会話', 'partial selection or copy focus lost during streaming'
# On the mock PC, a second RC client steers the running answer. The mock appends this
# user entry before message_end(assistant); no focus changes in the desktop window.
external = [['demo', 'PC-side interruption']]
with socket.socket(socket.AF_UNIX) as peer:
    peer.settimeout(6)
    peer.connect(str(Path.home()/'lab/run/demo.sock'))
    with peer.makefile('rb') as incoming:
        peer.sendall((json.dumps(dict(id='pc-steer',method='prompt',params=dict(text=external[0][1],deliverAs='steer')))+'\n').encode())
        while (reply := json.loads(incoming.readline())).get('id') != 'pc-steer':
            pass  # skip interleaved stream events
        assert reply['ok'] and reply['result']['deliveredAs'] == 'steer'
# Only switch the isolated GNOME settings. The test namespace and temporary HOME own dconf.
# Switch twice while updates and cursor/selection rendering can re-enter the platform.
for _ in range(2):
    for scheme, name in [('prefer-dark', 'dark'), ('default', 'light')]:
        subprocess.run(['gsettings','set','org.gnome.desktop.interface','color-scheme',scheme],check=True)
        deadline = time.monotonic() + 5
        # サイドバーの左の余白（行の外）はベース面の色。
        while snap(name).getpixel((x+4,y+600)) != BASE[name]:
            assert time.monotonic() < deadline, f'desktop did not follow GNOME {name} appearance'
            time.sleep(.2)
# message_end precedes the idle status. Wait for the actual rendered header
# and answer (not mock time or a fixed delay); never scroll the selection away.
deadline = time.monotonic() + 25
while time.monotonic() < deadline:
    image = snap('committed-row')
    image.crop((x+700,y+12,x+1170,y+52)).resize((1410,120)).save('header.png')
    status = subprocess.check_output(['tesseract','header.png','stdout','-l','jpn','--psm','11'],text=True)
    if '待機' in ''.join(status.split()):
        image.crop((x+400,y+55,x+1140,y+570)).save('transcript.png')
        painted = subprocess.check_output(['tesseract','transcript.png','stdout','--psm','11'],text=True)
        if any(marker in painted for marker in ('Android', 'greet', 'shout', 'PiMate')):
            break
    time.sleep(.3)
else:
    raise AssertionError('settled header and committed answer not painted')
assert prompts() == external
# Discard the old clipboard contents so losing focus can't give a false positive.
with new_clipboard_offer():
    subprocess.run(['wl-copy', 'sentinel'],check=True)
with new_clipboard_offer():
    seat.NotifyKeyboardKeysym(0xffe3, True)
    key(ord('c'))
    seat.NotifyKeyboardKeysym(0xffe3, False)
after = subprocess.check_output(['wl-paste','--no-newline'],text=True,timeout=2)
assert after == copied, f'selection lost at interrupted message_end: {after!r}, not {copied!r}'
editor = (x+700, y+660)
click(*editor)
if mode == 'hotplug':
    # Compare the same focused composer (its v2 border changes when clicked).
    empty_editor = snap('empty-editor')
    # Really losing the keyboard must cancel the marked 'か', not carry it into the next draft.
    key(0xff26)
    for char in 'ka':
        key(ord(char))
    marked = snap('before-keyboard-loss')
    seat.NotifyKeyboardKeysym(0xffe1, True)  # remove with Shift held
    time.sleep(.15)
    seat.Stop()
    time.sleep(.5)
    cleared = snap('after-keyboard-loss')
    # Compare the placeholder glyphs, excluding the caret, pointer and input border.
    # Anchor to the actual composer ring; Mutter can maximize the window after pairing.
    pixels = empty_editor.load()
    def blue(point):
        r, g, b = pixels[point]
        return g > r+12 and b > r+30
    top = next(row for row in range(590, 760) if all(blue((col, row)) for col in (620, 640, 660)))
    left = next(col for col in range(280, 620) if blue((col, top)))
    placeholder = (left+24, top+12, left+104, top+35)
    assert ImageChops.difference(empty_editor, marked).crop(placeholder).getbbox()
    assert not ImageChops.difference(empty_editor, cleared).crop(placeholder).getbbox(), 'marked text remained after keyboard loss'
    # Without a keyboard, the vertical wheel must not be interpreted as Shift+wheel.
    pointer.NotifyPointerMotionRelative(0., -280.)
    time.sleep(.2)
    area = (x+400, y+60, x+1140, y+560)
    views = [snap('wheel-start').crop(area)]
    for step in (-6, 6):
        pointer.NotifyPointerAxisDiscrete(0, step)
        time.sleep(.4)
        views.append(snap(f'wheel-{step}').crop(area))
    assert any(ImageChops.difference(views[0], v).getbbox() for v in views[1:]), 'stuck Shift after keyboard loss'
    seat = session()
    key(0xffe1)
    key(0xff1b)  # dismiss any candidate restored by the input method itself
    click(*editor)
    pointer.Stop()  # keep only the keyboard until conversion is live
    time.sleep(.5)
else:
    key(0xff26)  # Hiragana
for char in 'nihongo':
    key(ord(char))
key(32); key(32)
snap('candidate')
if mode == 'hotplug':
    pointer = session()
    pointer.NotifyPointerMotionRelative(1., 0.)
    time.sleep(.5)
    snap('candidate-after-hotplug')
key(0xff0d)
snap('commit')
time.sleep(1)
assert prompts() == external, 'conversion Enter sent a prompt'
key(0xff0d)
time.sleep(4)
assert prompts() == external + [['demo', 'ニホンゴ']], 'Enter did not send the committed text exactly once'
snap('sent')
print(f'{mode}: conversion Enter: 0 prompts; committed Enter: 1 prompt = ニホンゴ')
if mode == 'check':
    # The prompt just sent eventually opens a question and locks that composer. Exercise
    # attachments in a quiet session rather than race the next ui_request.
    sidebar = Image.open('sent.png').crop((x, y+110, x+270, y+735))
    sidebar.resize((sidebar.width*2, sidebar.height*2)).save('idle-row.png')
    words = csv.DictReader(io.StringIO(subprocess.check_output(['tesseract','idle-row.png','stdout','--psm','11','tsv'], text=True)), delimiter='\t')
    idle = next(word for word in words if 'readme' in word['text'].lower())
    click(x+int(idle['left'])//2+4, y+110+int(idle['top'])//2+3)
    time.sleep(.6)
    source = subprocess.Popen([sys.executable, __file__, 'drag-source'])
    try:
        deadline = time.monotonic() + 5
        while True:
            try:
                sx, sy, _ = blob(snap('drop-source'), (195, 29, 104)); break
            except AssertionError:
                if time.monotonic() >= deadline: raise
        move(sx, sy); pointer.NotifyPointerButton(272, True)
        for _ in range(12):
            pointer.NotifyPointerMotionRelative((editor[0]-sx)/12., (editor[1]-sy)/12.); time.sleep(.05)
        pointer.NotifyPointerButton(272, False)
    finally:
        source.terminate(); source.wait(timeout=3)
    deadline = time.monotonic() + 5
    while True:
        crop = snap('dropped-image').crop((x+320, y+520, x+1160, y+760))
        if sum(n for n,(r,g,b) in crop.getcolors(crop.width*crop.height) if abs(r-26)+abs(g-192)+abs(b-107)<10) > 150: break
        assert time.monotonic() < deadline, 'dropped PNG did not appear in the composer'
    assert prompts() == external + [['demo', 'ニホンゴ']], 'drop must not send'
    print('check: external Wayland drop attached one PNG without sending')
    # Exercise the actual wl_data_offer pipe (GPUI unit tests use an in-memory clipboard).
    Image.new('RGB', (96, 96), (201, 41, 117)).save('clipboard.png')
    with open('clipboard.png', 'rb') as payload:
        subprocess.run(['wl-copy', '--type', 'image/png'], stdin=payload, check=True)
    click(*editor)
    seat.NotifyKeyboardKeysym(0xffe3, True); key(ord('v')); seat.NotifyKeyboardKeysym(0xffe3, False)
    deadline = time.monotonic() + 5
    while True:
        crop = snap('pasted-image').crop((x+320, y+520, x+1160, y+760))
        if sum(n for n,(r,g,b) in crop.getcolors(crop.width*crop.height) if abs(r-201)+abs(g-41)+abs(b-117)<10) > 150: break
        assert time.monotonic() < deadline, 'clipboard PNG did not appear in the composer'
    assert prompts() == external + [['demo', 'ニホンゴ']], 'paste must not send'
    print('check: external clipboard PNG attached')
    def ctrl(char):
        seat.NotifyKeyboardKeysym(0xffe3, True); key(ord(char)); seat.NotifyKeyboardKeysym(0xffe3, False)
    text = 'PiMate clipboard text'
    with new_clipboard_offer():
        subprocess.run(['wl-copy', '--type', 'text/plain;charset=utf-8'], input=text.encode(), check=True)
    ctrl('v'); ctrl('a')
    with new_clipboard_offer():
        subprocess.run(['wl-copy', 'sentinel'], check=True)
    with new_clipboard_offer():
        ctrl('c')
    assert subprocess.check_output(['wl-paste', '--no-newline'], text=True, timeout=2) == text, 'text paste did not reach composer'
    print('check: external Wayland text pasted')

    # Measure the presented window: set_window_geometry can precede its first restored frame.
    def window_size():
        path = Path('window.png').resolve()
        path.unlink(missing_ok=True)
        ok, _ = shot.ScreenshotWindow(False, False, False, str(path))
        assert ok
        with Image.open(path) as image:
            return image.size

    def click_titlebar(name, inset):
        _, top, right = base_edges(snap(name))
        click(right-inset, top+32)

    def toggle_maximized(before, name):
        click_titlebar(name, 62)  # middle of the three window controls
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            size = window_size()
            if size != before:
                return size
            time.sleep(.05)
        raise AssertionError(f'window stayed at {before}')

    maximized = window_size()
    first = toggle_maximized(maximized, 'before-restore')
    assert all(a <= b for a, b in zip(first, maximized)), (first, maximized)
    assert toggle_maximized(first, 'first-restore') == maximized
    second = toggle_maximized(maximized, 'first-remax')
    assert second == first, (first, second)
    assert toggle_maximized(second, 'second-restore') == maximized
    click_titlebar('second-remax', 32)  # linux-session.sh waits for the window to close
    print(f'check: titlebar restored twice to {first} and re-maximized')
seat.Stop()
