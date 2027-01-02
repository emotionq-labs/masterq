"use strict";
// Every text of the app, in the order of LANGUAGES. The object must stay valid JSON: a test in src/ops.rs reads
// it and checks that no language, key or {placeholder} is missing. i18n.js explains how the texts are used.
// The English note.* texts are those of masterq-core (src/note.rs).
const LANGUAGES = ["en", "ko", "zh-CN", "zh-TW", "ja"];
const MESSAGES = {
  "open.file": ["Open file…", "파일 열기…", "打开文件…", "開啟檔案…", "ファイルを開く…"],
  "open.folder": ["Open folder…", "폴더 열기…", "打开文件夹…", "開啟資料夾…", "フォルダを開く…"],
  "dismiss": ["Dismiss", "닫기", "关闭", "關閉", "閉じる"],

  "prefs.title": ["Preferences", "환경설정", "偏好设置", "偏好設定", "環境設定"],
  "prefs.language": ["Language", "언어 (Language)", "语言 (Language)", "語言 (Language)", "言語 (Language)"],
  "prefs.system": ["System", "시스템 설정", "跟随系统", "跟隨系統", "システム設定"],
  "prefs.theme": ["Theme", "테마", "主题", "主題", "テーマ"],
  "prefs.light": ["Light", "라이트", "浅色", "淺色", "ライト"],
  "prefs.dark": ["Dark", "다크", "深色", "深色", "ダーク"],
  "prefs.lame": [
    "MP3 encoder: LAME (LGPL), lame.sourceforge.io",
    "MP3 인코더: LAME (LGPL), lame.sourceforge.io",
    "MP3 编码器：LAME (LGPL)，lame.sourceforge.io",
    "MP3 編碼器：LAME (LGPL)，lame.sourceforge.io",
    "MP3 エンコーダー: LAME (LGPL)、lame.sourceforge.io"
  ],

  "update.auto": ["Check for updates when the app starts", "앱을 시작할 때 업데이트 확인", "启动应用时检查更新", "啟動應用程式時檢查更新", "アプリの起動時にアップデートを確認"],
  "update.now": ["Check for updates now", "지금 업데이트 확인", "立即检查更新", "立即檢查更新", "今すぐアップデートを確認"],
  "update.checking": ["Checking…", "확인하는 중…", "正在检查…", "正在檢查…", "確認中…"],
  "update.latest": ["MasterQ is up to date", "최신 버전입니다", "MasterQ 已是最新版本", "MasterQ 已是最新版本", "最新バージョンです"],
  "update.checkFailed": [
    "Could not check for updates: {error}. Releases: {url}",
    "업데이트를 확인하지 못했습니다: {error}. 릴리스: {url}",
    "无法检查更新：{error}。发布页面：{url}",
    "無法檢查更新：{error}。發行頁面：{url}",
    "アップデートを確認できませんでした: {error}。リリース: {url}"
  ],
  "update.available": [
    "MasterQ {version} is available (you have {current})",
    "MasterQ {version} 버전이 나왔습니다 (현재 {current})",
    "MasterQ {version} 已发布（当前版本 {current}）",
    "MasterQ {version} 已推出（目前版本 {current}）",
    "MasterQ {version} を利用できます（現在 {current}）"
  ],
  "update.download": ["Update download", "업데이트 내려받기", "更新下载进度", "更新下載進度", "アップデートのダウンロード"],
  "update.later": ["Later", "나중에", "稍后", "稍後", "後で"],
  "update.install": ["Install and restart", "설치하고 다시 시작", "安装并重新启动", "安裝並重新啟動", "インストールして再起動"],
  "update.installing": ["Installing…", "설치하는 중…", "正在安装…", "正在安裝…", "インストール中…"],
  "update.notes": ["What is new", "새로운 기능", "新增内容", "新增內容", "新機能"],
  "update.failed": [
    "The update was not installed: {error}. You can download it from {url}",
    "업데이트를 설치하지 못했습니다: {error}. {url} 에서 직접 내려받을 수 있습니다",
    "更新未能安装：{error}。可从 {url} 下载",
    "更新未能安裝：{error}。可從 {url} 下載",
    "アップデートをインストールできませんでした: {error}。{url} からダウンロードできます"
  ],

  "start.title": ["Drop an album folder or a track", "앨범 폴더나 음원 파일을 끌어다 놓으세요", "将专辑文件夹或音频文件拖到这里", "將專輯資料夾或音訊檔案拖曳到這裡", "アルバムのフォルダまたは曲をドロップ"],
  "start.text": [
    "MasterQ measures it and suggests settings. Your original files are never changed.",
    "MasterQ가 음원을 측정해 알맞은 설정을 추천합니다. 원본 파일은 절대 바꾸지 않습니다.",
    "MasterQ 会进行测量并推荐设置，绝不会更改原始文件。",
    "MasterQ 會進行測量並建議設定，絕不會更改原始檔案。",
    "MasterQ が測定して設定を提案します。元のファイルは変更されません。"
  ],
  "start.drop": ["Drop to analyze", "놓으면 분석을 시작합니다", "松开即可分析", "放開即可分析", "ドロップして分析"],

  "load.title": ["Analyzing {name}…", "{name} 분석 중…", "正在分析 {name}…", "正在分析 {name}…", "{name} を分析中…"],
  "load.track": ["Track {index} of {total}: {file}", "트랙 {index}/{total}: {file}", "第 {index}/{total} 首：{file}", "第 {index}/{total} 首：{file}", "トラック {index}/{total}: {file}"],
  "load.progress": ["Analysis progress", "분석 진행률", "分析进度", "分析進度", "分析の進行状況"],
  "load.text": [
    "Measuring loudness, true peak and tone. Nothing is written yet.",
    "라우드니스, 트루 피크, 음색을 측정하고 있습니다. 아직 아무 파일도 쓰지 않습니다.",
    "正在测量响度、真峰值和音色。此时不会写入任何文件。",
    "正在測量響度、真實峰值和音色。此時不會寫入任何檔案。",
    "ラウドネス、トゥルーピーク、音色を測定しています。まだ何も書き込みません。"
  ],

  "tracks.title": ["Tracks", "트랙", "曲目", "曲目", "トラック"],
  "tracks.one": ["{n} track, {time}", "{n}곡, {time}", "{n} 首，{time}", "{n} 首，{time}", "{n} 曲、{time}"],
  "tracks.many": ["{n} tracks, {time}", "{n}곡, {time}", "{n} 首，{time}", "{n} 首，{time}", "{n} 曲、{time}"],
  "tracks.done": ["Done", "완료", "完成", "完成", "完了"],
  "tracks.working": ["Working", "처리 중", "处理中", "處理中", "処理中"],
  "tracks.noteRunning": ["Mastering in order", "순서대로 마스터링 중", "正在按顺序母带处理", "正在依序進行母帶處理", "順番にマスタリング中"],
  "tracks.noteAfter": ["LUFS after mastering", "마스터링 후 LUFS", "母带处理后的 LUFS", "母帶處理後的 LUFS", "マスタリング後の LUFS"],
  "tracks.noteSource": ["LUFS of the source", "원본의 LUFS", "原始音频的 LUFS", "原始音訊的 LUFS", "元の音源の LUFS"],

  "original": ["Original", "원본", "原始", "原始", "オリジナル"],
  "mastered": ["Mastered", "마스터", "母带", "母帶", "マスター"],
  "off": ["off", "끔", "关", "關", "オフ"],
  "detail.title": ["Selected track", "선택한 트랙", "所选曲目", "所選曲目", "選択中のトラック"],
  "detail.mono": ["mono", "모노", "单声道", "單聲道", "モノラル"],
  "detail.stereo": ["stereo", "스테레오", "立体声", "立體聲", "ステレオ"],
  "detail.channels": ["{n} channels", "{n}채널", "{n} 声道", "{n} 聲道", "{n} チャンネル"],
  "detail.notMade": ["not made yet", "아직 없음", "尚未生成", "尚未產生", "未作成"],
  "detail.noMaster": ["Master to compare it with the original.", "마스터링하면 원본과 비교할 수 있습니다.", "完成母带处理后即可与原始音频对比。", "完成母帶處理後即可與原始音訊比較。", "マスタリングすると元の音源と比較できます。"],

  "stat.loudness": ["Loudness", "라우드니스", "响度", "響度", "ラウドネス"],
  "stat.truePeak": ["True peak", "트루 피크", "真峰值", "真實峰值", "トゥルーピーク"],
  "stat.gain": ["Gain", "게인", "增益", "增益", "ゲイン"],
  "stat.was": ["was {value}", "이전 {value}", "原为 {value}", "原為 {value}", "処理前 {value}"],
  "stat.target": ["target {value}", "목표 {value}", "目标 {value}", "目標 {value}", "目標 {value}"],
  "stat.source": ["source", "원본", "原始音频", "原始音訊", "元の音源"],
  "stat.applied": ["applied", "적용됨", "已应用", "已套用", "適用済み"],
  "stat.estimate": ["estimate", "예상", "预计", "預估", "予測"],

  "player.title": ["Playback", "재생", "播放", "播放", "再生"],
  "player.play": ["Play", "재생", "播放", "播放", "再生"],
  "player.pause": ["Pause", "일시 정지", "暂停", "暫停", "一時停止"],
  "player.side": ["Listen to", "들을 음원", "试听", "試聽", "聴く音源"],
  "player.sync": ["Sync position", "재생 위치 맞추기", "同步播放位置", "同步播放位置", "再生位置を同期"],
  "player.match": ["Equal loudness", "같은 음량으로 듣기", "等响度试听", "等響度試聽", "同じ音量で聴く"],
  "player.failed": ["Playback: {error}", "재생 오류: {error}", "播放出错：{error}", "播放發生錯誤：{error}", "再生エラー: {error}"],
  "seek.original": ["Original position", "원본 재생 위치", "原始音频播放位置", "原始音訊播放位置", "オリジナルの再生位置"],
  "seek.mastered": ["Mastered position", "마스터 재생 위치", "母带播放位置", "母帶播放位置", "マスターの再生位置"],

  "why.title": ["Why these settings", "이 설정을 추천하는 이유", "推荐这些设置的原因", "建議這些設定的原因", "この設定の理由"],

  "table.title": ["All tracks", "전체 트랙", "所有曲目", "所有曲目", "すべてのトラック"],
  "table.file": ["File", "파일", "文件", "檔案", "ファイル"],
  "table.before": ["Before", "이전", "处理前", "處理前", "処理前"],
  "table.after": ["After (LUFS)", "이후 (LUFS)", "处理后 (LUFS)", "處理後 (LUFS)", "処理後 (LUFS)"],
  "table.resampled": ["Resampled", "리샘플링", "重采样", "重新取樣", "リサンプリング"],
  "table.from": ["from {rate} Hz", "{rate} Hz에서 변환", "原为 {rate} Hz", "原為 {rate} Hz", "{rate} Hz から変換"],
  "table.length": ["Length", "길이", "时长", "長度", "長さ"],
  "table.rate": ["Rate", "샘플레이트", "采样率", "取樣率", "サンプルレート"],
  "table.channels": ["Ch", "채널", "声道", "聲道", "Ch"],
  "table.clipped": ["Clipped", "클리핑", "削波", "削波", "クリップ"],
  "pass": ["PASS", "통과", "合格", "合格", "合格"],
  "fail": ["FAIL", "미달", "不合格", "不合格", "不合格"],

  "settings.title": ["Settings", "설정", "设置", "設定", "設定"],
  "mode.title": ["Mode", "모드", "模式", "模式", "モード"],
  "mode.auto": ["Auto", "자동", "自动", "自動", "自動"],
  "mode.advanced": ["Advanced", "고급", "高级", "進階", "詳細"],
  "goal.title": ["Goal", "목표", "目标", "目標", "目標"],
  "goal.streaming": ["Streaming", "스트리밍", "流媒体", "串流", "ストリーミング"],
  "goal.balanced": ["Balanced", "균형", "均衡", "均衡", "バランス"],
  "goal.loud": ["Loud", "크게", "响亮", "響亮", "ラウド"],
  "summary.truePeak": ["True-peak ceiling", "트루 피크 상한", "真峰值上限", "真實峰值上限", "トゥルーピーク上限"],
  "summary.highpass": ["High-pass", "하이패스", "高通", "高通", "ハイパス"],
  "summary.tilt": ["Tilt", "틸트", "倾斜均衡", "傾斜等化", "チルト"],
  "summary.mono": ["Bass mono below", "저역 모노 기준", "低频单声道上限", "低頻單聲道上限", "低域モノラル上限"],
  "summary.compressor": ["Compressor", "컴프레서", "压缩器", "壓縮器", "コンプレッサー"],
  "summary.ratio": ["{ratio}:1 at {threshold} dB", "{ratio}:1, {threshold} dB", "{ratio}:1，{threshold} dB", "{ratio}:1，{threshold} dB", "{ratio}:1、{threshold} dB"],

  "form.startFrom": ["Start from", "시작 값", "起始设置", "起始設定", "開始設定"],
  "form.mine": ["My settings", "내 설정", "我的设置", "我的設定", "自分の設定"],
  "form.recommended": ["Recommended, {goal}", "추천: {goal}", "推荐：{goal}", "建議：{goal}", "おすすめ: {goal}"],
  "form.preset": ["Preset: {name}", "프리셋: {name}", "预设：{name}", "預設集：{name}", "プリセット: {name}"],
  "form.reset": ["Undo my changes", "변경한 값 되돌리기", "撤销我的更改", "復原我的變更", "変更を元に戻す"],
  "form.notNumber": ["{field} is not a number", "{field} 값이 숫자가 아닙니다", "{field} 不是数字", "{field} 不是數字", "{field} が数値ではありません"],
  "form.outOfRange": [
    "{field} must be between {min} and {max}",
    "{field} 값은 {min}에서 {max} 사이여야 합니다",
    "{field} 必须介于 {min} 和 {max} 之间",
    "{field} 必須介於 {min} 和 {max} 之間",
    "{field} は {min} から {max} の範囲で指定してください"
  ],

  "group.loudness": ["Loudness", "라우드니스", "响度", "響度", "ラウドネス"],
  "group.tone": ["Tone and low end", "음색과 저역", "音色与低频", "音色與低頻", "音色と低域"],
  "group.compressor": ["Compressor", "컴프레서", "压缩器", "壓縮器", "コンプレッサー"],
  "group.limiter": ["Limiter", "리미터", "限制器", "限制器", "リミッター"],
  "group.fades": ["Fades (every track)", "페이드 (모든 트랙)", "淡入淡出（每首曲目）", "淡入淡出（每首曲目）", "フェード（全トラック）"],
  "group.album": ["Album", "앨범", "专辑", "專輯", "アルバム"],
  "field.target_lufs": ["Target loudness (LUFS)", "목표 라우드니스 (LUFS)", "目标响度 (LUFS)", "目標響度 (LUFS)", "目標ラウドネス (LUFS)"],
  "field.true_peak_dbtp": ["True-peak ceiling (dBTP)", "트루 피크 상한 (dBTP)", "真峰值上限 (dBTP)", "真實峰值上限 (dBTP)", "トゥルーピーク上限 (dBTP)"],
  "field.highpass_hz": ["High-pass (Hz, 0 = off)", "하이패스 (Hz, 0 = 끔)", "高通 (Hz，0 = 关)", "高通 (Hz，0 = 關)", "ハイパス (Hz、0 = オフ)"],
  "field.tilt_db": ["Tilt (dB, + brighter)", "틸트 (dB, + 밝게)", "倾斜均衡 (dB，+ 更明亮)", "傾斜等化 (dB，+ 更明亮)", "チルト (dB、+ で明るく)"],
  "field.mono_below_hz": ["Bass mono below (Hz, 0 = off)", "저역 모노 기준 (Hz, 0 = 끔)", "低频单声道上限 (Hz，0 = 关)", "低頻單聲道上限 (Hz，0 = 關)", "低域モノラル上限 (Hz、0 = オフ)"],
  "field.comp_threshold_db": ["Threshold (dB)", "스레숄드 (dB)", "阈值 (dB)", "閾值 (dB)", "スレッショルド (dB)"],
  "field.comp_ratio": ["Ratio (1 = off)", "레이쇼 (1 = 끔)", "压缩比 (1 = 关)", "壓縮比 (1 = 關)", "レシオ (1 = オフ)"],
  "field.comp_attack_ms": ["Attack (ms)", "어택 (ms)", "启动时间 (ms)", "啟動時間 (ms)", "アタック (ms)"],
  "field.comp_release_ms": ["Release (ms)", "릴리스 (ms)", "释放时间 (ms)", "釋放時間 (ms)", "リリース (ms)"],
  "field.limiter_lookahead_ms": ["Look-ahead (ms)", "룩어헤드 (ms)", "预读时间 (ms)", "預讀時間 (ms)", "ルックアヘッド (ms)"],
  "field.limiter_release_ms": ["Release (ms)", "릴리스 (ms)", "释放时间 (ms)", "釋放時間 (ms)", "リリース (ms)"],
  "field.fade_in_secs": ["Fade in (s)", "페이드 인 (초)", "淡入 (秒)", "淡入 (秒)", "フェードイン (秒)"],
  "field.fade_out_secs": ["Fade out (s)", "페이드 아웃 (초)", "淡出 (秒)", "淡出 (秒)", "フェードアウト (秒)"],
  "field.gap_secs": ["Gap in the continuous file (s)", "연속 파일의 곡 간격 (초)", "连续文件中的间隔 (秒)", "連續檔案中的間隔 (秒)", "連続ファイルの曲間 (秒)"],
  "field.match_tolerance_lu": ["Match tolerance (LU)", "편차 허용치 (LU)", "响度偏差容限 (LU)", "響度偏差容許值 (LU)", "音量差の許容値 (LU)"],

  "output.title": ["Output", "출력", "输出", "輸出", "出力"],
  "output.format": ["Format", "포맷", "格式", "格式", "フォーマット"],
  "output.bitDepth": ["Bit depth", "비트 심도", "位深度", "位元深度", "ビット深度"],
  "output.sampleRate": ["Sample rate", "샘플레이트", "采样率", "取樣率", "サンプルレート"],
  "output.keepRate": ["keep original", "원본 유지", "保持原样", "維持原樣", "元のまま"],
  "output.dither": ["Dither", "디더", "抖动 (Dither)", "抖動 (Dither)", "ディザー"],
  "output.keepMetadata": ["Keep cover art and metadata", "커버 이미지와 메타데이터 유지", "保留封面和元数据", "保留封面和中繼資料", "カバーアートとメタデータを保持"],
  "output.keepMetadataNote": [
    "Only MP3 sources have metadata to keep.",
    "MP3 원본일 때만 유지할 메타데이터가 있습니다.",
    "仅 MP3 源文件有可保留的元数据。",
    "僅 MP3 來源檔案有可保留的中繼資料。",
    "保持できるメタデータは MP3 の音源にのみあります。"
  ],
  "output.concat": ["One continuous album file", "앨범 전체를 한 파일로도 저장", "另存为一个连续的专辑文件", "另存為一個連續的專輯檔案", "アルバム全体の連続ファイルも作成"],
  "output.dryRun": ["Dry run (measure only)", "시험 실행 (측정만)", "试运行（仅测量）", "試執行（僅測量）", "試し実行（測定のみ）"],
  "output.useDefault": ["Use default folder", "기본 폴더 사용", "使用默认文件夹", "使用預設資料夾", "既定のフォルダを使用"],
  "output.pick": ["Output folder…", "출력 폴더…", "输出文件夹…", "輸出資料夾…", "出力フォルダ…"],
  "output.saved": ["Saved in {dir}", "저장 위치: {dir}", "已保存到 {dir}", "已儲存至 {dir}", "保存先: {dir}"],
  "output.planned": ["Output: {dir}", "출력: {dir}", "输出：{dir}", "輸出：{dir}", "出力: {dir}"],
  "output.default": ["mastered/ next to the input", "입력 위치의 mastered/", "输入位置的 mastered/", "輸入位置的 mastered/", "入力と同じ場所の mastered/"],

  "run.master": ["Master", "마스터링", "母带处理", "母帶處理", "マスタリング"],
  "run.masterMany": ["Master {n} tracks", "{n}곡 마스터링", "母带处理 {n} 首", "母帶處理 {n} 首", "{n} 曲をマスタリング"],
  "run.again": ["Master again", "다시 마스터링", "重新母带处理", "重新母帶處理", "再マスタリング"],
  "run.running": ["Mastering…", "마스터링 중…", "正在母带处理…", "正在母帶處理…", "マスタリング中…"],
  "run.progress": ["Mastering progress", "마스터링 진행률", "母带处理进度", "母帶處理進度", "マスタリングの進行状況"],
  "status.starting": ["Starting…", "시작하는 중…", "正在开始…", "正在開始…", "開始しています…"],
  "status.track": ["Mastering {index} of {total}", "마스터링 중 {index}/{total}", "正在母带处理 {index}/{total}", "正在母帶處理 {index}/{total}", "マスタリング中 {index}/{total}"],
  "status.ready": ["Ready", "준비됨", "就绪", "就緒", "準備完了"],
  "status.untouched": ["Originals are never changed", "원본은 바꾸지 않습니다", "绝不会更改原始文件", "絕不會更改原始檔案", "元のファイルは変更されません"],
  "status.stale": ["Settings changed since this run", "이 결과 이후 설정이 바뀌었습니다", "此次处理后设置已更改", "此次處理後設定已變更", "この結果の後に設定が変更されました"],
  "status.dryRun": ["Dry run, nothing was written", "시험 실행이라 파일을 쓰지 않았습니다", "试运行，未写入任何文件", "試執行，未寫入任何檔案", "試し実行のため何も書き込んでいません"],
  "status.deviation": [
    "Max deviation {value} LU (tolerance {tolerance})",
    "최대 편차 {value} LU (허용치 {tolerance})",
    "最大偏差 {value} LU（容限 {tolerance}）",
    "最大偏差 {value} LU（容許值 {tolerance}）",
    "最大差 {value} LU（許容値 {tolerance}）"
  ],
  "status.concat": ["Continuous: {file}", "연속 파일: {file}", "连续文件：{file}", "連續檔案：{file}", "連続ファイル: {file}"],
  "report.copy": ["Copy JSON report", "JSON 리포트 복사", "复制 JSON 报告", "複製 JSON 報告", "JSON レポートをコピー"],
  "report.copied": ["Copied", "복사했습니다", "已复制", "已複製", "コピーしました"],

  "error.missing_path": ["{0} does not exist", "{0} 파일이나 폴더가 없습니다", "{0} 不存在", "{0} 不存在", "{0} が見つかりません"],
  "error.no_audio": ["No audio files in {0}", "{0} 폴더에 음원 파일이 없습니다", "{0} 中没有音频文件", "{0} 中沒有音訊檔案", "{0} に音声ファイルがありません"],
  "error.same_folder": [
    "The output folder must differ from the input folder (originals are never overwritten)",
    "출력 폴더는 입력 폴더와 달라야 합니다 (원본은 덮어쓰지 않습니다)",
    "输出文件夹不能与输入文件夹相同（绝不会覆盖原始文件）",
    "輸出資料夾不能與輸入資料夾相同（絕不會覆寫原始檔案）",
    "出力フォルダは入力フォルダと別にしてください（元のファイルは上書きしません）"
  ],
  "error.output_exists": [
    "{0} already exists; choose another output folder",
    "{0} 파일이 이미 있습니다. 다른 출력 폴더를 고르세요",
    "{0} 已存在，请选择其他输出文件夹",
    "{0} 已存在，請選擇其他輸出資料夾",
    "{0} は既に存在します。別の出力フォルダを選んでください"
  ],
  "error.silent": [
    "The input is silent; the target loudness cannot be reached",
    "음원이 무음이라 목표 라우드니스에 맞출 수 없습니다",
    "输入音频为静音，无法达到目标响度",
    "輸入音訊為靜音，無法達到目標響度",
    "音源が無音のため、目標ラウドネスに到達できません"
  ],
  "error.mixed_formats": [
    "Tracks with different sample rates or channels cannot be joined into one file",
    "샘플레이트나 채널 수가 다른 트랙은 한 파일로 이을 수 없습니다",
    "采样率或声道数不同的曲目无法合并为一个文件",
    "取樣率或聲道數不同的曲目無法合併為一個檔案",
    "サンプルレートやチャンネル数が異なるトラックは 1 つのファイルにつなげられません"
  ],
  "error.io": ["File error: {0}", "파일 오류: {0}", "文件错误：{0}", "檔案錯誤：{0}", "ファイルエラー: {0}"],
  "error.decode": ["The audio could not be read: {0}", "음원을 읽지 못했습니다: {0}", "无法读取音频：{0}", "無法讀取音訊：{0}", "音声を読み込めませんでした: {0}"],
  "error.encode": ["The output could not be written: {0}", "출력 파일을 쓰지 못했습니다: {0}", "无法写入输出文件：{0}", "無法寫入輸出檔案：{0}", "出力を書き込めませんでした: {0}"],
  "error.other": ["Something went wrong: {0}", "문제가 생겼습니다: {0}", "出现问题：{0}", "發生問題：{0}", "問題が発生しました: {0}"],

  "note.target_capped": [
    "target {0} -> {1} LUFS: reaching {0} would need ~{2} dB limiting (PLR {3} dB); capped at {4} dB to protect transients",
    "목표 {0} → {1} LUFS: {0}에 맞추려면 약 {2} dB의 리미팅이 필요합니다 (PLR {3} dB). 트랜지언트를 지키려고 {4} dB로 제한했습니다",
    "目标 {0} → {1} LUFS：达到 {0} 需要约 {2} dB 的限制（PLR {3} dB）；为保护瞬态，上限设为 {4} dB",
    "目標 {0} → {1} LUFS：達到 {0} 需要約 {2} dB 的限制（PLR {3} dB）；為保護暫態，上限設為 {4} dB",
    "目標 {0} → {1} LUFS: {0} にするには約 {2} dB のリミッティングが必要です（PLR {3} dB）。トランジェントを守るため {4} dB までに抑えました"
  ],
  "note.target_for_goal": [
    "target {0} LUFS for goal; needs only ~{1} dB limiting",
    "선택한 목표에 맞춘 {0} LUFS: 리미팅이 약 {1} dB만 필요합니다",
    "按所选目标设为 {0} LUFS：仅需约 {1} dB 的限制",
    "依所選目標設為 {0} LUFS：僅需約 {1} dB 的限制",
    "選んだ目標に合わせて {0} LUFS: 必要なリミッティングは約 {1} dB だけです"
  ],
  "note.true_peak_ceiling": [
    "true-peak ceiling {0} dBTP: safe margin for lossy codec conversion on streaming platforms",
    "트루 피크 상한 {0} dBTP: 스트리밍 플랫폼의 손실 압축 변환에 대비한 안전 여유입니다",
    "真峰值上限 {0} dBTP：为流媒体平台的有损编码转换留出安全余量",
    "真實峰值上限 {0} dBTP：為串流平台的失真壓縮轉檔保留安全餘裕",
    "トゥルーピーク上限 {0} dBTP: 配信サービスでの非可逆圧縮に備えた余裕です"
  ],
  "note.highpass_off": [
    "high-pass off: negligible sub-30Hz energy ({0} dB)",
    "하이패스 끔: 30 Hz 아래 에너지가 거의 없습니다 ({0} dB)",
    "高通关闭：30 Hz 以下的能量可以忽略（{0} dB）",
    "高通關閉：30 Hz 以下的能量可以忽略（{0} dB）",
    "ハイパスはオフ: 30 Hz 未満のエネルギーはごくわずかです（{0} dB）"
  ],
  "note.highpass": [
    "high-pass {0} Hz: sub-30Hz energy {1} dB relative to total",
    "하이패스 {0} Hz: 30 Hz 아래 에너지가 전체 대비 {1} dB입니다",
    "高通 {0} Hz：30 Hz 以下的能量相对总能量为 {1} dB",
    "高通 {0} Hz：30 Hz 以下的能量相對總能量為 {1} dB",
    "ハイパス {0} Hz: 30 Hz 未満のエネルギーは全体に対して {1} dB です"
  ],
  "note.bass_mono_off": [
    "bass-mono off: low end already near mono (side {0} dB)",
    "저역 모노 끔: 저역이 이미 모노에 가깝습니다 (사이드 {0} dB)",
    "低频单声道关闭：低频已接近单声道（侧信号 {0} dB）",
    "低頻單聲道關閉：低頻已接近單聲道（側訊號 {0} dB）",
    "低域モノラルはオフ: 低域はすでにほぼモノラルです（サイド {0} dB）"
  ],
  "note.bass_mono": [
    "bass-mono below {0} Hz: low-band side energy {1} dB",
    "{0} Hz 아래 저역 모노: 저역의 사이드 에너지가 {1} dB입니다",
    "{0} Hz 以下转为单声道：低频侧信号能量为 {1} dB",
    "{0} Hz 以下轉為單聲道：低頻側訊號能量為 {1} dB",
    "{0} Hz 未満をモノラル化: 低域のサイド成分は {1} dB です"
  ],
  "note.compressor_wide": [
    "compressor 2.0:1 @ {0} dB: wide dynamics (PLR {1} dB, LRA {2} LU)",
    "컴프레서 2.0:1, {0} dB: 다이내믹이 넓습니다 (PLR {1} dB, LRA {2} LU)",
    "压缩器 2.0:1，{0} dB：动态范围较大（PLR {1} dB，LRA {2} LU）",
    "壓縮器 2.0:1，{0} dB：動態範圍較大（PLR {1} dB，LRA {2} LU）",
    "コンプレッサー 2.0:1、{0} dB: ダイナミクスが広めです（PLR {1} dB、LRA {2} LU）"
  ],
  "note.compressor_moderate": [
    "compressor 1.5:1 @ {0} dB: moderate dynamics (PLR {1} dB)",
    "컴프레서 1.5:1, {0} dB: 다이내믹이 보통입니다 (PLR {1} dB)",
    "压缩器 1.5:1，{0} dB：动态范围适中（PLR {1} dB）",
    "壓縮器 1.5:1，{0} dB：動態範圍適中（PLR {1} dB）",
    "コンプレッサー 1.5:1、{0} dB: ダイナミクスは中程度です（PLR {1} dB）"
  ],
  "note.compressor_off": [
    "compressor off: already dense (PLR {0} dB)",
    "컴프레서 끔: 이미 밀도가 높습니다 (PLR {0} dB)",
    "压缩器关闭：声音已经足够密实（PLR {0} dB）",
    "壓縮器關閉：聲音已經足夠密實（PLR {0} dB）",
    "コンプレッサーはオフ: すでに密度の高い音です（PLR {0} dB）"
  ],
  "note.tilt_dark": [
    "tilt +1.0 dB: dark balance (high/mid {0} dB)",
    "틸트 +1.0 dB: 음색이 어둡습니다 (고역/중역 {0} dB)",
    "倾斜均衡 +1.0 dB：音色偏暗（高频/中频 {0} dB）",
    "傾斜等化 +1.0 dB：音色偏暗（高頻/中頻 {0} dB）",
    "チルト +1.0 dB: 暗めの音色です（高域/中域 {0} dB）"
  ],
  "note.tilt_bright": [
    "tilt -1.0 dB: bright balance (high/mid {0} dB)",
    "틸트 -1.0 dB: 음색이 밝습니다 (고역/중역 {0} dB)",
    "倾斜均衡 -1.0 dB：音色偏亮（高频/中频 {0} dB）",
    "傾斜等化 -1.0 dB：音色偏亮（高頻/中頻 {0} dB）",
    "チルト -1.0 dB: 明るめの音色です（高域/中域 {0} dB）"
  ],
  "note.tilt_balanced": [
    "tilt 0: balanced (high/mid {0} dB)",
    "틸트 0: 음색의 균형이 맞습니다 (고역/중역 {0} dB)",
    "倾斜均衡 0：音色均衡（高频/中频 {0} dB）",
    "傾斜等化 0：音色均衡（高頻/中頻 {0} dB）",
    "チルト 0: 音色のバランスは良好です（高域/中域 {0} dB）"
  ],
  "note.album_target": [
    "album target {0} LUFS = most conservative per-track target (goal {1}); deviation across tracks is then removed by loudness matching",
    "앨범 목표 {0} LUFS: 트랙별 목표 중 가장 보수적인 값입니다 (선택한 목표 {1}). 트랙 간 편차는 라우드니스 매칭으로 없앱니다",
    "专辑目标 {0} LUFS：取各曲目目标中最保守的值（所选目标 {1}）；曲目间的偏差由响度匹配消除",
    "專輯目標 {0} LUFS：取各曲目目標中最保守的值（所選目標 {1}）；曲目間的偏差由響度匹配消除",
    "アルバムの目標 {0} LUFS: 曲ごとの目標のうち最も控えめな値です（選んだ目標 {1}）。曲間の差はラウドネスを揃えて解消します"
  ],
  "note.album_spread": [
    "source loudness spread {0} LU ({1}..{2}); will be matched",
    "원본의 라우드니스 차이가 {0} LU입니다 ({1} ~ {2}). 같은 수준으로 맞춥니다",
    "原始响度相差 {0} LU（{1} ~ {2}）；将进行匹配",
    "原始響度相差 {0} LU（{1} ~ {2}）；將進行匹配",
    "元の音源のラウドネス差は {0} LU です（{1} ~ {2}）。同じレベルに揃えます"
  ],
  "note.album_shared": [
    "high-pass / bass-mono / compression use the strictest per-track need; tilt kept 0 so album tone is not altered per track",
    "하이패스, 저역 모노, 컴프레서는 트랙별 필요치 중 가장 강한 값을 씁니다. 앨범의 음색이 트랙마다 달라지지 않도록 틸트는 0으로 둡니다",
    "高通、低频单声道和压缩采用各曲目中最严格的需求；倾斜均衡保持 0，以免逐曲改变专辑音色",
    "高通、低頻單聲道和壓縮採用各曲目中最嚴格的需求；傾斜等化維持 0，以免逐曲改變專輯音色",
    "ハイパス、低域モノラル、コンプレッサーは曲ごとに必要な値のうち最も強いものを使います。アルバムの音色が曲ごとに変わらないよう、チルトは 0 のままです"
  ],
  "note.clipped": [
    "{0} clipped runs (>=3 samples at full scale): source is already distorted; re-export with headroom",
    "클리핑 구간 {0}개 (풀 스케일 샘플이 3개 이상 연속): 원본이 이미 왜곡되어 있습니다. 헤드룸을 두고 다시 내보내세요",
    "{0} 处削波（连续 3 个以上满刻度采样）：原始音频已经失真；请留出余量后重新导出",
    "{0} 處削波（連續 3 個以上滿刻度取樣）：原始音訊已經失真；請保留餘裕後重新匯出",
    "クリップが {0} か所あります（フルスケールのサンプルが 3 つ以上連続）: 元の音源がすでに歪んでいます。ヘッドルームを確保して書き出し直してください"
  ],
  "note.dc_offset": [
    "DC offset {0}: high-pass will remove it",
    "DC 오프셋 {0}: 하이패스가 제거합니다",
    "直流偏移 {0}：高通会将其去除",
    "直流偏移 {0}：高通會將其去除",
    "DC オフセット {0}: ハイパスで除去されます"
  ],
  "note.out_of_phase": [
    "L/R correlation {0} < 0: phase problems, will collapse in mono",
    "L/R 상관도 {0} < 0: 위상 문제가 있어 모노에서 소리가 상쇄됩니다",
    "左右声道相关度 {0} < 0：存在相位问题，单声道播放时会相互抵消",
    "左右聲道相關度 {0} < 0：存在相位問題，單聲道播放時會互相抵消",
    "L/R 相関 {0} < 0: 位相に問題があり、モノラルでは音が打ち消されます"
  ],
  "note.very_wide": [
    "L/R correlation {0}: very wide, check mono compatibility",
    "L/R 상관도 {0}: 스테레오가 매우 넓습니다. 모노 호환성을 확인하세요",
    "左右声道相关度 {0}：声场非常宽，请检查单声道兼容性",
    "左右聲道相關度 {0}：聲場非常寬，請檢查單聲道相容性",
    "L/R 相関 {0}: ステレオ幅が非常に広いため、モノラル互換性を確認してください"
  ],
  "note.unmeasurable": [
    "silent or too short to measure loudness",
    "무음이거나 너무 짧아 라우드니스를 측정할 수 없습니다",
    "静音或过短，无法测量响度",
    "靜音或過短，無法測量響度",
    "無音か短すぎるため、ラウドネスを測定できません"
  ],
  "note.low_sample_rate": [
    "sample rate {0} Hz is below 44.1 kHz",
    "샘플레이트가 {0} Hz로 44.1 kHz보다 낮습니다",
    "采样率 {0} Hz 低于 44.1 kHz",
    "取樣率 {0} Hz 低於 44.1 kHz",
    "サンプルレート {0} Hz は 44.1 kHz を下回っています"
  ],
  "note.leading_silence": ["{0}s leading silence", "앞부분 무음 {0}초", "开头有 {0} 秒静音", "開頭有 {0} 秒靜音", "冒頭に {0} 秒の無音があります"],
  "note.trailing_silence": ["{0}s trailing silence", "끝부분 무음 {0}초", "结尾有 {0} 秒静音", "結尾有 {0} 秒靜音", "末尾に {0} 秒の無音があります"]
};
