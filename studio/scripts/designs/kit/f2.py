from f1 import *
for k in ('halves', 'keyline', 'dashes', 'stars', 'etched', 'icicles', 'joint_fades', 'lip_', 'body_', 'rising'): D.pop(k)
BLK = Flat(BLACK, spec=0.3)

@design
def black_head():
    j = job(); by_sec(j, head=BLK, body=COL, foot=BLK); joints(j, SILVER); keys(j, BLACK, which=range(6)); keys(j, PALE, emit=True, which=[6]); lip(j, PALE, emit=True); return j.build()

@design
def keys_():
    j = job(); keys(j, PALE, emit=True); lip(j, PALE, emit=True); return j.build()

@design
def wand():
    j = job()
    tube(j, lambda c: WHITE if min(c.s, L - c.s) < 0.26 else BLK, ds=0.013); keys(j, BLACK); lip(j, BLACK); crown(j, WHITE, emit=True); bore(j, PALE); return j.build()

@design
def ice_gold():
    j = job(); plain(j, COL); joints(j, GOLD); keys(j, GOLD); lip(j, GOLD); crown(j, GOLD); return j.build()

@design
def key_scale():
    j = job(); cols = [NAVY, mix(NAVY, STEEL, 0.6), STEEL, mix(STEEL, SKY, 0.6), SKY, COL, WHITE]
    for k in range(7): keys(j, cols[k], emit=True, which=[k], chim=shade(cols[k], 0.8))
    return j.build()

@design
def bamboo():
    j = job(); nodes = [0.0, 0.20, 0.42, S_HEAD] + [(a + b) / 2 for a, b in zip(KEY_S, KEY_S[1:])] + [L]
    def f(c):
        i = max(k for k, e in enumerate(nodes) if c.s >= e); i = min(i, len(nodes) - 2)
        a, b = nodes[i], nodes[i + 1]
        if c.s - a < 0.016 and i > 0: return NAVY
        return ev([WHITE, PALE, COL, SKY, mix(SKY, STEEL, 0.5)], (c.s - a) / (b - a))
    tube(j, f, ds=0.008); return j.build()

@design
def lighthouse():
    j = job()
    def f(c):
        if c.s > L - 0.20: return BLK if c.s < L - 0.12 else Flat(WHITE, emit=True, spec=0.0)
        return WHITE if int(c.s / 0.2245) % 2 == 0 else NAVY
    tube(j, f, ds=0.0102); ring(j, L - 0.20, BLACK, 0.03, grow=1.4); ring(j, L - 0.01, BLACK, 0.02, grow=1.3); bore(j, WHITE); keys(j, PALE, emit=True); return j.build()

@design
def touch():
    j = job()
    def f(c):
        d = min(abs(c.s - ks) for ks in KEY_S[:3])
        return ev([WHITE, PALE, SKY, STEEL, NAVY, NAVY], d / 0.30)
    tube(j, f, ds=0.01); keys(j, WHITE, emit=True, which=range(3)); keys(j, STEEL, which=range(3, 7)); return j.build()


if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    per = 9
    for i in range(0, len(names), per):
        show([(n, D[n]()) for n in names[i:i + per]], f'{S}/fl_{sys.argv[1]}{i // per}.png')
        print('sheet', i // per, names[i:i + per])
