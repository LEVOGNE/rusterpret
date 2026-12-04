import json
import os
import subprocess
import sys


class ClaudeRun:
    KEPT = (
        "HOME",
        "TMPDIR",
        "LANG",
        "USER",
        "LOGNAME",
        "SHELL",
        "ANTHROPIC_BASE_URL",
        "_CLAUDE_CODE_ASSUME_FIRST_PARTY_BASE_URL",
        "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC",
    )

    def __init__(self, base, engine, prompt_file, port, limit):
        self.base = base
        self.engine = engine
        self.port = port
        self.limit = limit
        self.site = os.path.join(base, "claude", "site")
        self.out = os.path.join(base, "claude", "out")
        with open(prompt_file, encoding="utf-8") as source:
            self.prompt = source.read().rstrip("\n")

    def settings(self):
        with open(os.path.join(self.base, "tools", "settings.json"), "w", encoding="utf-8") as out:
            json.dump({"engine": self.engine, "cache": os.path.join(self.base, "cache"), "out": self.out}, out, indent=2)

    def arguments(self):
        server = {"mcpServers": {"rusterpret": {"command": "rusterpret", "args": ["mcp", ".", "--port", self.port]}}}
        return [
            "claude",
            "-p",
            "--strict-mcp-config",
            "--mcp-config",
            json.dumps(server, separators=(",", ":")),
            "--tools",
            "",
            "--allowedTools",
            "mcp__rusterpret__write",
            "mcp__rusterpret__get",
            "mcp__rusterpret__log",
            "--no-session-persistence",
            "--verbose",
            "--output-format",
            "stream-json",
            "--",
            self.prompt,
        ]

    def environment(self):
        kept = {name: os.environ[name] for name in self.KEPT if name in os.environ}
        kept["PATH"] = os.path.join(self.base, "tools", "bin") + os.pathsep + os.environ["PATH"]
        kept["TERM"] = "dumb"
        return kept

    def run(self):
        self.settings()
        arguments = self.arguments()
        with open(os.path.join(self.out, "client-argv.json"), "w", encoding="utf-8") as out:
            json.dump(arguments, out, ensure_ascii=False, indent=2)
            out.write("\n")
        with open(os.path.join(self.out, "prompt.txt"), "w", encoding="utf-8") as out:
            out.write(self.prompt + "\n")
        with open(os.path.join(self.out, "client.ndjson"), "wb") as answers, open(os.path.join(self.out, "client.stderr"), "wb") as errors:
            try:
                code = subprocess.run(
                    arguments,
                    cwd=self.site,
                    env=self.environment(),
                    stdin=subprocess.DEVNULL,
                    stdout=answers,
                    stderr=errors,
                    timeout=self.limit,
                ).returncode
            except subprocess.TimeoutExpired:
                code = "timeout"
        with open(os.path.join(self.out, "exit.txt"), "w", encoding="utf-8") as out:
            out.write(str(code))
        return code


class Entry:
    @staticmethod
    def main():
        base, engine, prompt_file, port, limit = sys.argv[1:6]
        print(ClaudeRun(base, engine, prompt_file, port, int(limit)).run())


Entry.main()
