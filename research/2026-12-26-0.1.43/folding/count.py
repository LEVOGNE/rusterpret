import sys
import unicodedata


class Folding:
    PREFIX = ".rusterpret-copy-"

    def found(self):
        letters = set(self.PREFIX)
        for point in range(0x80, 0x110000):
            letter = chr(point)
            if unicodedata.category(letter) in ("Cs", "Cn"):
                continue
            folded = unicodedata.normalize("NFD", unicodedata.normalize("NFD", letter).casefold())
            if folded and all(ord(part) < 0x80 for part in folded) and set(folded.lower()) <= letters:
                yield point, unicodedata.name(letter, "?"), folded

    def told(self):
        print(f"Unicode {unicodedata.unidata_version}, Python {sys.version.split()[0]}")
        print(f"code points above ASCII whose NFD and full case folding consist of letters of {self.PREFIX!r} alone:")
        for point, name, folded in self.found():
            print(f"U+{point:04X} {name} -> {folded}")


Folding().told()
