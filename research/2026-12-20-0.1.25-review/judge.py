import json, re, sys

class Judge:
    def run(self, paths):
        for path in paths:
            data = json.load(open(path))
            only_file = other = 0
            for case in data["cases"]:
                if "inside" in case["case"] and "link" not in case["case"]:
                    continue
                if "start-folder-file" in case["case"] and data.get("mode") == "dot":
                    continue
                if not case["differing"]:
                    continue
                answers = case["answers"]
                states = list(answers)
                plain = lambda state, way: re.sub(r'\\?"file\\?":\\?"[^"\\]*\\?"', "FILE", re.sub(r'"version":\d+', "", answers[state][way][1]).replace("// " + state, "// S"))
                reduced = all(plain(state, way) == plain(states[0], way) for state in states for way in answers[state])
                if reduced:
                    only_file += 1
                else:
                    other += 1
                    print("  OTHER DIFFERENCE:", case["case"], case["differing"])
            print(path.split("/")[-2] + "/" + path.split("/")[-1], "cases differing only in the file of a diagnostic:", only_file, "| differing otherwise:", other, "| leaks:", sum(1 for c in data["cases"] if c["leaks"]), "| log holds secret:", data["log_holds_secret"])

Judge().run(sys.argv[1:])
