"""Export the picked colour designs as painted model JSON (one process per instrument module)."""
import os, sys, json, subprocess
PICKS = [('d5', 'lacquer'), ('v3', 'baroque'), ('c2', 'neon'), ('p2', 'belt'), ('k3', 'vinyl'), ('a3', 'key_fade'), ('t2', 'ember'),
         ('o3', 'equaliser'), ('e2', 'mortar'), ('m2', 'curtain'), ('f2', 'three'), ('s2', 'cover_swirl'), ('h2', 'ember'), ('ti2', 'tempered'), ('pc1', 'gold_trim'), ('tb1', 'rose_brass'),
         ('hp1', 'dusk'), ('ce1', 'classic_burst'), ('el1', 'racing'), ('bp1', 'bright_watch'), ('uk1', 'palms'), ('sy1', 'reverse_keys'), ('tn1', 'spiral'), ('cb1', 'royal_gold'), ('vi1', 'peacock_gold'), ('bs1', 'black_to_coral'), ('as1', 'silver_violet'), ('ts1', 'lantern'), ('bn1', 'green_rings'), ('bc1', 'night_sky'), ('ob1', 'rosewood'), ('bq1', 'wings'), ('cf1', 'red_lacquer'), ('eh1', 'black_mauve'), ('bh1', 'racing_stripe'), ('op1', 'silver_olive'),
    ('bg1', 'pale_burst'), ('sn1', 'blackout'), ('ml1', 'gold_trim'), ('fh1', 'camo'), ('co1', 'wine_rose'), ('ss1', 'black_gold'), ('ck1', 'deep_sea'), ('sq1', 'yellow_body'), ('oc1', 'amber_burst'), ('zc1', 'brass_bell'), ('ac1', 'cherry_burst'), ('bd1', 'slate_ring')]
OUT = os.environ.get('DESIGNS_OUT', '.')
if __name__ == '__main__':
    if len(sys.argv) == 3:
        import importlib
        M = importlib.import_module(sys.argv[1])
        m = M.D[sys.argv[2]]()
        keys = ('P', 'n', 'rgb', 'two', 'emit', 'gid', 'spec')
        faces = [{k: (f[k].tolist() if hasattr(f[k], 'tolist') else f[k]) for k in keys} for f in m['faces']]
        def clean(v):
            if isinstance(v, (list, tuple)): return [clean(x) for x in v]
            if isinstance(v, bool): return v
            if hasattr(v, 'item'): v = v.item()
            return v
        faces = [{k: clean(v) for k, v in f.items()} for f in faces]
        json.dump({'faces': faces}, open(f'{OUT}/{M.NAME}.json', 'w'))
        print(M.NAME, len(faces))
    else:
        for mod, slug in PICKS:
            subprocess.run([sys.executable, __file__, mod, slug], check=True)
