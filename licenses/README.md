# Third-party licences

English | [한국어](README.ko.md)

MasterQ itself is licensed under MIT OR Apache-2.0. The release binaries also contain the MP3 encoder
[LAME](https://lame.sourceforge.io/) 4.0, linked statically through the Rust crates `mp3lame-sys` 0.2.0 and `mp3lame-encoder`
0.3.0. MasterQ does not modify them.

| Component | Licence | Text |
|---|---|---|
| LAME 4.0 | GNU Library General Public License, version 2 or later | `LAME-COPYING.txt` |
| `mp3lame-sys`, `mp3lame-encoder` | GNU Lesser General Public License, version 3 | `LGPL-3.0.txt`, `GPL-3.0.txt` |

**Replacing LAME:** the complete source of every release is at <https://github.com/emotionq-labs/masterq>, and the source of LAME
is inside the `mp3lame-sys` crate on <https://crates.io/crates/mp3lame-sys>. To use a changed LAME, check out the release tag, point
`[patch.crates-io]` in `Cargo.toml` to your copy of `mp3lame-sys`, and run `cargo build --release --features mp3`. You may
reverse engineer the binaries to debug such changes. A build without `--features mp3` contains no LAME.
