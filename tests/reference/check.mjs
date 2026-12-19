import { spawn } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { StreamableHTTPClientTransport } from "@modelcontextprotocol/sdk/client/streamableHttp.js";

class Site {
  static DOUBLE = "fn double(x: i32) -> i32 {\n    x * 2\n}\n\npub fn run(x: i32) -> i32 {\n    if x < 0 { 0 } else { double(x) }\n}\n";
  static INDEX = 'pub fn run() -> String {\n    String::from("<h1>start</h1>")\n}\n';
  static FORM = 'pub struct Answer {\n    pub status: u16,\n    pub location: Option<String>,\n    pub body: String,\n}\n\npub fn run(done: Option<&str>) -> Answer {\n    Answer {\n        status: 200,\n        location: None,\n        body: format!("{done:?}"),\n    }\n}\n\npub fn post(id: &str) -> Answer {\n    Answer {\n        status: 303,\n        location: Some(format!("/form?done={id}")),\n        body: String::new(),\n    }\n}\n';

  constructor() {
    this.folder = mkdtempSync(join(tmpdir(), "rusterpret-reference-"));
    writeFileSync(join(this.folder, "double.rs"), Site.DOUBLE);
    writeFileSync(join(this.folder, "index.rs"), Site.INDEX);
  }

  remove() {
    rmSync(this.folder, { recursive: true, force: true });
  }
}

class Served {
  static TOKEN = "reference-token";

  constructor(binary, site, environment) {
    this.process = spawn(binary, ["serve", site.folder, "--port", "0", "--api"], {
      env: { ...environment, RUSTERPRET_TOKEN: Served.TOKEN },
      stdio: ["ignore", "pipe", "ignore"],
    });
  }

  address() {
    const lines = createInterface({ input: this.process.stdout });
    return new Promise((resolve, reject) => {
      lines.on("line", (line) => {
        if (line.startsWith("http://")) {
          resolve(`${line}.rusterpret/mcp`);
        }
      });
      this.process.on("exit", () => reject(new Error("the server ended before it printed its address")));
    });
  }

  stop() {
    this.process.kill();
  }
}

class Check {
  static TOOLS = ["about", "pages", "describe", "run", "get", "evaluate", "read", "write", "move", "remove", "log"];
  static PROMPTS = ["new-page", "fix-page", "explain-page"];

  constructor(label, transport) {
    this.label = label;
    this.transport = transport;
    this.client = new Client({ name: "reference-check", version: "1.0.0" });
    this.failures = 0;
  }

  expect(name, actual, expected) {
    const same = JSON.stringify(actual) === JSON.stringify(expected);
    this.failures += same ? 0 : 1;
    const detail = same ? "" : `: got ${JSON.stringify(actual)}, expected ${JSON.stringify(expected)}`;
    console.log(`${this.label} ${same ? "ok  " : "FAIL"} ${name}${detail}`);
  }

  call(name, given) {
    return this.client.callTool({ name, arguments: given });
  }

  async refused(name) {
    try {
      await this.call(name, {});
    } catch (error) {
      return error.code;
    }
    return "no error";
  }

  async run() {
    await this.client.connect(this.transport);
    const server = this.client.getServerVersion();
    console.log(`${this.label} server ${server.name} ${server.version}`);
    this.expect("capabilities", Object.keys(this.client.getServerCapabilities()).sort(), ["prompts", "resources", "tools"]);
    const listed = await this.client.listTools();
    this.expect("tool names", listed.tools.map((tool) => tool.name), Check.TOOLS);
    this.expect("every tool has an output schema", listed.tools.filter((tool) => tool.outputSchema).length, Check.TOOLS.length);
    for (const [name, given] of [["about", {}], ["pages", {}], ["describe", { page: "/double" }], ["get", { address: "/" }], ["read", { file: "double.rs" }], ["log", {}]]) {
      this.expect(`${name} fits its output schema`, (await this.call(name, given)).isError, false);
    }
    const evaluated = await this.call("evaluate", { source: "pub fn run(x: i32) -> i32 {\n    x + 1\n}\n", arguments: { x: 41 } });
    this.expect("evaluate x + 1 with x=41", evaluated.structuredContent.body, "42");
    const doubled = await this.call("run", { page: "/double", arguments: { x: 21 } });
    this.expect("run /double with x=21", doubled.structuredContent.body, "42");
    this.expect("the text block is the structured content", JSON.parse(doubled.content[0].text), doubled.structuredContent);
    const written = await this.call("write", { file: "triple.rs", content: "pub fn run(x: i32) -> i32 {\n    x * 3\n}\n" });
    this.expect("write triple.rs", written.isError, false);
    const tripled = await this.call("run", { page: "/triple", arguments: { x: 14 } });
    this.expect("run /triple with x=14", tripled.structuredContent.body, "42");
    const overflow = await this.call("run", { page: "/triple", arguments: { x: 2000000000 } });
    this.expect("an overflow is status 500", overflow.structuredContent.status, 500);
    this.expect("an overflow is no tool error", overflow.isError, false);
    const error = overflow.structuredContent.error;
    this.expect("an overflow comes as data", [error.class, error.kind, error.status, error.message, error.location], ["runtime", "overflow", 500, "attempt to multiply with overflow", { file: "triple.rs", line: 2, column: 5 }]);
    this.expect("a page that answers has no error", "error" in tripled.structuredContent, false);
    const moved = await this.call("move", { from: "triple.rs", to: "made/thrice.rs" });
    this.expect("move triple.rs", moved.structuredContent.moved, true);
    const thrice = await this.call("run", { page: "/made/thrice", arguments: { x: 14 } });
    this.expect("run /made/thrice with x=14", thrice.structuredContent.body, "42");
    const removed = await this.call("remove", { file: "made/thrice.rs" });
    this.expect("remove made/thrice.rs", removed.structuredContent.removed, true);
    const emptied = await this.call("remove", { file: "made" });
    this.expect("remove the empty folder", emptied.structuredContent.removed, true);
    const stored = await this.call("write", { file: "blob.bin", content: "/wAQ", encoding: "base64" });
    this.expect("write three bytes in base64", stored.structuredContent.bytes, 3);
    const blob = await this.call("read", { file: "blob.bin" });
    this.expect("read them back in base64", [blob.structuredContent.encoding, blob.structuredContent.content], ["base64", "/wAQ"]);
    await this.call("remove", { file: "blob.bin" });
    await this.call("write", { file: "form.rs", content: Site.FORM });
    const posted = await this.call("run", { page: "/form", form: { id: "A-101" } });
    this.expect("a form is answered by post with its status and its Location", [posted.structuredContent.status, posted.structuredContent.headers.Location], [303, "/form?done=A-101"]);
    await this.call("remove", { file: "form.rs" });
    const outside = await this.call("evaluate", { source: 'pub fn run() -> String {\n    String::from(include_str!("/etc/hostname"))\n}\n' });
    this.expect("a file outside the folder is not read", outside.structuredContent.status, 500);
    const described = await this.call("describe", { page: "/double" });
    this.expect("describe names the file as read takes it", (await this.call("read", { file: described.structuredContent.file })).structuredContent.content, Site.DOUBLE);
    const pages = await this.call("pages", {});
    this.expect("pages names an address for every file", pages.structuredContent.pages.map((page) => page.address), ["/double", "/"]);
    const denied = await this.call("read", { file: "../outside" });
    this.expect("a refused read is a tool error", denied.isError, true);
    this.expect("a tool error names its kind", JSON.parse(denied.content[0].text).error.kind, "denied");
    const prompts = await this.client.listPrompts();
    this.expect("prompt names", prompts.prompts.map((prompt) => prompt.name), Check.PROMPTS);
    const prompt = await this.client.getPrompt({ name: "fix-page", arguments: { page: "/double" } });
    this.expect("a prompt is one message of the user", prompt.messages.map((message) => message.role), ["user"]);
    this.expect("a prompt carries its argument", prompt.messages[0].content.text.includes("/double"), true);
    const templates = await this.client.listResourceTemplates();
    this.expect("one resource template", templates.resourceTemplates.map((template) => template.name), ["file"]);
    const resources = await this.client.listResources();
    const source = resources.resources.find((resource) => resource.name === "double.rs");
    const read = await this.client.readResource({ uri: source.uri });
    this.expect("the resource double.rs is its source", read.contents[0].text, Site.DOUBLE);
    this.expect("an unknown tool is a protocol error", await this.refused("nothing"), -32602);
    await this.client.close();
    return this.failures;
  }

  static async main() {
    const [binary, cache] = process.argv.slice(2);
    const environment = { ...process.env, RUSTERPRET_CACHE: cache };
    const site = new Site();
    const served = new Served(binary, site, environment);
    let failures = 1;
    try {
      const address = await served.address();
      const stdio = new StdioClientTransport({ command: binary, args: ["mcp", site.folder], env: environment, stderr: "ignore" });
      const http = new StreamableHTTPClientTransport(new URL(address), {
        requestInit: { headers: { Authorization: `Bearer ${Served.TOKEN}` } },
      });
      failures = (await new Check("stdio", stdio).run()) + (await new Check("http ", http).run());
    } finally {
      served.stop();
      site.remove();
    }
    process.exit(failures === 0 ? 0 : 1);
  }
}

await Check.main();
