from violin import *
D = {}
def design(f): D[f.__name__] = f; return f

@design
def today():
    return job().build()

@design
def arch_wood():
    j = job(); body(j, lambda p: WOOD, gloss=1.0); return j.build()

@design
def stained():
    j = job()
    body(j, lambda p: purfle(p, shade(MAPLE, 0.9), COL), gloss=1.0)
    return j.build()

@design
def top():
    j = job()
    body(j, lambda p: COL, ribs=WOOD, gloss=1.0)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/v_sheet.png', cols=2))
