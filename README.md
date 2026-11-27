# libtexprintf-rs

A Rust wrapper of [libtexprintf](https://github.com/bartp5/libtexprintf) library.

The crate is named `libtexprintf`. It draws TeX math as Unicode text:
fractions, roots, sums and integrals over several lines of box-drawing
characters, sub- and superscripts as Unicode where they exist.

```rust
let lines = libtexprintf::render(r"x = \frac{a}{b}").unwrap();
assert_eq!(lines, ["    a", "x = ─", "    b"]);
```

## API

- `render(tex: &str) -> Option<Vec<String>>`: `tex` drawn as lines of text, or
  `None` when libtexprintf reports an error or the formula is too long or too
  deep.
- `MAX_LEN` (4096 bytes) and `MAX_DEPTH` (64 nested groups): longer or deeper
  formulas are not drawn.

## Design notes

- libtexprintf keeps its settings and error state in globals, so calls go one
  at a time through a lock.
- Its settings are never changed: out-of-range character widths make it
  `exit(1)`.
- Its parser recurses and deeply nested input takes very long (10000 nested
  `\frac` take over 20 s), hence the length and depth limits.
- It is built statically with the `cc` crate: no pkg-config, no autotools.

## Vendored libtexprintf

The C sources live in `vendor/libtexprintf/`: version 1.31, tag `v1.31` of
https://github.com/bartp5/libtexprintf (the commit is in
`vendor/libtexprintf/UPSTREAM`). **The files are unmodified copies of
upstream.** `vendor/libtexprintf/SHA256SUMS` records their checksums;
`scripts/check-vendor.sh` verifies them. The crate version carries the
vendored version as build metadata (`0.1.0+1.31`), and a test checks that it
matches `UPSTREAM`.

- From upstream's `src/`: `boxes.c`, `drawbox.c`, `error.c`, `lexer.c`,
  `parser.c`, `stringutils.c`, `texprintf.c` and the headers they include
  (`boxes.h`, `drawbox.h`, `drawchars.h`, `error.h`, `lexer.h`,
  `mapunicode.h`, `parsedef.h`, `parser.h`, `stringutils.h`, `texprintf.h`,
  `unicodeblocks.h`); `COPYING` and `AUTHORS` from the top level.
- Not taken: the `utftex` and `utfstringinfo` programs (`main.c`,
  `testfonts.*`, `utf2unicode.c`), manual pages, the autotools files, the
  tests, the npm package, and the generated files below.
- `errorflags.h` and `errormessages.h` are not upstream files: upstream's
  `gen_errorflags.sh` writes them from the `// ERRORFLAG NAME "message"`
  comments in `boxes.c`, `drawbox.c`, `lexer.c` and `parser.c`, and `build.rs`
  does the same in Rust (into `OUT_DIR`, so no shell is needed).

To update: replace the files with a newer upstream version, update
`vendor/libtexprintf/UPSTREAM` and `SHA256SUMS` and the crate version's build
metadata, check the file lists in `build.rs` against upstream's
`src/Makefile.am`, and run `cargo test`.

## Known issues

- **MSVC targets are not supported.** Upstream's `AddChild` in `boxes.c`
  writes `parent->child[parent->Nc]=InitBox(parent, T, content);` while
  `InitBox` increments `parent->Nc`. C leaves unspecified whether the index is
  read before or after the call: GCC reads it before, MSVC after, so with MSVC
  every new child box is written one element past the array just reallocated
  and every call corrupts the heap (`STATUS_HEAP_CORRUPTION`). The vendored
  sources are kept unmodified, so this stays until upstream fixes it. On
  Windows, use the GNU toolchain (`x86_64-pc-windows-gnu`).

## License

GPL-3.0-or-later, see `LICENSE`: the vendored libtexprintf is
GPL-3.0-or-later and is linked statically into this crate.

## Origin

Extracted from [temzdf-cli](https://github.com/mityu/temzdf-cli)
(`crates/texprintf`, commit fdcc6cf).
