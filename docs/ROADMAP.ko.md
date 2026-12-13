# 로드맵 — 다음에 할 일

[English](ROADMAP.md) · **한국어**

**2026-12-14** 기준 상태입니다(최신 릴리스 `v0.4.0`). 이미 만들어진 것과 그렇게 만든 이유는
먼저 [HISTORY.ko.md](HISTORY.ko.md)를 읽으세요. 각 묶음 안에서 위에 있을수록 우선순위가 높고, 어느 항목도 특정 버전을
약속하지 않습니다. 항목을 끝내면 `HISTORY.ko.md`로 옮기고(릴리스 항목으로) 여기서는 지웁니다.

## 항목을 이어받는 방법

1. 항목의 **이유**와 **완료 기준**을 읽고, 언급된 파일을 엽니다.
2. `develop`에서 `feature/<이름>` 브랜치를 만들고, 변경은 작게 유지하며 [CONTRIBUTING.ko.md](../CONTRIBUTING.ko.md)를 따릅니다.
3. 푸시 전에 `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`를
   실행합니다(인코딩을 건드리면 `--features mp3`도).
4. 수정한 문서는 두 언어를 모두 고치고, `CHANGELOG.md`와 `CHANGELOG.ko.md`에 항목을 추가합니다.
5. 프리셋 YAML 형식 변경은 하위 호환을 유지해야 합니다. 호환을 깨면 `MAJOR` 버전을 올립니다.

## 1. 배포와 신뢰

### R1. macOS 앱 서명과 공증
- **이유:** 설치 파일에 서명이 없어서 처음 실행하면 Gatekeeper의 "Apple은 ... 확인할 수 없습니다" 창이 뜨고, 사용자가
  *그래도 열기*나 `xattr`를 써야 합니다. 새 사용자에게 가장 큰 걸림돌입니다.
- **필요한 것:** Apple Developer Program 가입(Developer ID Application 인증서와 앱 전용 암호). 소유자가 정할 일이므로
  시작하기 전에 물어보세요.
- **방법:** 인증서와 자격 증명을 저장소 secret에 넣고 Tauri 변수(`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`,
  `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`)를 `.github/workflows/release.yml`의 macOS
  GUI 빌드 단계에 넘깁니다. `crates/masterq-gui/tauri.conf.json`의 `bundle.macOS.signingIdentity: "-"`는 제거합니다.
- **완료 기준:** 깨끗한 Mac에서 내려받은 `.dmg`가 경고 없이 열리고, `spctl -a -vv MasterQ.app`이 *accepted*를 출력하며,
  두 README의 macOS 안내가 그에 맞게 줄어듭니다.

### R2. Windows 코드 서명(선택)
- **이유:** 서명 없는 NSIS·MSI 설치 파일에 SmartScreen이 "Windows의 PC 보호"를 띄웁니다.
- **필요한 것:** 코드 서명 인증서 또는 서명 서비스. 이것도 소유자가 정할 일입니다.
- **완료 기준:** 설치 파일에 유효한 서명이 있고, README의 SmartScreen 안내를 지우거나 완화할 수 있습니다.

### R3. 설치 경로 늘리기
- Homebrew(GUI는 cask, CLI는 formula), winget·Scoop 매니페스트, `masterq-core`·`masterq-cli`의 crates.io 게시
  (모든 의존성 라이선스가 호환되는지, `mp3` feature가 계속 opt-in인지 확인).
- Linux arm64와 Windows arm64 빌드. 기존 3개가 계속 초록일 때만 `release.yml` 매트릭스에 추가합니다.

### R4. 릴리스 job이 asset을 스스로 검증하게 하기
- **이유:** `release.yml`의 GUI 단계는 `continue-on-error`라서 설치 파일 빌드가 실패해도 실행은 초록으로 보입니다
  (실제 실패를 한 번 가린 적이 있습니다). 지금의 안전장치는 artifact를 사람이 직접 확인하는 것뿐입니다.
- **할 일:** `release` job에서 `gh release create` 전에 기대하는 asset 이름(타깃별 CLI 아카이브, 플랫폼별 GUI 설치 파일,
  모든 `.sha256`)이 전부 있는지 확인하고 없으면 실패시킵니다. 사전 릴리스 규칙(`v*-*` 태그는 `.msi` 없음)은 유지합니다.

## 2. 제품 기능

### R5. GUI: 파형 보기와 라우드니스를 맞춘 A/B 청취
- **이유:** 0.2.0부터 GUI의 가장 큰 빈자리입니다(`CHANGELOG.ko.md`의 알려진 제한). 수치만으로 마스터를 판단할 수는 없고,
  A/B는 원본과 결과를 **같은 음량으로** 비교해야 합니다. 아니면 더 큰 쪽이 항상 좋게 들립니다.
- **제약:** 프런트엔드는 Node 빌드 없는 순수 HTML/JS이고 CSP가 엄격하며(`default-src 'self'`), 오디오 처리는 모두
  `crates/masterq-gui/src/lib.rs`의 커맨드 뒤 `masterq-core`에 있어야 합니다. 먼저 오디오를 웹뷰로 어떻게 보낼지
  (그리기용 peak 데이터, A/B 재생 경로는 Rust인지 Web Audio인지)와 음량 보정을 어떻게 적용할지 정하세요.
- **완료 기준:** 불러온 파일의 파형이 보이고, 마스터 결과를 원본과 음량 차이 없이 번갈아 재생할 수 있으며, 동작이 두 README에
  설명되어 있습니다.

### R6. DSP: 파라메트릭 EQ
- **이유:** 지금 체인에는 하이패스와 틸트 EQ 하나(`tilt_db`)뿐입니다. 실제 마스터링에는 peaking/shelving 밴드 몇 개가 필요합니다.
- **할 일:** 프리셋 스키마에 선택 항목 `eq:` 목록(종류, 주파수, 게인, Q)을 추가하고
  `crates/masterq-core/src/dsp.rs`의 기존 biquad를 씁니다. 틸트 단계 뒤에 두고, `recommend`는 규칙으로 이유를 댈 수 있을 때만 제안합니다.
- **완료 기준:** 밴드 중심 주파수의 크기 응답을 단위 테스트로 확인하고, 새 단계를 골든 회귀 테스트로 덮으며, 기존 프리셋이
  그대로 로드됩니다.

### R7. DSP: 멀티밴드 컴프레서
- **이유:** 단일 밴드 컴프레서는 가장 큰 대역(대개 베이스)에 반응합니다. 최초 계획에는 저역 bass-mono 분할과 연결된 멀티밴드
  컴프레서가 있었습니다.
- **할 일:** Linkwitz-Riley 크로스오버(처음엔 3밴드), 프리셋에 밴드별 threshold/ratio/attack/release, 컴프레서가 동작하지
  않을 때 밴드 합이 평탄해야 합니다.
- **완료 기준:** 게인이 없을 때 크로스오버 합이 1임을 테스트로 증명하고, true-peak 리미터가 여전히 최종 신호를 지키며,
  `pipeline.rs`의 라우드니스 탐색이 계속 수렴합니다.

### R8. `masterq gui` 런처
- **이유:** 최초 설계에 있었습니다. CLI에서 데스크톱 앱으로 가는 하나의 진입점입니다.
- **할 일:** 설치된 MasterQ 앱(또는 로컬 빌드)을 찾아 열고, 없으면 다운로드 URL을 알려 주는 서브커맨드. CLI가 Tauri나
  WebKit에 의존하게 만들면 안 됩니다.

### R13. GUI: 앱에서 `masterq` CLI 설치
- **이유:** 데스크톱 앱만 설치한 사용자는 명령을 쓸 수 없습니다. 릴리스 페이지에서 CLI 아카이브를 찾아 확인하고 풀고
  `PATH`를 직접 설정해야 합니다.
- **방법:** 같은 버전의 CLI를 앱 안에 함께 넣어(Tauri `bundle.externalBin`) 오프라인에서도 설치되고 버전이 어긋나지 않게
  합니다. *Install command line tool* 동작을 추가하고 설치한 위치를 알려 줍니다. macOS·Linux는 `~/.local/bin`처럼 사용자가
  쓸 수 있는 디렉터리에 `masterq`를 두고, 그 디렉터리가 `PATH`에 없으면 안내합니다(`/usr/local/bin`은 관리자 권한이 필요).
  Windows는 사용자 폴더에 복사하고 사용자 `PATH`에 추가합니다. AppImage는 실행할 때마다 마운트 경로가 바뀌므로 링크가 아니라
  복사합니다.
- **주의:** 앱이 설치하지 않은 `masterq`(Homebrew, 직접 복사한 것)는 묻지 않고 덮어쓰지 않습니다. 함께 넣는 바이너리에서
  `mp3` feature는 제외합니다. 추가 바이너리도 macOS 번들과 함께 서명해야 합니다(R1). `release.yml`은 설치 파일보다 CLI를 먼저
  빌드해야 하고, universal `.dmg`에는 두 아키텍처가 모두 필요합니다.
- **완료 기준:** 깨끗한 macOS·Windows·Linux에서 앱으로 CLI를 설치하고, 새 터미널의 `masterq --version`이 앱 버전을 출력하며,
  앱을 올린 뒤 CLI를 갱신하고 다시 제거할 수 있고, 두 README에 설명되어 있습니다.

### R9. 앨범 단위 부가 기능
- 아직 요청되지 않은 아이디어: 유통사 제출용 라우드니스·true peak 요약 내보내기, 레퍼런스 트랙 매칭, 폴더 감시 일괄 처리.
  만들기 전에 소유자와 확인하세요.

## 3. 품질과 유지보수

### R10. 빌드만이 아니라 설치 파일도 테스트하기
- Windows와 Linux 설치 파일은 실제 기기에서 **설치해 실행해 본 적이 없고**, macOS Gatekeeper 창도 소유자만 확인했습니다.
  artifact를 설치하고 헤드리스로 실행하는 smoke job을 추가하거나, 최소한 OS별 수동 체크리스트를 문서화하세요.

### R11. GUI 테스트
- 프런트엔드와 Tauri 커맨드에는 컴파일 말고는 자동 테스트가 없습니다. `ops.rs`에 커맨드 단위 테스트를, `crates/masterq-gui/ui`에
  대한 작은 Playwright smoke 테스트를 추가하세요.

### R12. 작은 정리
- `masterq track --help`가 아직 "writes WAV"라고 합니다. 0.2.0부터 FLAC(과 선택적 MP3)이 있습니다
  (`crates/masterq-cli/src/main.rs`).
- README 로고는 배경이 투명해서 GitHub 다크 테마에서 진한 파란 글자의 대비가 낮습니다. 밝은 버전을 만들어 `<picture>`로 전환하세요.
- Linux `.deb` 패키지 이름이 `master-q`로 바뀌어, 예전 `masterq` 패키지는 업그레이드로 교체되지 않습니다. 설치하는 사람이 많아지기
  전에 이 이름을 유지할지, 번들러 설정으로 고정할지 정하세요.
- 문서만 바꾼 PR도 전체 CI 매트릭스를 돌립니다. `paths-ignore`는 **쓸 수 없습니다.** 필수 체크 `test (ubuntu-latest)`,
  `test (macos-15)`, `test (windows-latest)`가 보고되지 않아 PR을 머지할 수 없게 됩니다. 필요하다면 `docs/**`만 바뀐 경우 job
  안에서 무거운 단계만 건너뛰고 job 이름은 그대로 두세요.
