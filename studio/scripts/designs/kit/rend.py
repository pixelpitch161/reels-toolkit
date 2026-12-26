"""Render models with the game's sprite renderer (the spr tool), in batches; the glass ball as the ring draws it."""
import json, os, subprocess, struct, tempfile
import numpy as np
from PIL import Image

S = '/home/claude/cd'
SPR = S + '/tt/spr/target/release/spr'
TMP = S + '/tt/tmp'
os.makedirs(TMP, exist_ok=True)
REPO = '/home/claude/reels-toolkit/studio/crates/bf-content/data'
ROSTER = {}
for fn in ['roster.json', 'roster_new.json']:
    for f in json.load(open(f'{REPO}/{fn}'))['fighters']:
        ROSTER[f['name']] = f
PITCH = {'SYNTH': 28.0, 'TURNTABLES': 45.0}
GLASS = np.array([236.0, 232.0, 226.0])
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0
_n = [0]


def render_many(model, name, shots):
    """shots: list of (radius, yaw_offset). Returns RGBA arrays. The model is written once."""
    yaw, _sw, roll = ROSTER[name]['view']
    _n[0] += 1
    path = f'{TMP}/m_{os.getpid()}_{_n[0]}.json'
    json.dump({'faces': [{k: f[k] for k in ('P', 'n', 'rgb', 'two', 'emit', 'gid', 'spec')} for f in model['faces']]}, open(path, 'w'))
    lines = ''.join(f'{path}\t{r}\t{yaw + dy}\t{roll}\t{PITCH.get(name, 0.0)}\t{path}.{i}.raw\n' for i, (r, dy) in enumerate(shots))
    subprocess.run([SPR], input=lines, text=True, check=True)
    out = []
    for i in range(len(shots)):
        b = open(f'{path}.{i}.raw', 'rb').read(); os.remove(f'{path}.{i}.raw')
        w, h = struct.unpack('<II', b[:8])
        out.append(np.frombuffer(b[8:], np.uint8).reshape(h, w, 4).copy())
    os.remove(path)
    return out


def render(model, name, r, dyaw=0.0):
    return render_many(model, name, [(r, dyaw)])[0]


def ball(spr, col, rp=22.0, bg=(46, 44, 58)):
    """The glass ball with the instrument inside, as draw_ball draws it (no glow, no sink), on a plain patch."""
    n = int(2 * rp + 10)
    arr = np.zeros((n, n, 3), np.float32); arr[:] = bg
    s = (n / 2, n / 2)
    col = np.array(col, float)
    tone = col * 0.30 + GLASS * 0.70
    rim_in = (1 - 2 / rp) ** 2; edge_out = (1 + 1.3 / rp) ** 2; spec_r = (2 / rp) ** 2 + 0.014
    ys, xs = np.mgrid[0:n, 0:n]
    dx = (xs + 0.5 - s[0]) / rp; dy = (ys + 0.5 - s[1]) / rp
    d2 = dx * dx + dy * dy
    nz = np.sqrt(np.clip(1 - d2, 0, 1))
    lam = np.clip(-0.25 * dx - 0.55 * dy + nz * 0.6, 0, 1)
    x0 = round(s[0]) - round(rp) - 2; y0 = round(s[1]) - round(rp) - 2
    b = BAYER[(ys - y0) % 4, (xs - x0) % 4]
    band = np.floor(lam * 4 + b * 0.9) / 4
    m = d2 <= 1
    inner = tone[None, None, :] * (0.70 + 0.36 * band[..., None])
    arr[m] = arr[m] * 0.12 + inner[m] * 0.88
    sn = spr.shape[0]
    sx0 = round(s[0]) - sn // 2; sy0 = round(s[1]) - sn // 2
    sub = arr[sy0:sy0 + sn, sx0:sx0 + sn]
    a = spr[..., 3] > 0
    sub[a] = np.clip(spr[..., :3][a].astype(np.float32) * 1.06, 0, 255)
    rc = np.clip(col * 0.9, 0, 255)
    arr[(d2 <= 1) & (d2 > rim_in)] = rc
    ink = np.array([22, 14, 30.0])
    e = (d2 > 1) & (d2 <= edge_out)
    arr[e] = arr[e] * 0.2 + ink * 0.8
    sp = m & (((dx + 0.38) ** 2 + (dy + 0.5) ** 2) < spec_r)
    arr[sp] = [255, 252, 244]
    return arr.astype(np.uint8)


def up(a, k):
    return np.repeat(np.repeat(a, k, 0), k, 1)


def on_bg(spr, bg=(30, 30, 38)):
    a = spr[..., 3:4] / 255.0
    return (spr[..., :3] * a + np.array(bg) * (1 - a)).astype(np.uint8)


def sheet(imgs, cols=4, out='sheet.png', bg=(24, 24, 30), labels=None):
    from PIL import ImageDraw
    imgs = [Image.fromarray(i) if not isinstance(i, Image.Image) else i for i in imgs]
    w = max(i.width for i in imgs); h = max(i.height for i in imgs) + (12 if labels else 0)
    rows = (len(imgs) + cols - 1) // cols
    sh = Image.new('RGB', (cols * w, rows * h), bg)
    d = ImageDraw.Draw(sh)
    for k, i in enumerate(imgs):
        sh.paste(i, ((k % cols) * w, (k // cols) * h + (12 if labels else 0)))
        if labels: d.text(((k % cols) * w + 3, (k // cols) * h), labels[k], fill=(255, 255, 255))
    sh.save(out)
    return sh.size
