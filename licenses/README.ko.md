# 서드파티 라이선스

[English](README.md) | 한국어

MasterQ 자체는 MIT OR Apache-2.0입니다. 릴리스 바이너리에는 MP3 인코더 [LAME](https://lame.sourceforge.io/) 4.0도 들어 있으며, Rust 크레이트
`mp3lame-sys` 0.2.0과 `mp3lame-encoder` 0.3.0을 통해 정적으로 링크합니다. MasterQ는 이들을 수정하지 않습니다.

| 구성 요소 | 라이선스 | 전문 |
|---|---|---|
| LAME 4.0 | GNU Library General Public License, 버전 2 이상 | `LAME-COPYING.txt` |
| `mp3lame-sys`, `mp3lame-encoder` | GNU Lesser General Public License, 버전 3 | `LGPL-3.0.txt`, `GPL-3.0.txt` |

**LAME 교체:** 모든 릴리스의 전체 소스는 <https://github.com/emotionq-labs/masterq>에 있고, LAME 소스는
<https://crates.io/crates/mp3lame-sys>의 `mp3lame-sys` 크레이트 안에 있습니다. 수정한 LAME을 쓰려면 릴리스 태그를 체크아웃하고, `Cargo.toml`의
`[patch.crates-io]`가 수정한 `mp3lame-sys`를 가리키게 한 뒤 `cargo build --release --features mp3`를 실행하세요. 이런 변경을 디버깅하기 위해
바이너리를 리버스 엔지니어링해도 됩니다. `--features mp3` 없이 빌드하면 LAME이 들어가지 않습니다.
