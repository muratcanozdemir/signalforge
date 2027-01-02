#!/usr/bin/env python3
"""Makes crates/dsp/src/orchestra/tables.rs from the University of Iowa's Musical Instrument Samples.

Usage: python3 -I scripts/measure_orchestra.py SAMPLES_DIR

SAMPLES_DIR is where the recordings are kept, about 1.5 GB: what is missing is downloaded from
https://theremin.music.uiowa.edu/MIS.html, whose author offers them for any use. Needs numpy and
ffmpeg. Run `cargo fmt` afterwards.
"""
import pathlib
import re
import subprocess
import sys
import urllib.parse
import urllib.request

import numpy as np


BASE = "https://theremin.music.uiowa.edu/"
D = pathlib.Path(sys.argv[1])
OUT = pathlib.Path(__file__).resolve().parent.parent / "crates/dsp/src/orchestra/tables.rs"

# The page each instrument is listed on, and which of its files are needed.
pages = {"flute": "MISflute", "oboe": "MISoboe", "clarinet": "MISBbclarinet", "bassclarinet": "MISbassclarinet",
         "bassoon": "MISbassoon", "horn": "MISFrenchhorn", "trumpet": "MISBbtrumpet", "trombone": "MIStenortrombone",
         "tuba": "MIStuba", "violin": "MISviolin", "viola": "MISviola", "cello": "MIScello", "doublebass": "MISdoublebass",
         "xylophone": "MISxylophone", "marimba": "Mismarimba", "bells": "MISbells", "vibraphone": "Misvibraphone",
         "cymbals": "MIScymbals", "gongs": "MISgongtamtams", "handperc": "MIShandpercussion", "tambourine": "MIStambourines"}
keep = {
 "flute": r"flute\.(nonvib|novib|vib)\.(pp|ff)\.", "oboe": r"\.(pp|ff)\.", "clarinet": r"\.(pp|ff)\.", "bassclarinet": r"\.(pp|ff)\.",
 "bassoon": r"\.(pp|mf|ff)\.", "horn": r"\.(pp|mf|ff)\.", "trumpet": r"novib\.(pp|ff)\.", "trombone": r"\.(pp|ff)\.", "tuba": r"\.(pp|ff)\.",
 "violin": r"arco\.(pp|ff)\.", "viola": r"arco\..*(pp|ff)\.", "cello": r"arco\.(pp|ff)\.", "doublebass": r"arco\.(pp|ff)\.",
 "xylophone": r"hardrubber\.ff\.", "marimba": r"yarn\.ff\.", "bells": r"brass\.", "vibraphone": r"\.sustain\.ff\.",
 "cymbals": r"^(18crash|20crash)\.stick\.normal\.(pp|ff)\.", "gongs": r"^28tamtam\.ff", "handperc": r"triangle", "tambourine": r"^tambourine1\.normal\.ff"}


def fetch():
    for name, page in pages.items():
        folder = D / name
        folder.mkdir(parents=True, exist_ok=True)
        html = urllib.request.urlopen(BASE + page + ".html", timeout=60).read().decode("latin-1")
        for link in re.findall(r'href="([^"]+\.(?:aiff?|wav))"', html, re.I):
            leaf = link.rsplit("/", 1)[-1]
            # Names from the page are only ever plain file names here.
            if not re.fullmatch(r"[A-Za-z0-9_][A-Za-z0-9._ -]*", leaf) or not re.search(keep[name], leaf, re.I):
                continue
            path = folder / leaf
            if not path.exists():
                print("fetching", leaf, flush=True)
                url = BASE + urllib.parse.quote(link)
                path.write_bytes(urllib.request.urlopen(url, timeout=300).read(200_000_000))


fetch()

RATE = 44100
NAMES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
def midi(name, octave): return NAMES[name[0]] + (-1 if name.endswith("b") else 0) + 12 * (int(octave) + 1)
def hz(m): return 440 * 2 ** ((m - 69) / 12)
def load(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-protocol_whitelist", "file,pipe", "-i", str(path), "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"],
                         capture_output=True, check=True, timeout=120).stdout
    return np.frombuffer(raw, dtype=np.float32).astype(np.float64)
def span(name):
    """The first and last note a file says it holds."""
    notes = re.findall(r"(?<![A-Za-z])([A-G]b?)(\d)(?:([A-G]b?)(\d))?(?=\.)", name)
    if not notes: return None
    a, ao, b, bo = notes[-1]
    lo = midi(a, ao)
    hi = midi(b, bo) if b else lo
    return lo, hi if hi >= lo else hi + 12
def segments(x, quiet_db=34, least=0.25, hold=12):
    """Where the notes are: stretches above the silence between them."""
    hop = 441
    env = np.array([np.sqrt(np.mean(x[i:i + hop] ** 2)) for i in range(0, len(x) - hop, hop)])
    gate = max(env.max() * 10 ** (-quiet_db / 20), 4 * np.percentile(env, 3))
    on, out, gap = None, [], 0
    for i, e in enumerate(env):
        if e > gate:
            if on is None: on = i
            gap = 0
        elif on is not None:
            gap += 1
            if gap > hold:
                if (i - gap - on) * hop > least * RATE: out.append((on * hop, (i - gap + 1) * hop))
                on, gap = None, 0
    if on is not None and (len(env) - on) * hop > least * RATE: out.append((on * hop, len(env) * hop))
    return out
def spectrum(x, n=1 << 17):
    w = np.hanning(len(x))
    return np.abs(np.fft.rfft(x * w, n)) / w.sum() * 2
def pitch(x, low, high):
    """The note between low and high whose harmonics hold most of the sound, and its frequency."""
    s = spectrum(x[:RATE])
    bin_hz = RATE / (1 << 17)
    best = (0, 0, 0)
    for m in np.arange(low - 1.4, high + 1.4, 0.1):
        f = hz(m)
        score = 0.0
        for k in range(1, 9):
            if k * f > 16000: break
            i = int(round(k * f / bin_hz)); r = max(1, int(k * f * 0.006 / bin_hz))
            score += np.sqrt(s[i - r:i + r + 1].max()) * 0.85 ** (k - 1)
        if score > best[0]: best = (score, m, f)
    return int(round(best[1])), best[2]
def harmonics(x, f0, count):
    """The strength of each harmonic over a steady stretch, and how much of the sound is none of them."""
    n = 8192 if f0 > 120 else 16384
    w = np.hanning(n)
    frames = [x[i:i + n] for i in range(0, len(x) - n + 1, n // 4)] or [np.pad(x, (0, n - len(x)))[:n]]
    power = sum(np.abs(np.fft.rfft(f * w, 4 * n)) ** 2 for f in frames) / len(frames)
    b = RATE / (4 * n)
    amps, used = np.zeros(count), np.zeros(len(power), bool)
    for k in range(1, count + 1):
        c = k * f0
        if c > 0.45 * RATE: break
        half = max(min(c * 0.025, 0.45 * f0), 2 * RATE / n)
        i, j = int((c - half) / b), int((c + half) / b) + 1
        amps[k - 1] = 2 * np.sqrt(power[i:j].sum() / (w ** 2).sum() / (4 * n))
        used[i:j] = True
    lo, hi = int(0.7 * f0 / b), int(min(count * f0, 16000) / b)
    noise = power[lo:hi][~used[lo:hi]].sum() / max(power[lo:hi].sum(), 1e-20)
    return amps, noise

def split(x, expected, quiet_db=34, least=0.25):
    """The segments at whichever silence threshold finds as many notes as the file should hold,
    or failing that the nearest number."""
    best = []
    off = lambda s: (abs(len(s) - expected), len(s) < expected)
    for hold in (12, 5, 2):
        for db in (quiet_db, 40, 28, 24, 20, 17, 14, 11):
            s = segments(x, db, least, hold)
            if len(s) == expected: return s
            if not best or off(s) < off(best): best = s
    return best


H = 48
STRINGS = {"violin": [("sulG", 0), ("sulD", 62), ("sulA", 69), ("sulE", 76)],
           "viola": [("sulC", 0), ("sulG", 55), ("sulD", 62), ("sulA", 69)],
           "cello": [("sulC", 0), ("sulG", 43), ("sulD", 50), ("sulA", 57)],
           "doublebass": [("sulE", 0), ("sulA", 33), ("sulD", 38), ("sulG", 43)]}
WINDS = ["flute", "oboe", "clarinet", "bassclarinet", "bassoon", "horn", "trumpet", "trombone", "tuba"]

def notes(path):
    """(note, frequency, samples) for each note of one chromatic file."""
    x = load(path); lo, hi = span(path.name); segs = split(x, hi - lo + 1)
    got = [pitch(x[a + (b - a) // 5: b - (b - a) // 5], lo, hi) for a, b in segs]
    ordered = len(segs) == hi - lo + 1
    if ordered:
        out = []
        for i, ((a, b), (m, f)) in enumerate(zip(segs, got)):
            if m != lo + i:
                m = lo + i; _, f = pitch(x[a + (b - a) // 5: b - (b - a) // 5], m, m)
            out.append((m, f, x[a:b]))
        return out
    # Otherwise each note is the longest stretch found at its pitch.
    found = {}
    for (a, b), (m, f) in zip(segs, got):
        if lo <= m <= hi and (m not in found or b - a > len(found[m][2])):
            found[m] = (m, f, x[a:b])
    return [found[m] for m in sorted(found)]

def attack_of(x):
    hop = 220
    env = np.array([np.sqrt(np.mean(x[i:i + 2 * hop] ** 2)) for i in range(0, len(x) - 2 * hop, hop)])
    steady = np.median(env[len(env) // 4: 3 * len(env) // 4])
    a = np.argmax(env > 0.1 * steady); b = np.argmax(env > 0.7 * steady)
    return max(b - a, 1) * hop / RATE

def tone(m, f, x):
    middle = x[len(x) // 5: len(x) * 7 // 10]
    amps, noise = harmonics(x=middle, f0=f, count=H)
    return amps, noise, attack_of(x)

def code(amps):
    db = 20 * np.log10(np.maximum(amps, 1e-12) / amps.max())
    return [int(v) for v in np.clip(np.round(-2 * db), 0, 255)]

def pitched(name):
    files = sorted((D / name).iterdir())
    found = {}
    for dyn in ("pp", "mf", "ff"):
        table = {}
        for path in files:
            if f".{dyn}." not in path.name: continue
            if name in STRINGS:
                string = next(s for s, _ in STRINGS[name] if s in path.name)
            for m, f, x in notes(path):
                if name in STRINGS and string != [s for s, start in STRINGS[name] if m >= start][-1]: continue
                table[m] = tone(m, f, x)
        found[dyn] = table
    # Where a soft take is missing, the medium one stands in.
    for m, t in found.pop("mf").items():
        found["pp"].setdefault(m, t)
    both = sorted(set(found["pp"]) & set(found["ff"]))
    chosen = []
    for m in both:
        if not chosen or m - chosen[-1] >= 3: chosen.append(m)
    if chosen[-1] != both[-1]: chosen.append(both[-1])
    rows = [(m, code(found["pp"][m][0]), code(found["ff"][m][0])) for m in chosen]
    attack = float(np.median([found["ff"][m][2] for m in both]))
    noise = float(np.median([found["pp"][m][1] for m in both]))
    return rows, attack, noise

def decay_of(x, f, n=4096):
    """Seconds for one frequency to fall 60 dB."""
    hop = n // 4
    w = np.hanning(n); t = np.arange(n) / RATE
    probe = w * np.exp(-2j * np.pi * f * t)
    env = np.array([abs(np.dot(x[i:i + n], probe)) for i in range(0, len(x) - n, hop)])
    if len(env) < 4: return len(x) / RATE
    p = int(np.argmax(env)); db = 20 * np.log10(env[p:] / env[p] + 1e-9)
    end = int(np.argmax(db < -35)) or len(db)
    if end < 3: return 3 * hop / RATE
    slope = np.polyfit(np.arange(end) * hop / RATE, db[:end], 1)[0]
    return float(np.clip(-60 / min(slope, -1.0), 0.02, 30))

def peaks(x, count, floor_db=-50, apart=0.012, lowest=30):
    seg = x[:RATE // 2]
    n = 1 << 17
    w = np.exp(-np.arange(len(seg)) / (0.25 * RATE))
    # Faded at both ends, or the cuts show up as pitches of their own.
    for edge, ramp in ((slice(0, 220), np.linspace(0, 1, 220)), (slice(len(seg) - len(seg) // 2, None), np.linspace(1, 0, len(seg) // 2) ** 2)):
        w[edge] *= ramp
    s = np.abs(np.fft.rfft(seg * w, n))
    b = RATE / n
    idx = np.where((s[1:-1] > s[:-2]) & (s[1:-1] >= s[2:]))[0] + 1
    idx = idx[(idx * b > lowest) & (s[idx] > s.max() * 10 ** (floor_db / 20))]
    out = []
    for i in idx[np.argsort(-s[idx])]:
        f = i * b
        if any(abs(f - g) < max(apart * g, 12) for g, _ in out): continue
        out.append((f, s[i]))
        if len(out) == count: break
    return out

def bars(name):
    rows = {}
    for path in sorted((D / name).iterdir()):
        if not span(path.name) or (name == "bells" and ".ff" not in path.name and ".pp" in path.name): continue
        x0 = load(path); lo, hi = span(path.name)
        segs = split(x0, hi - lo + 1, quiet_db=40, least=0.08)
        for i, (a, b) in enumerate(segs):
            x = x0[a:b]
            m = lo + i if len(segs) == hi - lo + 1 else pitch(x[:RATE // 2], lo, hi)[0]
            if m in rows or len(x) < 4096: continue
            ps = peaks(x, 12, floor_db=-30 if name == "xylophone" else -40, apart=0.12, lowest=hz(m) * 0.8)
            if not ps: continue
            f0 = hz(m)
            modes = [(f / f0, a_, decay_of(x, f, 2048 if f > 500 else 4096)) for f, a_ in ps]
            top = max(a_ for _, a_, _ in modes)
            modes = sorted([(r, a_ / top, t) for r, a_, t in modes if a_ / top > 0.015 and r > 0.96])[:8]
            rows[m] = modes
    ms = sorted(rows); chosen = []
    for m in ms:
        if not chosen or m - chosen[-1] >= 4: chosen.append(m)
    if chosen[-1] != ms[-1]: chosen.append(ms[-1])
    return [(m, rows[m]) for m in chosen]

def hit(name, match, late=0.0):
    path = next(p for p in sorted((D / name).iterdir()) if re.search(match, p.name))
    x = load(path); a, b = segments(x, quiet_db=50, least=0.1)[0]; x = x[a + int(late * RATE):b]
    ps = peaks(x, 72, floor_db=-60 if name == "gongs" else -45, apart=0.004, lowest=35)
    top = max(a_ for _, a_ in ps)
    return [(f, a_ / top, decay_of(x, f)) for f, a_ in sorted(ps)], path.name

def rust_f(v): return f"{v:.4g}" if "." in f"{v:.4g}" or "e" in f"{v:.4g}" else f"{v:.4g}.0"

lines = ["//! Written by `scripts/measure_orchestra.py` from the University of Iowa's Musical Instrument",
         "//! Samples, which Lawrence Fritts recorded in an anechoic room and offers for any use. Only these",
         "//! measurements are kept here, no recording. Do not edit by hand.", "",
         "use super::{Bar, Mode, Sustained, Tone};", ""]
for name in WINDS + list(STRINGS):
    rows, attack, noise = pitched(name)
    print(f"{name:14s} notes {len(rows):2d} {rows[0][0]}..{rows[-1][0]} attack {attack:.3f} noise {noise:.4f}", flush=True)
    U = name.upper()
    lines.append(f"#[rustfmt::skip]\npub static {U}: Sustained = Sustained {{\n    attack: {rust_f(attack)},\n    noise: {rust_f(noise)},\n    tones: &[")
    for m, soft, loud in rows:
        lines.append(f"        Tone {{ midi: {m}, soft: {soft}, loud: {loud} }},")
    lines.append("    ],\n};\n")
for name in ["xylophone", "marimba", "bells", "vibraphone"]:
    rows = bars(name)
    print(f"{name:14s} notes {len(rows):2d} {rows[0][0]}..{rows[-1][0]} first modes {[round(r,2) for r,_,_ in rows[len(rows)//2][1]]}", flush=True)
    lines.append(f"#[rustfmt::skip]\npub static {name.upper()}: &[Bar] = &[")
    for m, modes in rows:
        body = ", ".join(f"Mode({rust_f(r)}, {rust_f(a)}, {rust_f(t)})" for r, a, t in modes)
        lines.append(f"    Bar {{ midi: {m}, modes: &[{body}] }},")
    lines.append("];\n")
for const, name, match in [("CYMBAL", "cymbals", r"18crash.*\.ff"), ("GONG", "gongs", r"28tamtam"),
                           ("TRIANGLE", "handperc", r"^6triangle\.ff"), ("TAMBOURINE", "tambourine", r"normal\.ff")]:
    modes, file = hit(name, match, late=1.0 if const == "GONG" else 0.0)
    print(f"{const:14s} {len(modes)} modes from {file}, longest {max(t for *_, t in modes):.1f} s", flush=True)
    lines.append(f"/// Frequencies in Hz, from `{file}`.\n#[rustfmt::skip]\npub static {const}: &[Mode] = &[")
    lines += [f"    Mode({rust_f(f)}, {rust_f(a)}, {rust_f(t)})," for f, a, t in modes]
    lines.append("];\n")
OUT.write_text("\n".join(lines))
