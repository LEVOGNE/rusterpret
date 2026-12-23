# The characters `Dot::leads` skips before a dot

`ranges.py <folder>` reads `UnicodeData.txt` and `DerivedCoreProperties.txt` of Unicode 18.0.0, the
version `char::UNICODE_VERSION` of the pinned toolchain `nightly-2026-11-14` names, and prints the
table `Dot::SKIPPED` of `src/main.rs`: every code point with the property
`Default_Ignorable_Code_Point` and every one of the general categories Mn, Mc, Me and Cf, merged
into 346 ranges. White space and control characters are skipped by `char::is_whitespace` and
`char::is_control`.

The files, taken on 2026-12-23 from `https://www.unicode.org/Public/18.0.0/ucd/`:

| File | SHA-256 |
|---|---|
| `UnicodeData.txt` | `0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950` |
| `DerivedCoreProperties.txt` | `09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9` |

The constant `Dot::SORTED` fails the build when the table is not sorted or overlaps, because it is
searched in halves. A new toolchain with another version of Unicode is a reason to run `ranges.py`
again.
