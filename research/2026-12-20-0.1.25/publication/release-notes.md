Rusterpret 0.1.25 closes a way that a page behind the interface for programs (`--api`, `rusterpret mcp`) opened by itself: when Rusterpret refused a file a page named with `include!` or `#[path]`, the parser of the compiler read that file once more on its own. Nothing changed without the interface. An independent review and runs on a Mac came before the release; the review found one thing in the second candidate, which is closed, and said to release.

- **Corrected, in versions as published** (shown with 0.1.16, 0.1.20 and 0.1.24; by the code since 0.1.2): behind the interface a page that named a file outside the served folder got a line of it in the diagnostic when the file was no UTF-8; a relative path was resolved from the folder the server was started in, where a hint of the compiler named files of that folder; a link the owner laid in the served folder told whether its target exists; and the place of a diagnostic in the data was resolved by following links.
- **Now, behind the interface:** for a file it does not give out, the loader hands the compiler a source text with `compile_error!`, the same whether the file exists, is missing, is a folder or is no text; the analysis works in an empty folder of the cache; the place of a diagnostic is formed from its name alone; and the closing line of a refusal names the path as the page wrote it.
- **The price:** a diagnostic about a refused file names that file at line 1, and the hint "use `mod x`" for a module that is used and not declared no longer appears behind the interface.
- **Not closed, and said in the README:** a crate is still compiled by the real compiler with the rights of the user and can include any file that user can read; that is 0.1.26. And a module a page names by the absolute path of a file of the served folder tells, through a link the owner laid there, whether a file exists beside its target, without content and without a name.

The changelog has the whole account, with the findings of the review, the tests, the measurement and what was not checked: https://github.com/LEVOGNE/rusterpret/blob/main/CHANGELOG.md

Install or update:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```
