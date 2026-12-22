const [sdk, program, folder, cache] = process.argv.slice(2);
const { Client } = await import(`${sdk}/dist/esm/client/index.js`);
const { StdioClientTransport } = await import(`${sdk}/dist/esm/client/stdio.js`);

class Asker {
  constructor() {
    this.transport = new StdioClientTransport({
      command: program,
      args: ["mcp", folder],
      env: { ...process.env, RUSTERPRET_CACHE: cache },
      stderr: "ignore",
    });
    this.client = new Client({ name: "p17", version: "1.0.0" });
  }

  async report() {
    await this.client.connect(this.transport);
    const tools = (await this.client.listTools()).tools.map((tool) => tool.name);
    const prompts = (await this.client.listPrompts()).prompts.map((prompt) => prompt.name);
    const resources = (await this.client.listResources()).resources.map((resource) => resource.uri.split("/").pop());
    const result = await this.client.callTool({ name: "run", arguments: { page: "/double", arguments: { x: 21 } } });
    const body = result.structuredContent ? result.structuredContent.body : null;
    await this.client.close();
    return { tools, prompts, resources, body };
  }
}

console.log(JSON.stringify(await new Asker().report()));
