"""Make Barlow's tabular-figure fonts from the bundled Barlow fonts.

egui shapes no OpenType features, so it cannot turn on Barlow's `tnum`.
This copies each bundled font, maps the digits to the glyphs `tnum` would
choose, and names the copy "Barlow Tabular". Run it after the bundled fonts
change:

    uv run --with fonttools python3 scripts/tabular-fonts.py
"""

from pathlib import Path

from fontTools.ttLib import TTFont

FONTS = Path(__file__).resolve().parent.parent / "assets" / "fonts"


def tabular_glyphs(font: TTFont) -> dict[str, str]:
    """The glyph `tnum` substitutes for each glyph it changes."""
    gsub = font["GSUB"].table
    mapping: dict[str, str] = {}
    for record in gsub.FeatureList.FeatureRecord:
        if record.FeatureTag != "tnum":
            continue
        for index in record.Feature.LookupListIndex:
            for table in gsub.LookupList.Lookup[index].SubTable:
                mapping.update(getattr(table, "mapping", {}))
    return mapping


def make(weight: str) -> None:
    font = TTFont(FONTS / f"Barlow-{weight}.ttf")
    tabular = tabular_glyphs(font)
    digits = [ord(digit) for digit in "0123456789"]
    for table in font["cmap"].tables:
        for code in digits:
            glyph = table.cmap.get(code)
            if glyph in tabular:
                table.cmap[code] = tabular[glyph]
    for record in font["name"].names:
        text = record.toUnicode()
        if "Barlow" in text:
            record.string = text.replace("Barlow", "Barlow Tabular", 1)
    font.save(FONTS / f"Barlow-Tabular-{weight}.ttf")


for weight in ("400", "600"):
    make(weight)
