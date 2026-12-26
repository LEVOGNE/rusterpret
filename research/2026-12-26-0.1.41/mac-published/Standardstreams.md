# Vergleich mit nativem Cargo

Alle Antworten hatten HTTP 200. Die Zeichenfolgen geben Rückgabewerte und die im Originalprogramm abgefragten errno-Werte in Aufrufreihenfolge wieder. errno 9 bezeichnet EBADF.

## closed_standard_streams_answer_like_native_rust

| Zweig | Aufruf | Interpreter | Natives Rust |
|---|---|---|---|
| 0 | close(1) zweimal | `0 -1 9` | `0 -1 9` |
| 1 | fcntl(1) nach close | `-1 9` | `-1 9` |
| 2 | isatty(1) nach close | `0 9` | `0 9` |
| 3 | read(0) nach close | `-1 9` | `-1 9` |
| 4 | write(0) nach close | `-1 9` | `-1 9` |
| 5 | stdout.flush nach close | `true` | `true` |
| 6 | write(2) nach close | `-1 9` | `-1 9` |
| 7 | close(2) erneut und fcntl(2) | `-1 -1 9` | `-1 -1 9` |

## a_closed_standard_stream_answers_calls_on_it_as_the_native_program

| Zweig | Aufruf | Interpreter | Natives Rust |
|---|---|---|---|
| 1 | close(1) zweimal | `0 -1 9` | `0 -1 9` |
| 2 | fcntl(1) und isatty(1) nach close | `-1 9 0 9` | `-1 9 0 9` |
| 3 | read(0) nach close | `-1 9` | `-1 9` |

## what_is_not_built_for_a_standard_stream_is_refused_and_the_rest_is_as_natively

| Zweig | Aufruf | Interpreter | Natives Rust |
|---|---|---|---|
| 1 | isatty(1) nach close | `0 9` | `0 9` |
| 2 | write(0) nach close | `-1 9` | `-1 9` |

