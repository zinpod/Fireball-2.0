"""Rebuild the overlay fonts from the launcher's Inter and Barlow Condensed.

Requires fonttools[woff] (tested with 4.66.0).
"""

from pathlib import Path

from fontTools import subset
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.reorderGlyphs import reorderGlyphs
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from fontTools.varLib.instancer import instantiateVariableFont

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[2] / "launcher/src/fonts"
# (face, launcher font, weight to pin or None for a static font, units per em, capital height)
FACES = [
    ("Regular", "inter-latin", 480, 2048, 1490),
    ("SemiBold", "inter-latin", 650, 2048, 1490),
    ("Bold", "inter-latin", 750, 2048, 1490),
    ("Heading", "barlow-condensed-latin-700", None, 1000, 700),
    ("Display", "barlow-condensed-latin-800", None, 1000, 700),
]
# Barlow Condensed has no vertical arrows: only Inter draws them.
CHARS = [*range(32, 127), *range(160, 256), *map(ord, "…‘’“”–↑↓−")]
# Pairs worth a kern entry. The table is limited to 64 KiB.
KERNED = [*range(33, 127), *map(ord, "‘’“”–")]


def lookups(font, table, feature):
    layout = font[table].table
    record = next(item for item in layout.FeatureList.FeatureRecord if item.FeatureTag == feature)
    return [layout.LookupList.Lookup[index] for index in record.Feature.LookupListIndex]


def tabular_digits(font):
    # ab_glyph reads the cmap directly, without applying GSUB.
    [lookup] = lookups(font, "GSUB", "tnum")
    [table] = lookup.SubTable
    table = getattr(table, "ExtSubTable", table)
    digits = {d: table.mapping[font.getBestCmap()[d]] for d in range(ord("0"), ord("9") + 1)}
    for cmap in font["cmap"].tables:
        if cmap.isUnicode():
            cmap.cmap.update(digits)
    assert len({font["hmtx"][g][0] for g in digits.values()}) == 1


def pair_values(lookup, glyphs):
    # The first subtable that covers a pair decides it, even with a zero.
    pairs = {}
    for table in lookup.SubTable:
        table = getattr(table, "ExtSubTable", table)
        assert table.LookupType == 2 and table.ValueFormat2 == 0
        covered = set(table.Coverage.glyphs)
        for left in glyphs:
            if left not in covered:
                continue
            if table.Format == 1:
                for pair in table.PairSet[table.Coverage.glyphs.index(left)].PairValueRecord:
                    pairs.setdefault((left, pair.SecondGlyph), pair.Value1.XAdvance if pair.Value1 else 0)
            else:
                row = table.Class1Record[table.ClassDef1.classDefs.get(left, 0)]
                for right in glyphs:
                    value = row.Class2Record[table.ClassDef2.classDefs.get(right, 0)].Value1
                    pairs.setdefault((left, right), getattr(value, "XAdvance", 0) if value else 0)
    return pairs


def legacy_kern(font):
    cmap = font.getBestCmap()
    glyphs = list(dict.fromkeys(cmap[c] for c in KERNED))
    total = {}
    for lookup in lookups(font, "GPOS", "kern"):
        for pair, amount in pair_values(lookup, glyphs).items():
            if pair[1] in glyphs:
                total[pair] = total.get(pair, 0) + amount
    # Figures stay put: digits never kern against each other.
    digits = {cmap[d] for d in range(ord("0"), ord("9") + 1)}
    marks = {cmap[ord(c)] for c in ".,%"}
    kern = KernTable_format_0()
    kern.version = 0
    kern.coverage = 1
    kern.kernTable = {
        (a, b): amount for (a, b), amount in total.items()
        if amount and not (a in digits and b in digits | marks) and not (a in marks and b in digits)
    }
    assert 0 < len(kern.kernTable) < 10000
    font["kern"] = newTable("kern")
    font["kern"].version = 0
    font["kern"].kernTables = [kern]


def flatten_composites(font):
    # Reordering the glyphs would leave a composite with the wrong parts,
    # and without composites the subsetter can drop the parts too.
    glyphs = font.getGlyphSet()
    flat = {}
    for name in font.getGlyphOrder():
        if font["glyf"][name].isComposite():
            outline = DecomposingRecordingPen(glyphs)
            glyphs[name].draw(outline)
            pen = TTGlyphPen(None)
            outline.replay(pen)
            flat[name] = pen.glyph()
    for name, glyph in flat.items():
        font["glyf"][name] = glyph


def make_face(face, source, weight, em, capital):
    font = TTFont(SOURCE / f"{source}.woff2", recalcTimestamp=False)
    font.flavor = None
    if weight is not None:
        instantiateVariableFont(font, {"wght": weight}, inplace=True)
    flatten_composites(font)
    tabular_digits(font)
    options = subset.Options(hinting=False, layout_features=["kern"], name_IDs=[0, 13, 14])
    options.drop_tables += ["STAT", "gasp"]
    keep = subset.Subsetter(options=options)
    keep.populate(unicodes=CHARS)
    keep.subset(font)
    legacy_kern(font)
    for tag in ("GPOS", "GDEF", "GSUB"):
        if tag in font:
            del font[tag]

    # Give each instance its own name instead of the source font's.
    family = f"Overlay {face}"
    for key, value in [(1, family), (2, "Regular"), (4, family), (6, f"Overlay-{face}")]:
        font["name"].setName(value, key, 3, 1, 0x409)
    # Consecutive glyph IDs let the cmap encode whole ranges at once.
    order = [".notdef", *font.getBestCmap().values(), *font.getGlyphOrder()]
    reorderGlyphs(font, list(dict.fromkeys(order)))
    assert font["head"].unitsPerEm == em and font["OS/2"].sCapHeight == capital
    for name in font.getBestCmap().values():
        glyph = font["glyf"][name]
        glyph.recalcBounds(font["glyf"])
        assert not glyph.numberOfContours or abs(glyph.xMin - font["hmtx"][name][1]) <= 1, name
    font.save(HERE / f"{face}.ttf")


if __name__ == "__main__":
    for name in ("Inter", "BarlowCondensed"):
        lines = (SOURCE / f"OFL-{name}.txt").read_text(encoding="utf-8").splitlines()
        text = "".join(line.rstrip() + "\n" for line in lines)
        (HERE / f"OFL-{name}.txt").write_text(text, encoding="utf-8", newline="\n")
    for face in FACES:
        make_face(*face)
