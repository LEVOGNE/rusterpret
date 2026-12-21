Rusterpret 0.1.27 is the version of speed and memory. Every change in it was measured in turn against the version before before it was taken; four arms the measurement did not carry were left out. An independent review checked two candidates and said to release, and the tests ran on a Mac before the release.

- **An analysis process answers before the compiler tears down its session.** The request after an edit is 0.4 to 1.3 ms faster in median (6.1 instead of 6.5 to 6.9 ms for 7 lines, 35.6 instead of 36.8 to 37.2 ms for 196 lines). The output of the server keeps the text and order of 0.1.26. A teardown that does not end costs the next page about one second and a new analysis process, never an error.
- **The server keeps the seed once per analysis process instead of once per page.** A page new to a process is answered in 15.1 instead of 19.0 ms, with 24 pages saved in turn a preparation takes 13.3 to 15.3 instead of 16.9 to 17.9 ms, and the server holds 9.8 to 13.0 MiB instead of 60.4 to 110.0 MiB with 24 pages. With one page nothing changes.
- **Corrected, in versions as published** (by the code since 0.1.20, shown with 0.1.26): without the interface, a configuration of cargo of the project could hand settings of Rusterpret to the processes it starts, among them the address of the gate of the tests, after which every analysis waited until its limit. Names beginning with `RUSTERPRET_` under `[env]` are now refused with 501, with and without the interface.
- **The price:** with four clients on four pages the analysis processes hold about 15 percent more memory after 20,000 preparations; the cause was not found. On a Mac the p95 of a page of 190 lines without a pause rose from 5.23 to 5.59 ms while its median fell.

The changelog has the whole account, with the findings of the review, the tests, the measurement and what was not checked: https://github.com/LEVOGNE/rusterpret/blob/main/CHANGELOG.md

Install or update:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```
