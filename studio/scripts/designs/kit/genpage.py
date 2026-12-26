"""Build a colour-design review page: for each design a swaying close-up strip, a VS-card-size still and a swaying ball strip.
Usage: python3 genpage.py <page module>   (the module gives NAME, COL, DARK, D, ORDER, NOTES, FAV, SWAY, RB and the page's words)."""
import sys, json, time, importlib, shutil
from concurrent.futures import ProcessPoolExecutor
M = importlib.import_module(sys.argv[1] if len(sys.argv) > 1 else 'vpage')
from rend import *
OUT = M.OUTDIR; os.makedirs(OUT + '/img', exist_ok=True)
STAGE = (28, 28, 36)
YAWS = M.SWAY; RB = M.RB; RV, RP = 44, 22; NF = len(YAWS)


def bbox(arrs, pad):
    al = np.max([x[..., 3] for x in arrs], 0) > 0
    ys, xs = np.where(al)
    return (max(0, xs.min() - pad), max(0, ys.min() - pad), min(al.shape[1], xs.max() + 1 + pad), min(al.shape[0], ys.max() + 1 + pad))


def crop_box():
    a = render_many(getattr(M, 'crop_model', M.base)(), M.NAME, [(RB, y) for y in YAWS])        # the close-up is cropped to this model
    b = render_many(M.base(), M.NAME, [(RV, 0)])
    return bbox(a, 8), bbox(b, 4)


def one(args):
    slug, bb, bv = args
    t = time.time()
    m = M.base() if slug == 'today' else M.D[slug]()
    a = render_many(m, M.NAME, [(RB, y) for y in YAWS] + [(RV, 0)] + [(RP, y) for y in YAWS])
    big = [on_bg(x, STAGE)[bb[1]:bb[3], bb[0]:bb[2]] for x in a[:NF]]
    vs = on_bg(a[NF], STAGE)[bv[1]:bv[3], bv[0]:bv[2]]
    balls = [ball(x, M.COL, bg=STAGE) for x in a[NF + 1:]]
    Image.fromarray(np.concatenate(big, 1)).save(f'{OUT}/img/{slug}_big.png', optimize=True)
    Image.fromarray(vs).save(f'{OUT}/img/{slug}_vs.png', optimize=True)
    Image.fromarray(np.concatenate(balls, 1)).save(f'{OUT}/img/{slug}_ball.png', optimize=True)
    return slug, len(m['faces']), big[0].shape, vs.shape, balls[0].shape, round(time.time() - t, 1)


if __name__ == '__main__':
    bb, bv = crop_box(); print('crop', bb, bv)
    slugs = ['today'] + [s for _, items in M.ORDER for s, _ in items]
    with ProcessPoolExecutor(4) as ex:
        res = list(ex.map(one, [(s, bb, bv) for s in slugs]))
    for r in res: print(r)
    info = {r[0]: r for r in res}
    groups = []; n = 0
    for g, items in M.ORDER:
        ds = []
        for slug, title in items:
            n += 1
            ds.append(dict(no=n, code=f'{M.PREFIX}{n}', slug=slug, title=title, note=M.NOTES[slug], fav=slug in M.FAV, faces=info[slug][1]))
        groups.append(dict(name=g, designs=ds))
    t = info['today']
    data = dict(fighter=getattr(M, 'SHOWN', M.NAME), color=list(M.COL), dark=list(M.DARK), frames=NF, big=[int(t[2][1]), int(t[2][0])], vs=[int(t[3][1]), int(t[3][0])], ball=int(t[4][0]),
                today=M.TODAY, wide=bool(getattr(M, 'WIDE', False)), groups=groups)
    json.dump(data, open(f'{OUT}/data.json', 'w'), indent=1)
    ref = dict(M.REF)
    rb = Image.open(f'{OUT}/img/ref_big.png'); ref.update(w=rb.width, h=rb.height, ball=Image.open(f'{OUT}/img/ref_ball.png').width)
    html = open('page_template.html').read()
    for k, v in (('__INTRO__', M.INTRO.replace('__COUNT__', str(n))), ('__TITLE__', M.TITLE), ('__MIX__', M.MIX), ('__REFSUB__', M.REFSUB),
                 ('__DATA__', json.dumps(data)), ('__REF__', json.dumps(ref))):
        html = html.replace(k, v)
    search = getattr(M, 'SEARCH', f"A review page of {n} colour designs for the {M.NAME.title()} fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.")
    html = html.replace('</title>', '</title>\n<meta name="claude:search" content="' + search + '">', 1)
    html = '<!DOCTYPE html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">\n' + html
    open(f'{OUT}/index.html', 'w').write(html)
    open(f'{OUT}/preview.html', 'w').write('<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"><style>body{margin:0;font:14px system-ui}img{max-width:100%}[hidden]{display:none!important}</style></head><body>\n' + html)
    print(n, 'designs', json.dumps({k: v for k, v in data.items() if k not in ('groups', 'today')}), ref)
