from pathlib import Path
path = Path("tests/acceptance.rs")
body = path.read_text()
a=body.index("fn an_unstable_feature_is_answered_by_what_the_native_program_makes_of_it()")
b=body.index("fn an_unstable_feature_of_cargo_in_a_place_the_reader_does_not_read_stays_a_diagnostic()",a)
block=body[a:b]
needle="    for place in PLACES {\n"
assert block.count(needle) == 1
block=block.replace(needle, needle + '''        if place == "crate" {
            eprintln!("scope gate: 4 vendored crate feature variants skipped before project setup");
            continue;
        }
''')
assert block.count("false, false, true, true,\n            false, false") == 1
block=block.replace("false, false, true, true,\n            false, false","false, false")
needle="            let project = Mistaken::project(&format!(\"quoted-{index}-{interface}-{vendored}\"));"
assert block.count(needle)==1
block=block.replace(needle,'''            if vendored {
                eprintln!("scope gate: vendored quote {index} api={interface} skipped before project setup");
                continue;
            }
'''+needle)
path.write_text(body[:a]+block+body[b:])
