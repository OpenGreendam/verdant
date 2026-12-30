#!/usr/bin/env python3
"""Build the Chinese and Japanese faces that Verdant embeds.

Input: the complete woff2 files of @ibm/plex-sans-sc 1.1.0 and NotoSansCJK-Regular.ttc
of Debian's fonts-noto-cjk 1:20230817+repack1-3, both under the SIL OFL 1.1.

    pip install fonttools brotli
    build-cjk.py <plex woff2 directory> <NotoSansCJK-Regular.ttc>

GPUI centres the box from ascent to descent, not the ink. All faces therefore get
the box of Inter, whose centre is the middle of its capitals: a label stands in the
middle of its control in either script, and a line that mixes them keeps one baseline.
"""
import sys
from pathlib import Path

from fontTools import subset
from fontTools.pens.boundsPen import BoundsPen
from fontTools.ttLib import TTFont

FONTS = Path(__file__).resolve().parents[2] / "frontend/crates/verdant-app/assets/fonts"
FAMILY = "Verdant Sans SC"
# The regular of Plex is thinner than that of Inter; its "Text" weight is the match.
FACES = [("Text", "Regular", 400), ("Medium", "Medium", 500), ("SemiBold", "SemiBold", 600)]


def charset(encodings):
    found = set()
    for encoding, lead in encodings:
        for a in lead:
            for b in range(0x40, 0xFF):
                try:
                    found.update(map(ord, bytes([a, b]).decode(encoding)))
                except UnicodeDecodeError:
                    pass
    return {c for c in found if c >= 0x80 and not 0xE000 <= c < 0xF900}


def wanted():
    han = charset([("gb2312", range(0xA1, 0xF8)), ("big5", range(0xA1, 0xC7)), ("shift_jis", [*range(0x81, 0xA0), *range(0xE0, 0xEB)])])
    ranges = [(0x2190, 0x2300), (0x3000, 0x3100), (0x31F0, 0x3200), (0xFF01, 0xFFE7)]
    return han | {c for a, b in ranges for c in range(a, b)}


def finish(font, family, style, weight, box, output):
    ascent, descent = (round(v * font["head"].unitsPerEm) for v in box)
    hhea, os2 = font["hhea"], font["OS/2"]
    hhea.ascent, hhea.descent, hhea.lineGap = ascent, descent, 0
    os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap = ascent, descent, 0
    os2.usWinAscent, os2.usWinDescent, os2.usWeightClass = ascent, -descent, weight
    names = font["name"]
    for id in (1, 2, 3, 4, 6, 16, 17, 21, 22, 25):
        names.removeNames(nameID=id)
    full = f"{family} {style}"
    values = {1: family if style == "Regular" else full, 2: "Regular", 3: f"Verdant: {full}", 4: full,
              6: full.replace(f" {style}", "").replace(" ", "") + f"-{style}", 16: family, 17: style}
    for id, value in values.items():
        names.setName(value, id, 3, 1, 0x409)
    font.flavor = None
    font.save(FONTS / output)
    glyphs, cmap = font.getGlyphSet(), font.getBestCmap()
    middle = []
    for c in map(ord, "选择范围音频片段轨道属性设置渲染词典"):
        if c in cmap:
            pen = BoundsPen(glyphs)
            glyphs[cmap[c]].draw(pen)
            middle.append((pen.bounds[1] + pen.bounds[3]) / 2 / font["head"].unitsPerEm)
    centre = f", ink {sum(middle) / len(middle):.4f}" if middle else ""
    print(f"{output}: {len(cmap)} characters, box centre {sum(box) / 2:.4f}{centre} em")


def cut(font, characters):
    options = subset.Options(hinting=False, layout_features=["*"], name_IDs=["*"], notdef_outline=True)
    options.drop_tables += ["meta"]
    tool = subset.Subsetter(options)
    tool.populate(unicodes=characters)
    tool.subset(font)


def main(plex, noto):
    inter = TTFont(FONTS / "Inter-Regular.otf")
    box = [v / inter["head"].unitsPerEm for v in (inter["hhea"].ascent, inter["hhea"].descent)]
    # GPUI does not load a face without the letter m.
    latin = set(range(0x20, 0x7F))
    characters = wanted() - set(inter.getBestCmap())
    for source, style, weight in FACES:
        font = TTFont(plex / f"IBMPlexSansSC-{source}.woff2")
        cmap = font.getBestCmap()
        cut(font, characters | latin)
        finish(font, FAMILY, style, weight, box, f"VerdantSansSC-{style}.otf")
    rest = characters - set(cmap)
    font = TTFont(noto, fontNumber=2)
    rest &= set(font.getBestCmap())
    cut(font, rest | latin)
    finish(font, f"{FAMILY} Rest", "Regular", 400, box, "VerdantSansSCRest-Regular.otf")


main(Path(sys.argv[1]), Path(sys.argv[2]))
