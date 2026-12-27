# A crate whose message only quotes the sentence about a special file

Found on 2026-12-27 while the class of an answer was moved from the text of a message to its
structure. Up to 0.1.43 a failed `cargo check` was answered with 501 when the output held the
sentence "the file is a named pipe, a socket or a device and no file the compiler can read". A crate
that only quotes the sentence, here with `compile_error!`, was so answered with 501 and not with the
500 of a diagnostic.

`installed-versions.txt` is the test `a_message_of_a_project_that_quotes_a_refusal_stays_a_diagnostic`
of 0.1.44 run against the installed programs 0.1.38 to 0.1.43 (`RUSTERPRET_BINARY`), on Linux
x86_64. Each of the six answers 501 for the sentence in a crate of a directory source without the
interface; the test ends at its first red case, so the case behind the interface was not reached
with them. The cases before it, the sentence in a local library with and without the interface,
answered 500 with all six. By the changelog the sentence decides since 0.1.28; versions before
0.1.38 were not run.

Since 0.1.44 the wrapper of the compiler writes a note into the folder of the call when it meets
such a file, and the class follows the note. The folder of the call lies in the cache folder. The
note is removed before every call of cargo, also when a folder lies in its place, and read only
after a call that failed (test `a_note_of_a_special_file_laid_before_the_call_decides_nothing`,
which is red without the removal and red without the removal of a folder). Behind the interface the
wrapper passes the path of the note to the compiler of its own as the third argument, before the
path of the compiler and the arguments of cargo, so nothing a crate or a configuration sets can
take its place. What remains: who can write into the cache folder while cargo runs can lay the
note, and then a failed preparation of that project answers 501 instead of 500. Behind the
interface a page reaches no file outside the served folder, and the cache folder does not belong
below it; without the interface a page writes with the rights of the user, as the README says of
the cache folder.
