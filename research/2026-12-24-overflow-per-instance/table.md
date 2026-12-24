| call (u8: 200 + 100, 100³, -(-128i8), 1 << 9) | 0, on, on | 0, on, off | 0, off, on | 0, off, off | 3, on, on | 3, on, off | 3, off, on | 3, off, off |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| page a + b | panic | panic | 44 | 44 | panic | panic | 44 | 44 |
| page sum of a slice | panic | 44 | panic | 44 | panic | panic | 44 | 44 |
| page sum of copied, as the library has it | panic | 44 | panic | 44 | panic | panic | 44 | 44 |
| page pow | panic | panic | 64 | 64 | panic | panic | 64 | 64 |
| library plain_add | panic | 44 | panic | 44 | panic | 44 | panic | 44 |
| library inline_add | panic | 44 | 44 | 44 | panic | 44 | 44 | 44 |
| library generic_trait_add::<u8> | panic | panic | 44 | 44 | panic | panic | 44 | 44 |
| library generic_own::<u8> | panic | 44 | 44 | 44 | panic | 44 | 44 | 44 |
| library sum_inside | panic | 44 | panic | 44 | panic | 44 | panic | 44 |
| library sum_generic of the page | panic | panic | 44 | 44 | panic | panic | 44 | 44 |
| library pow_inside | panic | 64 | panic | 64 | panic | 64 | panic | 64 |
| library pow_generic::<u8> | panic | panic | 64 | 64 | panic | panic | 64 | 64 |
| library shared | panic | 44 | panic | 44 | panic | 44 | panic | 44 |
| library closure_inside | panic | 44 | panic | 44 | panic | 44 | panic | 44 |
| library neg_inside | panic | -128 | panic | -128 | panic | -128 | panic | -128 |
| library shl_inside | panic | 2 | panic | 2 | panic | 2 | panic | 2 |
