# 개발 내역

[English](HISTORY.md) · **한국어**

지금까지 만든 것, 그렇게 만든 이유, 코드만 봐서는 알기 어려운 점을 정리합니다. **2027-01-03** 기준: 최신 릴리스
`v0.9.0`(데스크톱 앱 중국어 번체 지원). 버전별 정확한 변경 목록은
[CHANGELOG.ko.md](../CHANGELOG.ko.md)에, 앞으로 할 일은 [ROADMAP.ko.md](ROADMAP.ko.md)에 있습니다.

## MasterQ란

Rust로 만든 오픈소스 크로스플랫폼(macOS · Windows · Linux) 음원 마스터링 도구로, **CLI**(`masterq`)와 **데스크톱 GUI**
(Tauri)를 제공합니다. AI를 활용한 앨범 제작 흐름에서 마스터링 단계를 자동화하려고 만들었습니다. 곡마다 측정하고, 작은 마스터링
체인을 적용해 라우드니스와 true-peak 규격을 맞추며, 앨범 안의 곡들을 같은 음량으로 유지합니다. **AI Native**를 지향해서 CLI는
AI 에이전트가 직접 호출하도록(`--json` 출력, 결정적 exit code, 비파괴 기본값) 설계했고, 프로젝트 자체도 AI 어시스턴트와 함께
설계·구현했습니다.

표기: 제품은 **MasterQ**로 쓰고, 명령·crate·저장소·릴리스 asset 이름은 소문자를 그대로 씁니다(`masterq`, `masterq-core`,
`emotionq-labs/masterq`, `masterq-gui-vX.Y.Z-...`).

## 구조

Cargo workspace, edition 2021, 라이선스 `MIT OR Apache-2.0`.

| Crate | 역할 |
|---|---|
| `masterq-core` | 라이브러리: 오디오 입출력, 측정, DSP 체인, 프리셋, 트랙·앨범 파이프라인, 분석과 추천. |
| `masterq-cli` | `masterq` 바이너리(clap): `track`, `album`, `analyze`, `recommend`, `preset`. |
| `masterq-gui` | Tauri 2 데스크톱 앱. `ui/`의 정적 프런트엔드(순수 HTML/JS/CSS, Node 빌드 없음)가 같은 코어를 감싼 Rust 커맨드(`capabilities`, `load`, `master`, `restart`)를 호출합니다. |

코어 모듈(`crates/masterq-core/src`): `audio`(symphonia 디코드, hound WAV), `measure`(`ebur128`로 EBU R128: integrated LUFS,
LRA, true peak), `dsp`(biquad, bass-mono, 컴프레서, look-ahead 리미터), `resample`(rubato), `encode`(`flac-codec` FLAC, 선택
MP3), `tags`(MP3 원본의 메타데이터), `preset`(YAML), `pipeline`(트랙·앨범 마스터링), `analysis`(분석과 규칙 기반 추천).

**마스터링 체인:** 하이패스 → 틸트 EQ → bass-mono → 컴프레서 → 라우드니스 매칭 → true-peak 리미터 → 디더.
라우드니스 매칭은 목표에 가장 가까운 패스를 남기는 게인 탐색이고, 남은 true-peak 초과는 게인이 아니라 리미터 ceiling이
흡수합니다. 앨범 모드는 모든 곡을 측정해 음량을 맞추고, 편차 허용치를 검사하며, 곡 사이에 간격을 둔 연속 파일도 쓸 수 있습니다.
리포트는 JSON이고, exit code `2`는 라우드니스·true-peak·편차 규격을 못 맞췄다는 뜻입니다.

**내장 프리셋:** `streaming`(-14 LUFS), `warm`(-12 LUFS, 따뜻한 쪽으로 약한 틸트), `loud`(-10 LUFS). `presets/` 폴더에 같은 세 개가
샘플 YAML(`emotionq-*.yaml`)로 있습니다. GUI 목표는 streaming(-14), balanced(-12), loud(-10)입니다. 추천은 학습 모델이 아닌
휴리스틱이며 모든 판단에 이유가 출력됩니다.

## 릴리스 연표

| 버전 | 날짜 | 핵심 |
|---|---|---|
| 0.1.0 | 2026-12-10 | 코어, CLI, 프리셋, `recommend`, 앨범 모드, 3개 OS CI, CLI 바이너리와 체크섬을 올리는 릴리스 워크플로. |
| 0.2.0 | 2026-12-11 | FLAC 출력, 선택 MP3(`mp3` feature, LAME은 LGPL), 샘플레이트 변환, 레이트가 섞인 앨범 concat, 첫 GUI, 영·한 이중 문서와 `CLAUDE.md`. |
| 0.2.1 | 2026-12-12 | 리미터가 샘플 사이 피크를 감지(4x 보간)하고 음원을 2.5 ms 늦추지 않음, 릴리스 워크플로의 macOS job 하나로 통합. |
| 0.2.2 | 2026-12-12 | true peak가 ceiling 바로 아래에 안착, 라우드니스 탐색이 최선의 패스를 유지. |
| 0.2.3 | 2026-12-13 | `track --dry-run`, `gain_applied_db`에 safety trim 반영. |
| 0.2.4 | 2026-12-13 | bass-mono 수정(저역이 모노가 되지 않았음), 합성 신호 골든 회귀 테스트. |
| 0.3.0 | 2026-12-13 | 릴리스마다 GUI 설치 파일 배포: macOS universal `.dmg`, Windows NSIS + `.msi`, Linux `.AppImage` + `.deb`. Linux CLI를 Ubuntu 22.04(glibc 2.35)에서 빌드. |
| 0.3.1 | 2026-12-13 | MasterQ 표기, 새 앱 아이콘과 README 로고, `.deb` 패키지 이름 `master-q`, macOS 첫 실행 안내 보강. |
| 0.4.0 | 2026-12-14 | GUI 테마 설정(System / Light / Dark)과 앱 상단 MasterQ 로고. |
| 0.5.0 | 2026-12-22 | 모든 마스터링 값을 조절할 수 있는 GUI auto·advanced 모드, 서명된 앱 내 업데이트. |
| 0.6.0 | 2026-12-31 | MP3를 마스터링할 때 커버 이미지와 태그를 MP3·WAV·FLAC 출력에 유지. |
| 0.7.0 | 2027-01-01 | GUI Studio 레이아웃, 파형, 라우드니스를 맞춘 A/B 청취, 실제 분석 진행률, 릴리스 바이너리에 MP3 출력 포함. |
| 0.7.1 | 2027-01-01 | 수정: 클라우드 동기화 폴더에 마스터링할 때 시간 초과로 실패하고 빈 파일이 남던 문제. |
| 0.8.0 | 2027-01-03 | GUI 한국어·영어·중국어(간체)·일본어 지원과 언어 설정. |
| 0.9.0 | 2027-01-03 | GUI 중국어 번체 지원. |

## 결정과 이유

- **자체 DSP, ffmpeg 없음.** 플랫폼마다 단일 바이너리이고, 결과를 테스트로 고정할 수 있습니다.
- **LAME은 릴리스에는 넣고 기본 빌드에서는 뺍니다**(소유자 결정, 2027-01-01). MP3에는 `mp3` feature 뒤의 LAME(LGPL)이 필요합니다. 0.6.0까지는
  릴리스 바이너리에서 뺐지만, 데스크톱 앱에서 MP3 출력은 기본으로 기대하는 기능이라 이제 `release.yml`이 CLI와 설치 파일을
  `--features mp3`로 빌드합니다. 대신 모든 아카이브와 설치 파일에 `licenses/`(라이선스 전문과 수정한 LAME으로 다시 빌드하는 방법)를 넣고,
  앱 환경설정에 LAME을 표기합니다. 기본 빌드는 MIT/Apache-2.0만 유지하며, 호환되지 않는 다른 라이선스는 추가하지 않습니다.
- **출력은 시스템 임시 폴더에서 완성한 뒤 이름을 바꿔 옮깁니다.** 0.7.0에서 OneDrive 안의 출력 파일을 덮어쓰다가 파일을 비운 직후
  `ETIMEDOUT`으로 실패했고, 이전 결과도 잃었습니다. 제자리에 직접 쓰지 말고, 대상 옆에 먼저 만들지도 마세요. 클라우드 클라이언트가 그
  파일을 가져갑니다. 다른 드라이브면 숨김 폴더에 복사한 뒤 이름을 바꿉니다.
- **MP3에는 LAME info tag가 필요합니다.** LAME은 스트림 맨 앞에 이 태그용 빈 프레임을 둡니다. 태그와 완전한 flush(`FlushGap`)가 없으면 소리가
  2257샘플 늦게 나오고 끝이 잘렸습니다. `mp3_has_no_delay_and_keeps_the_end`가 이를 검사하며, A/B 싱크가 여기에 달려 있습니다.
- **정적 프런트엔드의 Tauri.** 유지할 Node 도구 체인이나 번들러가 없고, CSP는 `default-src 'self'`입니다.
- **GUI 테마는 JavaScript에서 결정.** `ui/theme.js`가 실제 적용할 `light`/`dark` 값을 `<html data-theme>`에 넣으므로, CSS와 로고는
  `prefers-color-scheme`를 쓰지 않습니다(직접 고른 값이 OS 설정보다 우선해야 합니다). CSP가 inline script를 막고 첫 화면부터 테마가
  적용되어야 해서 별도 파일로 만들어 `<head>`에서 불러옵니다. 선택은 `localStorage`에 저장하고, 창 제목 표시줄은 창의 `setTheme` API로
  맞춥니다.
- **GUI 언어(0.8.0): 라이브러리 없는 자체 i18n.** `ui/messages.js`에 모든 문구를 `key: [en, ko, zh-CN, zh-TW, ja]`로 두고 `ui/i18n.js`가 화면에 바로
  적용하므로, 언어를 바꿔도 새로 고침 없이 폼이 유지됩니다. Node 없이 Rust 테스트로 검사할 수 있도록 이 객체는 유효한 JSON으로
  둡니다. 코어는 영어를 유지합니다. 추천에는 영어 문장으로 출력되는 `Note`(종류와 수치)가 담기고, GUI는 구조화된 형태
  (`ops::Advice`)를 받아 번역합니다. 오류는 `ops::Failure`가 같은 방식으로 처리합니다. 오류 안의 기술적인 내용(디코더·OS 메시지)은
  그대로 둡니다. `Info.plist`에 지원 언어(`CFBundleLocalizations`)를 적은 이유는, 없으면 macOS가 자체 파일 대화상자를 영어로 표시하기
  때문입니다. 번체는 대만식 용어를 쓰며 홍콩·마카오에도 적용합니다. macOS 메뉴 막대, 프리셋 이름, 복사한 JSON 리포트는 번역하지 않습니다.
- **GUI 모드: auto와 advanced(0.5.0).** auto는 추천값 그대로 마스터링하고, advanced는 프리셋의 모든 DSP 값을 편집합니다. 손대지
  않은 advanced 폼은 추천값을 따라가므로 미세 조정의 출발점이 되고, 한 번 편집하면 모드나 파일을 바꿔도 유지됩니다. 디코드는 느리고
  규칙 계산은 가벼워서 `load`가 분석 결과와 목표별 추천을 한꺼번에 돌려줍니다. 납품 설정(포맷, 비트 심도, 샘플레이트, 디더)은 두
  모드가 공유하며 프리셋이 덮어쓰지 않습니다. 슬라이더 범위는 `ui/app.js`의 `GROUPS`에 있고, 프리셋에 새 필드를 추가하면
  여기와 `field.*` 문구에도 넣어야 합니다.
- **GUI 레이아웃: Studio(0.7.0).** 트랙 목록, 선택한 트랙, 설정으로 나눕니다. 목표 중심안과 시그널 체인안 대신 고른 이유는
  파형과 A/B 청취가 들어갈 자리가 있기 때문입니다. 두 레인(`ui/index.html`의 `.lanes`)은 `Audio::waveform`의 peak를 그립니다. 이 값은
  분석 결과와 리포트 옆의 `waveforms`로 보내며 CLI의 JSON에는 없습니다.
  페이지가 아니라 각 칸이 스크롤되므로 실행 막대가 항상 보입니다. `ui/app.js`의 `render()`가 `state`로 전체를 다시 그립니다. 끝난 결과는
  설정을 바꿔도 화면에 남고, 설정이 바뀌었다고 표시됩니다. CSP가 외부 글꼴을 막으므로 Inter와 Space Grotesk(OFL 1.1, Latin subset,
  라이선스는 `ui/fonts/`)를 앱에 포함했고, 다른 문자는 시스템 글꼴을 씁니다.
- **A/B 재생은 Web Audio를 씁니다**(`ui/player.js`). `lyricq`와 같은 방식이며, 거기서 측정한 결과 `<audio>` 요소는 위치를 추정할 뿐이었습니다.
  디코딩은 Rust가 하므로(`pcm`, 16비트, 바이너리 IPC라서 CSP에 `connect-src ipc:` 필요) 모든 WebView에서 모든 포맷이 재생되고 파형과 맞습니다.
  전환할 때는 같은 시계 위에 새 소리를 예약합니다. 선택한 트랙만 메모리에 두며 처음 재생할 때 불러옵니다(48 kHz 스테레오 기준 한쪽당 1분에
  약 23 MB). Equal loudness는 낮추기만 합니다. WebKitGTK는 GStreamer로 재생하므로 AppImage에 이를 포함하고(`bundleMediaFramework`)
  `.deb`는 플러그인에 의존합니다.
- **분석 진행률은 애니메이션이 아니라 실제 값입니다.** core에 `read_with_progress`, `measure_with_progress`, `analyze_with_progress`가
  있고, `ops::analyze_path`가 파일 크기로 가중해 `load://progress`를 보냅니다. 단계별 비율(`DECODE_SHARE`, `MEASURE_SHARE`)은 릴리스
  빌드에서 잰 값이며, 디버그 빌드에서는 라우드니스 측정이 훨씬 오래 걸립니다. 이 화면의 파형은 장식입니다.
- **앱 내 업데이트(0.5.0).** `tauri-plugin-updater`가 `releases/latest/download/latest.json`을 읽습니다. pre-release는 "latest"가 되지
  않으므로 제안되지 않습니다. 설치는 항상 사용자가 확인하고, 마스터링 중에는 막힙니다. 업데이트 서명 키는 OS 코드 서명과 별개라서 Apple·
  Windows 인증서 없이도 동작합니다. **개인 키를 잃으면 이미 설치된 앱을 다시는 업데이트할 수 없으므로** GitHub 밖에 백업해 두세요.
  updater 플러그인은 설치된 앱에서만 등록합니다. macOS에서는 번들이 아닌 실행 파일이면 그 폴더를 통째로 교체하므로, `cargo run`에서
  업데이트하면 `target/debug`가 지워집니다.
  `requireSignedVersion`은 예전 서명 파일을 새 버전이라고 속이는 것을 거부합니다. 매니페스트에는 설치 형식별 키(`linux-x86_64-deb` 등)만
  넣습니다. 일반 키를 넣으면 `.deb` 설치본에 AppImage가 제안되기 때문입니다. `createUpdaterArtifacts`는 별도 파일
  `tauri.updater.conf.json`에 있습니다. 기본 설정에 두면 개인 키가 없는 모든 빌드가 실패합니다. 앱 버전은 이제 workspace
  `Cargo.toml`에서만 가져옵니다. `tauri.conf.json`에 사본을 두고 올리는 것을 잊으면 같은 업데이트가 끝없이 제안됩니다.
- **MP3 메타데이터는 ID3 프레임을 원본 바이트 그대로 복사합니다(0.6.0).** `tags.rs`는 ID3v2 프레임을 MP3와 WAV(`id3 ` chunk)에 바이트
  단위로 복사하며, `id3` crate(MIT)로 다시 인코딩하지 않습니다. 이 crate의 디코더는 손상된 프레임을 만나면 멈추고 중복 프레임을 합치기
  때문입니다. crate는 디코딩이 필요한 FLAC 출력, ID3v1만 있는 파일, 리포트에만 씁니다. 이전 오디오에 묶인 프레임(ReplayGain, `RVA2`,
  `iTunNORM`, `iTunSMPB`, `MLLT` 등)은 플레이어가 새 마스터에 적용하게 되므로 뺍니다. 프레임 목록을 해석할 수 없으면 태그 전체를
  그대로 복사합니다. MP3 입력만 대상입니다.
- **기본은 비파괴.** 출력은 `mastered/`로 가고, GUI는 출력 폴더가 입력 폴더와 같으면 거부합니다.
- **(당분간) 무서명 배포.** Apple Developer ID와 Windows 인증서가 없습니다. macOS 번들은 **ad-hoc 서명**(`signingIdentity: "-"`)입니다.
  이것이 없으면 번들이 링커 서명뿐이라 `codesign --verify`가 실패하고 Apple Silicon이 앱을 손상된 것으로 보고할 수 있었습니다.
  공증은 아직 없어서 Gatekeeper가 경고합니다(로드맵 R1).
- **Git flow.** `main`과 `develop`은 관리자를 포함해 모두에게 보호됩니다(PR + `test` 체크 3개 + `branch-policy`, strict).
  merge commit만 허용합니다(squash와 rebase는 꺼 둠). `release/X.Y.Z`는 `main`에 머지하고, 주석 태그 `vX.Y.Z`를 그 머지
  커밋에 붙인 뒤 `chore/backmerge-*` PR로 `main`을 `develop`에 되돌려 머지하고 릴리스 브랜치를 지웁니다. `branch-policy`는
  `pull_request`를 씁니다. GitHub은 public 저장소에서 `pull_request_target`을 기본으로 차단해서(실행이 `startup_failure`로
  끝나고, 보고되지 않는 필수 체크가 모든 merge를 막습니다) 쓸 수 없었습니다. 따라서 PR이 자신을 검사하는 규칙을 바꿀 수
  있으므로, 이 파일의 변경은 리뷰에서 확인해야 합니다.
- **Linux는 Ubuntu 22.04에서 빌드.** WebKitGTK 4.1(Tauri에 필요)이 있는 가장 오래된 러너입니다. 바이너리는 빌드 머신의 glibc에
  링크되므로, 더 새 러너를 쓰면 오래된 배포판이 빠집니다.

## 잊기 쉬운 교훈

- **돌아가는지만이 아니라 숫자를 검증하세요.** 리미터가 true peak를 놓치고 지연을 만든 적이 있고, bass-mono가 side 신호를 줄이지 않고
  키운 적이 있습니다. 둘 다 측정으로 찾았고, 이제 골든 테스트가 지킵니다.
- **`continue-on-error`는 실패를 가립니다.** `release.yml`의 GUI 단계는 CLI 릴리스를 막으면 안 되므로, 설치 파일 빌드가 깨져도 실행은
  초록으로 보입니다. 릴리스 워크플로를 바꾼 뒤에는 실행의 artifact 목록을 보고 job 로그를 읽으세요.
- **PR 실행은 태그 실행과 다릅니다.** PR에서 `GITHUB_REF_NAME`은 태그가 아니라 `26/merge` 같은 값이라, 파일 이름은 "Resolve release
  name" 단계가 정하는 `RELEASE_TAG`로 만듭니다. `release` job은 `v*` 태그에서만 실행됩니다.
- **Windows 단계는 PowerShell로 실행됩니다.** `$VAR`가 있는 단계는 `shell: bash`가 필요합니다(`$TAURI_CLI_VERSION`이 비어서
  `cargo install --version ''`가 Windows에서 조용히 실패한 적이 있습니다).
- **MSI는 사전 릴리스 버전을 담을 수 없어서** `v*-*` 태그에서는 `msi`를 뺍니다.
- **macOS 러너는 귀합니다.** 두 Apple 타깃과 GUI가 macOS job 하나를 공유하며, 릴리스를 다시 돌리는 것은 의식적인 결정이어야
  합니다. 패키징 파일만 바뀌면 `release.yml`이 (게시 없이) 빌드만 합니다.
- **릴리스 노트는 두 changelog에 모두 있어야 합니다.** 워크플로가 `CHANGELOG.md`와 `CHANGELOG.ko.md`의 `[X.Y.Z]` 항목으로 GitHub
  Release 본문을 만들고, 한쪽이라도 없으면 실패합니다.
- **Tauri는 `productName`으로 패키지 이름을 정합니다.** `MasterQ`로 바꾸자 macOS 번들이 `MasterQ.app`, `.deb` 패키지가 `master-q`가 되었고,
  실행 파일은 `masterq-gui` 그대로입니다.

## 검증한 것과 하지 못한 것

- **검증함:** Linux·macOS·Windows의 CI(fmt, clippy `-D warnings`, 테스트), 3개 OS 설치 파일 빌드의 파일 형식과 체크섬, macOS universal
  `.dmg`의 두 아키텍처·유효한 ad-hoc 서명·앱 실행, 소유자가 내려받은 빌드에서 본 Gatekeeper 창과 문서화한 해결 방법.
- **GUI 테마:** Tauri API를 mock한 브라우저에서 확인했고, macOS 앱에서의 동작은 소유자가 확인했습니다. Windows와 Linux에서는
  확인하지 않았습니다.
- **GUI auto/advanced 모드:** Tauri API를 mock한 브라우저에서 확인했고 `load`는 단위 테스트로 확인했습니다. 패키징한 macOS arm64
  테스트 빌드에서도 두 모드를 실행했습니다. Windows와 Linux에서는 확인하지 않았습니다.
- **GUI Studio 레이아웃:** Tauri API를 mock한 Chromium에서 820 x 600 이상으로 확인했습니다. 패키징한 앱과 Windows·Linux의 WebView에서는
  아직 확인하지 않았습니다.
- **GUI 언어:** 다섯 언어 모두 Tauri API를 mock한 Chromium에서 확인했습니다(1280 x 820과 820 x 600에서 번역 누락이나 잘린 글자 없음). 중국어와
  일본어 번역은 원어민 검수를 받지 않았고, 패키징한 macOS
  앱에서는 시작 화면만 확인했습니다(시스템 언어를 따른 중국어 간체·번체와 일본어). Windows와 Linux에서는 확인하지 않았습니다.
- **앱 내 업데이트:** macOS arm64에서 테스트 빌드 두 개와 로컬 서버로 전 과정(확인, 서명 검증, 교체, 재시작)을 실행했고, 변조한 파일과
  버전이 다른 파일은 거부되었습니다. Windows, Linux, 실제로 게시된 `latest.json`은 아직 확인하지 않았습니다.
- **검증하지 못함:** 실제 기기에서 Windows·Linux 설치 파일을 설치해 실행하는 것, Windows SmartScreen 창, OS별 셸에서 앱 아이콘이
  어떻게 보이는지. 로드맵 R10을 보세요.

## 파일 위치

- `.github/workflows/ci.yml`(체크)과 `release.yml`(`v*` 태그의 CLI 아카이브와 GUI 설치 파일), `.github/scripts/package-gui.sh`가
  설치 파일을 모아 체크섬을 만듭니다.
- `crates/masterq-gui/tauri.conf.json`(제품 이름, 번들 대상, 아이콘), `icons/`(`assets/AppIcon.png`에서 `cargo tauri icon`으로 생성,
  CLI 버전은 `release.yml`의 `TAURI_CLI_VERSION`으로 고정).
- `ui/logo.png`, `ui/logo-dark.png`(앱 상단 로고)는 `assets/AppLogo.png`를 잘라 높이 96px로 만든 사본입니다. dark용은
  글자를 dark theme 글자색으로 바꾼 것입니다. 로고가 바뀌면 둘 다 다시 만듭니다.
- `assets/`에는 아이콘과 로고 원본이 있습니다. `docs/`는 문서 전용이며 어떤 빌드·설치 파일·crate·GitHub 소스 아카이브에도 들어가지 않습니다.
