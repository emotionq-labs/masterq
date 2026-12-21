# 변경 이력

[English](CHANGELOG.md) · **한국어**

이 프로젝트의 주요 변경 사항을 기록합니다.
형식: [Keep a Changelog](https://keepachangelog.com/ko/1.1.0/) · 버전: [SemVer](https://semver.org/lang/ko/).

## [Unreleased]

### 추가
- 데스크톱 앱에 두 가지 모드를 추가했습니다. **Auto**는 목표만 고르면 됩니다. 설정값은 분석 결과에서 정해지고, 적용할 값과
  이유를 앱이 보여 줍니다. **Advanced**에서는 모든 마스터링 값을 슬라이더와 숫자 입력으로 조절합니다. 컴프레서 attack·release,
  리미터 look-ahead·release, 페이드처럼 지금까지 앱에 없던 값도 포함합니다. 추천값이나 프리셋에서 시작하며, 바꾼 값을 강조해
  보여 주고 되돌릴 수 있습니다. 선택한 모드는 저장됩니다.
- 데스크톱 앱에 디더 스위치를 추가했습니다.

### 변경
- 데스크톱 앱: 파일을 불러올 때 모든 목표의 추천값을 함께 계산하므로, 목표를 바꿔도 음원을 다시 분석하지 않습니다. 프리셋을 골라도
  포맷·비트 심도·샘플레이트는 선택한 그대로 유지되고, 샘플레이트는 표준 값 목록에서 고릅니다. Advanced에서 항목의 범위를 벗어난
  값은 안내 메시지와 함께 거부합니다.

## [0.4.0] - 2026-12-14

### 추가
- 데스크톱 앱 상단에 테마 설정을 추가했습니다: **System**(OS 설정을 따름, 기본값), **Light**, **Dark**.
  선택은 저장되며, 플랫폼이 지원하면 창 제목 표시줄에도 적용됩니다.

### 변경
- 데스크톱 앱 상단에 MasterQ 로고(아이콘 + 워드마크)를 표시합니다. dark mode에서는 글자가 밝은 색입니다.

## [0.3.1] - 2026-12-13

### 변경
- 앱 표기를 **MasterQ**로 바꿨습니다. 데스크톱 앱 이름(창 제목, `MasterQ.app`, 설치 파일 이름)과 문서가 같은 철자를
  씁니다. `masterq` CLI 명령, crate 이름, 저장소 URL, 릴리스 asset 이름은 그대로입니다.
- 데스크톱 앱에 새 아이콘을 적용하고(앱 상단에도 표시) README 상단에 새 로고를 넣었습니다.
- Linux `.deb` 패키지 이름이 새 제품명을 따라 `master-q`로 바뀝니다. 설치되는 실행 파일은 그대로 `masterq-gui`이고,
  제거는 `sudo apt remove master-q`입니다. 이전 `.deb`는 업그레이드로 교체되지 않습니다.
- 서명되지 않은 macOS 앱을 여는 방법(Gatekeeper "열리지 않았습니다" 창, *그래도 열기*, `xattr`)을 README에 자세히
  설명했습니다.

## [0.3.0] - 2026-12-13

### 추가
- 릴리스마다 데스크톱 GUI 설치 파일을 서명 없이 함께 배포합니다. macOS universal `.dmg`, Windows NSIS `-setup.exe`와
  `.msi`, Linux `.AppImage`와 `.deb`이며 각각 `.sha256`이 있습니다. 릴리스 워크플로가 바뀌는 pull request에서도
  (게시 없이) 설치 파일을 빌드해, 태그를 올리기 전에 빌드 오류를 잡습니다.

### 변경
- Linux CLI 아카이브를 최신 러너 대신 Ubuntu 22.04에서 빌드해, 더 오래된 배포판에서도 실행됩니다(glibc 2.39 → 2.35).
- macOS GUI 번들에 ad-hoc 서명을 적용해, 이전에는 링커 서명뿐이던 코드 서명이 유효하게 봉인됩니다.

## [0.2.4] - 2026-12-13

### 수정
- 저역 모노화(`mono_below_hz`)가 저역을 모노로 만들지 못하던 문제를 고쳤습니다. 기존에는 `x - lowpass(x)`로
  신호를 나눴는데, 위상이 선형이 아닌 저역통과의 보수(complement)는 고역통과가 되지 않아 60~120 Hz 부근의
  스테레오 폭이 줄기는커녕 2~5 dB 커졌습니다. 이제 side 신호에만 4차 Butterworth 고역통과를 걸어, 80 Hz의
  side는 약 16 dB, 40 Hz는 약 38 dB 줄고 모노 저역과 차단 주파수 위쪽은 그대로입니다. 0.2.3 이하로 마스터링한
  음원에는 이전 동작이 남아 있으므로, 교정된 저역을 얻으려면 다시 마스터링해야 합니다.

## [0.2.3] - 2026-12-13

### 추가
- `masterq track --dry-run`: 마스터링 전체를 계산해 예상 라우드니스·true peak·gain을 보고하되 파일은 쓰지
  않습니다(`masterq album`에는 이미 있었습니다). `--json`에는 `"dry_run": true`와 쓰게 될 경로가 들어갑니다.

### 수정
- 리포트의 `gain_applied_db`가 마지막 true peak 안전 트림을 포함해, 실제로 적용된 gain과 일치합니다. 이전에는
  트림이 필요했던 드문 경우에 그만큼(약 0.01 dB 안팎) 어긋날 수 있었습니다.

## [0.2.2] - 2026-12-12

### 변경
- true peak가 ceiling 바로 아래에 맞춰집니다(ceiling -1.0에서 약 -1.0 dBTP, 이전에는 약 -1.3). 리미터가 0.3 dB를
  미리 남겨 두지 않습니다. 측정값이 그래도 ceiling을 넘으면 곡 전체 gain이 아니라 리미터 ceiling만 낮춥니다.
  같은 입력·프리셋이라도 0.2.1과 출력이 다릅니다.

### 수정
- 라우드니스 탐색이 마지막 결과가 아니라 목표에 가장 가까웠던 결과를 사용합니다. 도달하기 어려운 목표에서 차이가 납니다.

## [0.2.1] - 2026-12-12

### 변경
- 릴리스 워크플로: macOS 타깃 두 개를 job 하나에서 빌드해, 릴리스에 필요한 hosted macOS 러너가 두 대에서 한 대로 줄었습니다
  (GitHub의 macOS 러너 부족으로 릴리스가 멈출 가능성을 낮추지만 없애지는 못합니다).
- CI와 릴리스 워크플로가 Node.js 24 기반 액션을 사용합니다(`actions/checkout@v5`, `upload-artifact@v6`,
  `download-artifact@v7`).

### 수정
- 리미터가 4x windowed-sinc 보간으로 샘플 사이의 피크(true peak)를 감지합니다. 기존 선형 보간값은 인접 샘플보다
  커질 수 없어 true peak가 그대로 통과했고, 파이프라인이 이를 보정하려고 곡 전체 음량을 낮추면서 큰 목표 라우드니스를
  맞추지 못했습니다(예: `loud`가 -10.6 LUFS에 머물러 실패). 같은 입력·프리셋이라도 0.2.0과 출력이 조금 다릅니다.
- 리미터가 lookahead의 절반(기본 2.5 ms)만큼 음원을 늦추던 문제를 고쳤습니다. 출력이 뒤로 밀리고 첫 샘플이 반복되며
  곡 끝이 잘렸습니다. 이제 마스터링 결과가 입력과 샘플 단위로 일치합니다. gain reduction도 계단식으로 떨어지지 않고
  lookahead 구간에 걸쳐 부드럽게 내려갑니다.

## [0.2.0] - 2026-12-11

### 추가
- FLAC 출력(`--format flac`, 16/24-bit 무손실, 순수 Rust `flac-codec`, MIT/Apache-2.0).
- `mp3` cargo feature 뒤의 선택형 MP3 출력(`--format mp3 --mp3-kbps N`). LAME(LGPL-3.0)을 링크하므로
  **기본값은 꺼짐**이며 빌드된 릴리스 바이너리에는 포함되지 않습니다.
  `cargo install --git https://github.com/emotionq-labs/masterq masterq-cli --features mp3`로 빌드합니다.
- 프리셋 필드 `output_format`, `mp3_kbps` 추가. 앨범 모드도 선택한 형식으로 저장합니다.
- 샘플레이트 변환(`--sample-rate N` / 프리셋 `sample_rate`, 순수 Rust FFT 리샘플러 `rubato`, MIT/Apache-2.0).
  DSP 체인 앞에서 변환하므로 true-peak 리미터가 최종 신호를 보호합니다.
- `album --concat`이 샘플레이트가 다른 트랙을 더 이상 거부하지 않고, 발견된 가장 높은 레이트로 전 트랙을 변환합니다.
  리포트에 `sample_rate_hz`(앨범)와 `resampled_from_hz`(트랙) 필드가 추가됩니다.
- 데스크톱 GUI(`crates/masterq-gui`, Tauri 2): 파일/앨범 폴더 드래그 앤 드롭 또는 열기, 분석 표, 근거가 있는 추천,
  프리셋 선택·편집, 진행률 표시 마스터링, 결과 표와 JSON 리포트 복사. CLI와 같은 코어를 사용하며 비파괴입니다
  (출력 폴더는 입력 폴더가 될 수 없고, 단일 트랙 출력은 기존 파일을 덮어쓰지 않음). 프런트엔드는 정적 파일이라
  Node 빌드 단계가 없고, GUI에서는 `mp3` feature를 켜지 않습니다. 파형·A/B 청취, 설치 파일, 릴리스 번들링은 아직 포함되지 않습니다.

### 변경
- CI가 Linux에서 WebKitGTK 개발 패키지를 설치해, GUI 크레이트가 워크스페이스 검사에서 빌드됩니다.
- CI는 `main`/`develop` push와 pull request에서만 실행되고, 이전 실행은 취소됩니다
  (중복 실행과 macOS 러너 대기 부담을 줄임).

### 문서
- README: 빌드된 릴리스 바이너리 설치와 체크섬 검증 안내.
- 모든 문서를 영어 + 한국어로 작성: `README.ko.md`, `CONTRIBUTING.ko.md`, `CHANGELOG.ko.md`.
  릴리스 노트에도 두 언어를 함께 싣습니다. 이 규칙을 담은 프로젝트 `CLAUDE.md`를 추가했습니다.

### 알려진 제한 사항
- GUI에는 아직 파형 보기와 라우드니스 보정 A/B 청취가 없고, 패키징되지 않습니다. 릴리스 자산에는 CLI만 들어 있습니다
  (`.dmg` / `.msi` / `.AppImage` 설치 파일 없음). 소스에서 `cargo run -p masterq-gui`로 실행하세요.

## [0.1.0] - 2026-12-10

### 추가
- `masterq-core`: EBU R128 측정(integrated LUFS, LRA, true peak), 마스터링 체인
  (하이패스, 틸트 EQ, 저역 모노, 컴프레서, true-peak 리미터, TPDF 디더), YAML 프리셋, 트랙·앨범 파이프라인.
- `masterq recommend`: 분석 기반 파라미터 추천(근거와 경고 포함).
- `masterq-cli`: `track`, `album`, `analyze`, `recommend`, `preset` 명령, `--json` 출력,
  라우드니스/true-peak 규격 미충족 시 종료 코드 `2`.
- 앨범 모드: 트랙 간 라우드니스 매칭, 편차 검사, 갭을 넣은 연속 파일(선택).
  같은 이름의 파일이 여러 형식이면 가장 좋은(무손실) 파일을 사용합니다.
- 내장 프리셋 `streaming`, `loud`, `warm`.
- MIT OR Apache-2.0 이중 라이선스, Linux·macOS·Windows CI.
- SHA-256 체크섬과 함께 CLI 바이너리(Linux x86_64, macOS arm64/x86_64, Windows x86_64)를 게시하는 릴리스 워크플로.

### 알려진 제약
- WAV 출력만 지원(MP3/FLAC 인코딩 아직 없음).
- 샘플레이트 변환 없음. `--concat`은 샘플레이트가 다른 트랙을 거부합니다.
- GUI는 계획 단계이며 포함되어 있지 않습니다.
