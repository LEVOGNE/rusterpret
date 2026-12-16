import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

class Api {
  constructor(port) {
    this.base = `http://127.0.0.1:${port}`;
  }

  async get(path) {
    const answer = await fetch(`${this.base}${path}`);
    return answer.text();
  }
}

class Asked {
  constructor(binary, cache, site, port) {
    this.api = port ? new Api(port) : null;
    const given = ["mcp", site];
    if (port) given.push("--port", port);
    this.transport = new StdioClientTransport({
      command: binary,
      args: given,
      env: { ...process.env, RUSTERPRET_CACHE: cache },
      stderr: "ignore",
    });
    this.client = new Client({ name: "readme", version: "1.0.0" });
  }

  async run() {
    await this.client.connect(this.transport);
    const tools = await this.client.listTools();
    const prompts = await this.client.listPrompts();
    const resources = await this.client.listResources();
    const names = resources.resources.map((resource) => resource.name).sort();
    console.log(`tools ${tools.tools.length}, prompts ${prompts.prompts.length}, resources ${names.join(" ")}`);
    const doubled = await this.client.callTool({ name: "run", arguments: { page: "/double", arguments: { x: 21 } } });
    console.log(`run /double x=21: ${doubled.structuredContent.body}`);
    const about = await this.client.callTool({ name: "about", arguments: {} });
    console.log(`about address: ${about.structuredContent.address ?? null}`);
    if (this.api) {
      console.log(`curl while the client is connected: ${await this.api.get("/double?x=21")}`);
    }
    await this.client.close();
  }
}

await new Asked(process.argv[2], process.argv[3], process.argv[4], process.argv[5]).run();
