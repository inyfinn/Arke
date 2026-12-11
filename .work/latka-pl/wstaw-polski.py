"""Łatka PL dla Arke: wstawia polskie teksty (pl.json) do crates/*/locales/*.yml.

Uruchom z katalogu repo:  python .work/latka-pl/wstaw-polski.py [--zapisz-z-repo]

- Bez argumentu: dopisuje `pl:` do każdego klucza, który go nie ma (z pl.json),
  dodaje formy `_few` i nowe klucze łatki (nowe_klucze), raportuje klucze bez polskiego.
  Powtórne uruchomienie niczego nie psuje (klucze z `pl:` są pomijane).
- --zapisz-z-repo: odwrotnie, zbiera obecne `pl:` z yml do pl.json (po ręcznych poprawkach).
"""

import glob
import json
import os
import re
import sys

import yaml

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(HERE, "pl.json")
LANGS = ["en", "zh-TW", "zh-CN", "de", "es", "pt-BR", "ja", "ru", "fr", "ko"]
KEY = re.compile(r"^([^\s#][^:]*):\s*$")


def files():
    return sorted(f.replace(os.sep, "/") for f in glob.glob("crates/*/locales/*.yml"))


def q(text):
    return json.dumps(text, ensure_ascii=False)


def collect():
    data = json.load(open(DATA, encoding="utf-8"))
    for f in files():
        for k, v in (yaml.safe_load(open(f, encoding="utf-8")) or {}).items():
            if isinstance(v, dict) and "pl" in v:
                data["pl"][k] = v["pl"]
    json.dump(data, open(DATA, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("zapisano", len(data["pl"]), "tekstow")


def insert():
    data = json.load(open(DATA, encoding="utf-8"))
    pl, extra = data["pl"], data["nowe_klucze"]
    missing = []
    for f in files():
        text = open(f, encoding="utf-8", newline="").read()
        lines = text.split("\n")
        starts = [i for i, l in enumerate(lines) if KEY.match(l) and not l.startswith("_version")]
        present = {KEY.match(lines[i]).group(1).strip() for i in starts}
        add_at = {}
        for n, s in enumerate(starts):
            e = starts[n + 1] if n + 1 < len(starts) else len(lines)
            while e - 1 > s and (not lines[e - 1].strip() or lines[e - 1].lstrip().startswith("#")):
                e -= 1
            key = KEY.match(lines[s]).group(1).strip()
            block = lines[s + 1 : e]
            add = []
            if not any(l.startswith("  pl:") for l in block):
                if key in pl:
                    add.append("  pl: " + q(pl[key]))
                else:
                    missing.append(key)
            if key.endswith("_other"):
                few = key[: -len("_other")] + "_few"
                if few in pl and few not in present:
                    add += [few + ":"] + [l for l in block if not l.startswith("  pl:")]
                    add.append("  pl: " + q(pl[few]))
            if add:
                add_at[e] = add
        out = []
        for i, l in enumerate(lines):
            out += add_at.get(i, [])
            out.append(l)
        out += add_at.get(len(lines), [])
        tail = []
        for key, info in extra.items():
            if info["file"] == f and key not in present:
                tail.append(key + ":")
                tail += ["  %s: %s" % (lang, q(info["en"])) for lang in LANGS]
                tail.append("  pl: " + q(pl.get(key, info["en"])))
        if tail:
            if out and out[-1] == "":
                out = out[:-1] + tail + [""]
            else:
                out += tail
        new = "\n".join(out)
        if new != text:
            open(f, "w", encoding="utf-8", newline="").write(new)
            yaml.safe_load(open(f, encoding="utf-8"))
    print("klucze bez polskiego (zostaja po angielsku):", len(missing))
    for k in missing[:50]:
        print("  ", k)


if __name__ == "__main__":
    collect() if "--zapisz-z-repo" in sys.argv else insert()
