<h1 align="center"><img src="assets/AppLogo.png" alt="MasterQ" width="420"></h1>

[English](README.md) · **한국어**

> **AI Native 제작** — 이 프로젝트는 AI(Claude)와 함께 설계·구현·개선한 AI Native 프로젝트이며, CLI는 AI 에이전트가 직접 호출하도록(`--json` 출력, 결정적 exit code, 비파괴 기본값) 설계되었습니다.

Rust로 만든 크로스플랫폼(macOS · Windows · Linux) 음원 마스터링 도구로, **CLI**와 **GUI**를 제공합니다. ffmpeg가 필요 없습니다.

- EBU R128 라우드니스(integrated LUFS / LRA / true peak) 측정
- 마스터링 체인: 하이패스 → 틸트 EQ → 저역 모노 → 컴프레서 → 라우드니스 매칭 → true-peak 리미터 → 디더
- **추천**: `masterq recommend`가 음원을 분석(라우드니스, 다이내믹스, 스펙트럼 밸런스, 저역 스테레오 폭, 클리핑, 위상)해 마스터링 값을 근거와 함께 제안합니다
- 앨범 모드: 트랙 간 라우드니스 매칭, 편차 검사, 갭을 넣은 연속 파일(선택)
- YAML 프리셋(`streaming`, `loud`, `warm` 내장)
- 비파괴: 원본은 절대 수정하지 않으며 결과는 `mastered/`에 저장합니다

## 설치

**빌드된 바이너리**(Linux x86_64 · macOS arm64/x86_64 · Windows x86_64)는 각
[GitHub Release](https://github.com/emotionq-labs/masterq/releases)에 첨부됩니다. 플랫폼에 맞는 압축 파일을 받아
`.sha256` 파일로 검증한 뒤 `masterq`를 `PATH`에 두세요.

```bash
# 예: macOS Apple Silicon
gh release download v0.8.0 -R emotionq-labs/masterq -p "*aarch64-apple-darwin.tar.gz*"
shasum -a 256 -c masterq-v0.8.0-aarch64-apple-darwin.tar.gz.sha256
tar xzf masterq-v0.8.0-aarch64-apple-darwin.tar.gz
```

바이너리는 아직 코드 서명되지 않았습니다. 브라우저로 받은 바이너리를 macOS가 막으면
`xattr -d com.apple.quarantine ./masterq`를 실행하세요.

**소스에서 설치**(Rust 툴체인 필요):

```bash
cargo install --git https://github.com/emotionq-labs/masterq masterq-cli
```

## 사용법

```bash
masterq analyze ./album --json
masterq track song.wav --lufs -14 --tp -1.0
masterq recommend ./album --goal streaming --save my.yaml   # 분석 + 추천(근거 포함)
masterq album ./album --preset my.yaml
masterq album ./album --preset streaming --gap 2 --concat
masterq track song.wav --dry-run                  # 측정·예상 결과만 보고, 파일은 쓰지 않음
masterq track song.wav --format flac            # 무손실 FLAC (16/24-bit)
masterq track song.wav --sample-rate 48000      # 마스터링 전에 48 kHz로 변환
masterq preset list
```

**출력 형식:** `wav`(기본), `flac`, `mp3`. MP3는 LAME(LGPL)을 씁니다. 0.7.0부터 빌드된 바이너리와 설치 파일에
포함되며, 소스에서 빌드할 때는 직접 켜야 합니다:
`cargo install --git https://github.com/emotionq-labs/masterq masterq-cli --features mp3`

**메타데이터:** MP3를 마스터링하면 커버 이미지와 태그(제목·아티스트·앨범·가사 등)를 모든 출력 형식에서 유지합니다. MP3와 WAV에는
원본 ID3 프레임을 그대로 넣고, FLAC에는 Vorbis comment와 picture로 변환해 넣습니다. FLAC에 담을 수 없는 프레임(예: 싱크 가사)은
CLI가 경고로 알려 줍니다. ReplayGain, iTunes 음량·gapless 정보, 바이트 위치 표는 이전 오디오를 설명하는 값이라 제외합니다.
`--no-metadata`(또는 프리셋의 `keep_metadata: false`)를 주면 태그 없이 저장합니다. `album --concat`의 연속 파일에는 태그를 넣지 않습니다.

**샘플레이트:** 기본은 트랙별 원본 레이트를 유지합니다. `--sample-rate N`(또는 프리셋의 `sample_rate:`)을 주면 DSP 체인
*앞에서* `N` Hz로 변환하므로 true-peak 리미터가 최종 신호를 보호합니다. 레이트가 섞인 앨범을 `--concat`하면
발견된 가장 높은 레이트로 전 트랙을 자동 변환합니다.

추천은 규칙 기반 휴리스틱이며(학습 모델이 아닙니다), 적용 전에 출력된 근거를 확인하세요.

종료 코드: `0` 정상 · `2` 규격 미충족(LUFS/true-peak/편차) · 그 외 = 오류.

## 현황

CLI, 코어, 그리고 첫 데스크톱 GUI(Tauri, `crates/masterq-gui`)가 구현되어 있습니다.

## GUI

데스크톱 앱은 CLI와 같은 코어를 사용합니다. 파일이나 앨범 폴더를 끌어다 놓거나(또는 열기 버튼 사용) 분석 결과를 확인하고,
설정을 정한 뒤 진행률을 보며 마스터링합니다. 모드는 두 가지입니다.

- **자동:** 목표(스트리밍, 균형, 크게)만 고릅니다. 설정값은 분석 결과에서 정해지며 이유와 함께 표시됩니다.
- **고급:** 추천값이나 프리셋에서 시작해 모든 값을 슬라이더나 숫자 입력으로 세밀하게 조절합니다. 라우드니스, true-peak
  ceiling, 하이패스, 틸트, 저역 모노, 컴프레서, 리미터, 페이드, 앨범 간격, 편차 허용치를 다룹니다. 바꾼 값은 강조되고 되돌릴 수
  있습니다.

출력 포맷, 비트 심도, 샘플레이트, 디더는 두 모드에서 모두 고를 수 있습니다. MP3를 고르면 MP3 원본의 커버 이미지와 메타데이터를 유지할지 정하는 옵션이 나타납니다. 원본은 수정하지 않으며, 결과는 입력 옆의
`mastered/`(또는 직접 고른 폴더, 단 입력 폴더 자체는 불가)에 저장됩니다. 트랙 목록에서 트랙을 고르면 마스터링 전후의 파형과 라우드니스를 볼 수 있습니다.
오른쪽 위 환경설정 버튼에서 언어를 **시스템 설정**(OS 언어를 따름, 기본값), **한국어**, **English**, **简体中文**, **繁體中文**, **日本語** 중에, 테마를
**시스템 설정**(기본값), **라이트**, **다크** 중에 고를 수 있습니다.

**듣기:** 파형 아래의 버튼으로 선택한 트랙을 재생하거나, 파형을 클릭(또는 드래그)해 그 위치부터 재생합니다. 마스터링 전에는 원본만
들을 수 있고, 마스터링 후에는 재생 중에도 *원본*과 *마스터*를 바꿔 들을 수 있습니다.
- **재생 위치 맞추기**(기본 켜짐): 둘이 재생 위치를 공유하므로, 바꿔도 같은 순간에서 이어집니다. 끄면 각자 위치를 따로 기억합니다.
- **같은 음량으로 듣기**(기본 켜짐): 더 큰 쪽을 낮춰 음량을 맞춥니다. 단지 소리가 커서 좋게 들리는 일을 막습니다. 실제 음량을 들으려면
  끄세요. 재생에만 적용됩니다.

```bash
cargo run -p masterq-gui --release     # 소스에서 실행
cargo run -p masterq-gui --release --features mp3   # MP3 출력 포함(LAME, LGPL)
```

### 업데이트

데스크톱 앱은 시작할 때 GitHub Releases에서 새 버전을 확인하고 설치를 제안합니다. *설치하고 다시 시작*을 누르기 전에는 아무것도
내려받지 않습니다. 업데이트 파일은 서명되어 있고, 설치 전에 검증합니다. 확인할 때는 GitHub에서 작은 파일 하나만 요청하며, 오른쪽 위
환경설정에서 끌 수 있습니다. 0.4.0까지의 버전에는 업데이트 기능이 없으므로 0.5.0 이상을 한 번 직접 설치해야 합니다. `.deb`로 설치했다면 관리자 암호를
묻습니다. 소스에서 실행한 앱은 업데이트를 확인하지 않습니다.

### GUI 설치

설치 파일은 [GitHub Release](https://github.com/emotionq-labs/masterq/releases)에 첨부됩니다(0.3.0부터).
GUI는 빌드된 CLI 아카이브에 포함되지 않으며, 파일마다 `.sha256`이 함께 있습니다.

| 플랫폼 | 파일 |
|---|---|
| macOS (Apple Silicon + Intel) | `masterq-gui-vX.Y.Z-universal-apple-darwin.dmg` |
| Windows x86_64 | `masterq-gui-vX.Y.Z-x86_64-pc-windows-msvc-setup.exe` 또는 `.msi` |
| Linux x86_64 | `masterq-gui-vX.Y.Z-x86_64-unknown-linux-gnu.AppImage` 또는 `.deb` |

설치 파일은 아직 **코드 서명·공증이 되어 있지 않아** 운영체제가 확인되지 않은 개발자 경고를 띄웁니다.

- **macOS:** `.dmg`를 열어 `MasterQ`를 *응용 프로그램*으로 끌어다 놓습니다. 처음 실행하면 *"MasterQ.app"이(가) 열리지
  않았습니다 — Apple은 "MasterQ.app"에 Mac에 해를 끼치거나 개인정보를 침해할 수 있는 악성 코드가 없는지 확인할 수
  없습니다*라는 창이 뜨며 차단됩니다. 공증이 없어서 Gatekeeper가 막는 것이며 파일이 손상된 것이 아닙니다(의심되면
  `.sha256`과 대조하세요). *휴지통으로 이동*은 누르지 말고 *완료*를 누른 뒤 다음 중 하나를 합니다.
  1. *시스템 설정 → 개인정보 보호 및 보안*을 열고 아래로 스크롤해 `MasterQ.app`이 차단되었다는 안내에서 *그래도 열기*를
     누른 뒤 암호나 Touch ID로 확인합니다. 이 버튼은 앱이 한 번 차단된 뒤, 그로부터 약 1시간 동안만 나타납니다. 최근
     macOS에서는 Control-클릭 → *열기*로는 더 이상 우회되지 않습니다.
  2. 또는 터미널에서 격리 속성을 제거한 뒤 평소처럼 엽니다:
     `xattr -dr com.apple.quarantine /Applications/MasterQ.app`

  내려받은 사본마다 한 번만 하면 됩니다.
- **Windows:** SmartScreen이 "Windows의 PC 보호"를 띄우면 *추가 정보 → 실행*을 누릅니다.
- **Linux:** `chmod +x masterq-gui-*.AppImage && ./masterq-gui-*.AppImage` 또는 `sudo apt install ./masterq-gui-*.deb`.
  Ubuntu 22.04에서 빌드했으며 WebKitGTK 4.1(`libwebkit2gtk-4.1-0`)이 필요합니다.

Linux에서 GUI를 소스로 빌드하려면 먼저 WebKitGTK 개발 패키지가 필요합니다([Tauri 사전 요구 사항](https://v2.tauri.app/start/prerequisites/#linux) 참고).

## 라이선스

[Apache License 2.0](LICENSE-APACHE) 또는 [MIT license](LICENSE-MIT) 중 원하는 쪽을 선택해 사용할 수 있습니다.

빌드된 바이너리와 설치 파일에는 MP3 인코더 LAME(LGPL)도 들어 있습니다. [`licenses/`](licenses/README.ko.md)를 보세요.

명시적으로 달리 밝히지 않는 한, 이 프로젝트에 포함하려고 의도적으로 제출한 기여물은 추가 조건 없이 위와 같이 이중 라이선스됩니다.
