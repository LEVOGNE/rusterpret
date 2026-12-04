$ curl -sS -H "Accept: application/json" https://crates.io/api/v1/crates/rusterpret/0.1.14/readme
{"url":"https://static.crates.io/readmes/rusterpret/rusterpret-0.1.14.html"}

The page at that address, 106870 bytes, holds the line once:
:</p>
<p><code>mcp-name: io.github.LEVOGNE/rusterpret</code></p>
<
the character after the name: '<' which is outside [A-Za-z0-9._/-]
