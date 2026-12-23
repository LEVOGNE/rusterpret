import sys


class Ranges:
    def __init__(self, folder):
        self.folder = folder
        self.points = set()

    def marks(self):
        first = None
        for line in open(f"{self.folder}/UnicodeData.txt", encoding="utf-8"):
            fields = line.split(";")
            code, name, category = int(fields[0], 16), fields[1], fields[2]
            if name.endswith(", First>"):
                first = code
                continue
            start = first if name.endswith(", Last>") and first is not None else code
            first = None
            if category in ("Mn", "Mc", "Me", "Cf"):
                self.points.update(range(start, code + 1))

    def ignorable(self):
        for line in open(f"{self.folder}/DerivedCoreProperties.txt", encoding="utf-8"):
            body = line.split("#")[0].strip()
            if not body:
                continue
            span, name = (part.strip() for part in body.split(";")[:2])
            if name != "Default_Ignorable_Code_Point":
                continue
            ends = span.split("..")
            self.points.update(range(int(ends[0], 16), int(ends[-1], 16) + 1))

    def merged(self):
        spans = []
        for point in sorted(self.points):
            if spans and spans[-1][1] + 1 == point:
                spans[-1][1] = point
            else:
                spans.append([point, point])
        return spans

    def written(self):
        self.marks()
        self.ignorable()
        spans = self.merged()
        print(f"    const SKIPPED: [(u32, u32); {len(spans)}] = [")
        for start, end in spans:
            print(f"        (0x{start:04x}, 0x{end:04x}),")
        print("    ];")


Ranges(sys.argv[1]).written()
