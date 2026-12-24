# A remnant removed twice by prunes at once (found 2026-12-24, code of 0.1.35)

In a run of the whole suite at a load of 13 to 40,
`the_cache_command_lists_and_prunes_only_folders_it_made_of_other_versions` failed once: of four
prunes at once, two printed `removed` for the remnant `0.1.90-2-left`
(`prune-twice-under-load.txt`). Alone the test passed three times.

Read in the output and the code (`Pantry::pruned`, `Pantry::remnants`): a prune renames a remnant
to `.rusterpret-removing-<its own process>-<rest>` and removes that folder. While it removes, the
folder still has the form of a remnant, so a second prune lists it. The first prune holds the locks
of the folder, but `remove_dir_all` deletes the files `lock` and `in-use` in the order the folder
gives them; once they are gone, the second prune creates them anew, gets both, renames the folder
to its own number and removes what is left. The line of the second prune names the number of the
first (`removed .rusterpret-removing-2495274-0.1.90-2-left (0 MB)`), which shows it.

Nothing wrong is removed: both prunes meant to remove that folder. What is wrong is the report,
one folder counted twice, and the first prune can meet a folder that is gone under it.

Not yet changed. Ways: remove the two lock files last, which narrows the window and does not close
it; or one lock of the cache folder for the part of a prune that removes remnants, so that a
second prune leaves the remnants to the first.
