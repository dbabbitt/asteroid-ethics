#!/usr/bin/env python3
"""Which branches of a table does no comparison with another table ever reach?

    python3 scripts/coverage.py WORKDIR

Every table is run through all its cases by its own check, so that alone always covers it, and says nothing. A sentence that is too wide shows up only beside
another table (docs/patterns.md). So here only the checks run that docs/tests.md names as comparisons of a table, and what is listed are the outcomes, true or false, of single
conditions in that table that none of them brought about. WORKDIR is new, and outside the repository; nothing in the repository is changed. Takes a minute or two.
Needs llvm-profdata and llvm-cov of the version that rustc was built with (LLVM=-21 for a suffix to their names, say).
"""
import glob, json, os, re, shutil, subprocess, sys
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(os.environ.get('AE_SELF', __file__)))); WORK = os.path.abspath(sys.argv[1]); LLVM = os.environ.get('LLVM', '')
if os.path.commonpath([ROOT, WORK]) == ROOT or os.path.exists(WORK): sys.exit('WORKDIR has to be new, and outside the repository')
page = open(ROOT + '/docs/tests.md').read().split('## Which tables have been compared')[1].split('\n## ')[0]
rows = [[c.strip() for c in l.strip('|').split(' | ')] for l in page.split('\n') if l.startswith('| ')]
table = {r[0]: r[1].strip('`') for r in rows if len(r) == 3 and r[1].startswith('`')}
beside = {t: sorted({c for r in rows if len(r) == 4 and r[2] == 'compared' and t in r[:2] for c in re.findall(r'`(\w+)`', r[3])}) for t in table}

# and the checks that put a table beside results that have no table of their own
for t, names in re.findall(r'^\*Beside results without a table, (.+?):\* (.+)$', page, re.M): beside[t] = sorted({*beside[t], *re.findall(r'`(\w+)`', names)})

shutil.copytree(ROOT + '/rust/justify/src', WORK + '/src'); os.chdir(WORK)
if os.path.exists(ROOT + '/rust/Cargo.lock'): shutil.copy(ROOT + '/rust/Cargo.lock', 'Cargo.lock')
open('Cargo.toml', 'w').write('[workspace]\n[package]\nname = "ae-justify"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\nrayon = "1"\nrustc-hash = "2"\n[profile.release]\nopt-level = 1\n')
for f in glob.glob('src/second/*.rs'):
    s = open(f).read(); open(f, 'w').write(re.sub(r'include_str!\("[./]*docs/', 'include_str!("' + ROOT + '/docs/', s))
names = sorted({c for v in beside.values() for c in v})
open('src/second/mod.rs', 'a').write('\npub fn run_named(n: &str) -> bool { match n { ' + ' '.join('"%s" => %s().is_ok(),' % (n, n) for n in names) + ' _ => false } }\n')
open('src/main.rs', 'w').write('fn main() { for a in std::env::args().skip(1) { assert!(ae_justify::second::run_named(&a), "{a} fails"); } }\n')
env = dict(os.environ, CARGO_TARGET_DIR=WORK + '/target', RUSTC_BOOTSTRAP='1', RUSTFLAGS='-Cinstrument-coverage -Zcoverage-options=condition', LLVM_PROFILE_FILE=WORK + '/build-%p.profraw')
subprocess.run(['cargo', 'build', '--release', '--quiet'], check=True, env=env)
B = 'target/release/ae-justify'; src = open('src/second/tables.rs').read().split('\n'); left = total = 0
for t, fn in table.items():
    if not beside[t]: print(f'{t}: compared with none'); continue
    subprocess.run([B] + beside[t], check=True, env=dict(os.environ, LLVM_PROFILE_FILE=WORK + '/t.profraw'))
    subprocess.run(['llvm-profdata' + LLVM, 'merge', '-o', 't.profdata', 't.profraw'], check=True)
    d = json.loads(subprocess.run(['llvm-cov' + LLVM, 'export', B, '-instr-profile=t.profdata', WORK + '/src/second/tables.rs'], check=True, capture_output=True, text=True).stdout)
    at = next(i for i, l in enumerate(src) if re.match(r'(pub(\(super\))? )?fn %s\b' % fn, l)) + 1; end = next(i for i in range(at, len(src)) if src[i] == '}') + 1
    br = {}
    for l1, c1, l2, c2, yes, no, *_ in d['data'][0]['files'][0]['branches']:
        if at <= l1 <= end: b = br.setdefault((l1, c1, l2, c2), [0, 0]); b[0] += yes; b[1] += no
    miss = [(k, 'true' if not v[0] else 'false') for k, v in sorted(br.items()) if (not v[0]) != (not v[1])]; never = [k for k, v in sorted(br.items()) if not v[0] and not v[1]]
    n = len(miss) + 2 * len(never); left += n; total += 2 * len(br)
    print(f"{t} (`{fn}`), beside {len(beside[t])} others: {n} of {2 * len(br)} outcomes never come about")
    say = lambda k: (src[k[0] - 1][k[1] - 1:k[3] - 1] if k[0] == k[2] else src[k[0] - 1].strip())[:90]
    for k, v in miss: print(f'  {k[0]}: `{say(k)}` is never {v}')
    for k in never: print(f'  {k[0]}: `{say(k)}` is never asked')
print(f'{left} of {total}')
