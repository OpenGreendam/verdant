# rc.9 打包准备检查点（云端恢复后从这里继续）

本文件是本机（VM100）在 owner 2026-12-12「开发只能云端」指令生效前保存的检查点。
本机只做过只读调研（gh 下载 rc.7/rc.8 归档并解压对比摘要、读取两个 rc8 配方分支的文件），
没有任何本地构建或测试；配方文件本身尚未写入，GitHub Actions 验证尚未执行。

## 一、结论摘要

- **rc.9 应只有 Linux x86_64 与 Windows x86_64 的 with-voice 包，不建 macOS 包。**
  依据：`gh release view v0.1.0-rc.8` 的资产清单只有
  `verdant-0.1.0-linux-x86_64-with-voice.{tar.gz,sha256}` 与
  `verdant-0.1.0-windows-x86_64-with-voice.{zip,sha256}`；rc.5–rc.8 全部如此，
  rc.4 与更早同样只有这两个平台（rc.2/rc.3 另有无 voice 的同名包）。
  仓库的正式 CI 矩阵里虽存在 macos-15 / macos-aarch64 的 runner 定义，但 rc8 的
  Windows 配方分支（`ci/rc8-windows-native-20261128`）与 Linux 配方分支
  （`ci/rc8-linux-final-eQnLN8lw`）都只覆盖这两个目标，main 的 frontend.yml
  macOS job 也只做构建不产出 with-voice 归档。
- **main（861801f6）与 rc.8（03cded3597a46a0bb626e948b4639fccd8c094d9）之间
  有一处配方不兼容：`verdant-launcher` 已不存在。** 提交 `ce8df1f`
  （slim(wave2)）删除了 `frontend/crates/verdant-launcher/`，main 的
  `verdant-release` crate 的 `PROGRAMS` 现为 7 个：
  `verdant, verdant-gui, verdant-worker, verdant-plughost, verdant-cli, verdant-voice, verdant-release`。
  rc.8 配方的 `run.json` / `package.ps1` / `offline.ps1` / `build-and-smoke.sh`
  都还按 8 个程序（含 `verdant-launcher`）断言，**必须降到 7 个**（见第三节）。
  这是配方与当前 main 的唯一结构性差异；声库、ORT、策略字段全部未变。

## 二、已完成的只读调研证据

### 2.1 配方来源（全部已读取）

- Linux：分支 `ci/rc8-linux-final-eQnLN8lw`
  - `.github/workflows/rc8-linux-native.yml`
  - `ci-rc6-linux/{package.sh, build-and-smoke.sh, run.json, singing.verp, source.sha, source.tree, verify-voice-networkless.py, verify-waveform.py}`
- Windows：分支 `ci/rc8-windows-native-20261128`
  - 改过的 `.github/workflows/frontend.yml`
  - `ci-rc6/{package.ps1, offline.ps1, check-desktop-cache.py, check-wave.py, native-menu-windows.ps1, windows-singing.verp, approved.json}`

Linux 是 push 触发（`paths: [ci-rc6-linux/source.sha]`）+ source.sha 固定二次 checkout；
Windows 是 `workflow_dispatch`（inputs: commit / tree / epoch）触发，没有二次 driver 路径触发。

### 2.2 rc.8 归档摘要（本机 sha256sum 实测）

| 资产 | sha256 |
| --- | --- |
| `verdant-0.1.0-linux-x86_64-with-voice.tar.gz` | `d1cd944d6bd7556a9ccc6b208e496ad234045bd14bf2989213a81f1668c88623` |
| `verdant-0.1.0-windows-x86_64-with-voice.zip` | `1e5572fe3fcfd4a6d050b38dfdce4fc4596e8f322988b7b5eb2dbf02e757ef1c` |

### 2.3 rc.7 → rc.8 复用输入完全一致（决定哪些字段可以不动）

- `bundled-voice/` 11 个成员 `diff -r` 无差异（含 bank.safetensors、四个 onnx、授权/许可文件）。
- `BUNDLE-POLICY.json` sha256 = `0e94c67260a22a56ff2f38d41abadb60767ea8dccc81ad7737319b5b54bc9a15`（rc7/rc8 同）。
- `lib/libonnxruntime.so.1.23.2` = `718c3fb0785d5ea06061b92c32ce4ad35be1bd4c71ae6192efe06f1ab21f0f8a`；ORT LICENSE/ThirdPartyNotices = `2f07c727…48922c` / `e9e90971…c3b4cc`。
- Windows wheel 固定 `902c756d8b633ce0dedd889b7c08459433fbcf35e9c38d1c03ddc020f0648c6e`（ONNX Runtime 1.23.2 win_amd64）。
- 两个平台的声库清单、skills（128 个 + manifest，`bfe8f79a…13f81b`）也一致。

**因此 rc.9 的 `run.json` / `approved.json` 中 policy、bank、ORT、wheel、fixture、
`files` 映射、`linux_wav_sha256`（`f5a591e4…3b0970`）等字段保持不变，
只有「上一版归档摘要」和「程序清单计数/名单」需要改。**
渲染基线 wav：Linux `linux_wav_sha256 = f5a591e46c3f7716fc121aebbea8e33c1f06065c74ca85d61d9eefa00c3b0970`；
Windows `offline.ps1` 硬编码 `052824eae685bdb9107b80df7838b0dd907e099220cb0db371b3306f677e702b`
（rc.8 用它验证通过；继续沿用，云端续作时先与 `ci/rc7-windows-native-20261126` 的
`offline.ps1` 对比确认该值自 rc.7 起未变即可）。

## 三、rc.9 配方的精确改动清单

基准：main `861801f6`。三元组：

- `source.sha` = `861801f6e50b1a1fb89e7e9501465f6e1e992a20`
- `source.tree` = `02711c74b58e918905b7eb9dbbc06981d371f330`
- epoch = `1796932779`

分支名沿用任务要求：`ci/rc9-packaging-prep`（从 main 建）。

### 3.1 Linux（`.github/workflows/rc9-linux-native.yml` + `ci-rc6-linux/`）

1. 工作流文件从 rc8 版本改名/复制：name 改 `Linux native RC9 package`，
   `push.branches` 改 `[ci/rc9-packaging-prep]`（或沿用 rc8 分支名结构的新名，如
   `ci/rc9-linux-<随机后缀>`），`paths` 仍为 `[ci-rc6-linux/source.sha]`。
2. `gh release download v0.1.0-rc.7` **改为 `v0.1.0-rc.8`**（pattern 不变
   `verdant-0.1.0-linux-x86_64-with-voice.tar.gz`）。
3. `run.json`：
   - `prior_archive_sha256` = `d1cd944d6bd7556a9ccc6b208e496ad234045bd14bf2989213a81f1668c88623`
   - `programs` 删除 `"verdant-launcher"`（7 项，其余顺序不变）
   - 其余字段原样保留。
4. `source.sha` = 861801f6…，`source.tree` = 02711c74…。
5. `build-and-smoke.sh`：
   - cargo build 的 `-p` 列表去掉 `-p verdant-launcher`；
   - Python receipt 里 `assert len(receipt['binaries']) == 8` 改为 `== 7`（`==` 后的集合断言会自动跟随 run.json，只改数字 8→7）。
6. artifact 名从 `rc8-linux-…` 改为 `rc9-linux-…`；diagnostics 同名改。
7. 镜像 tag `verdant-rc8-dev` → `verdant-rc9-dev`（仅命名，不影响缓存 key 的 hashFiles 部分）。

`package.sh` 无需改动（它全部从 `run.json`/`/previous` 读，`/previous/share/verdant/backend`/
`skills` 等复用路径在 rc.8 归档中仍存在，已实测目录结构）。

注意：Linux workflow 用 `actions/cache/restore`（只 restore 不 save），缓存 key 为
`hashFiles('source/frontend/Cargo.lock','source/frontend/Dockerfile')`，无需改动。

### 3.2 Windows（`.github/workflows/frontend.yml` + `ci-rc6/`）

1. 工作流：name 改 `Windows native RC9 package`，run-name 改 `RC9 Windows …`；
   `workflow_dispatch` inputs 三个字段的 description 不变，值由触发命令给出（见第五节）。
2. `gh release download v0.1.0-rc.7` **改为 `v0.1.0-rc.8`**（pattern
   `*windows-x86_64-with-voice.zip` 不变）；下载目录变量名 `rc7` → `rc8`，或保留变量名只改命令
   （最小改动：保留 `$env:RUNNER_TEMP/rc7` 变量名与 `$previous` 变量名，仅改 release tag）。
3. `approved.json`：键 `rc7_sha256` 的值改为
   `1e5572fe3fcfd4a6d050b38dfdce4fc4596e8f322988b7b5eb2dbf02e757ef1c`；
   同时把 `package.ps1` 里 `$pins.rc7_sha256` 的引用与消息改为 `rc8_sha256`
   （若追求最小 diff 也可保留键名只改值，但键名语义应跟随）。
4. `package.ps1`：
   - 程序 `foreach` 列表去掉 `'verdant-launcher'`（8→7）；
   - `Json-Receipt 'windows-build.json'` 不变（Hashes 表自动跟随）；
   - 其余无需改动（`--require-package --require-voice`、policy 绑定不变）。
5. `offline.ps1`：
   - `if ($manifest.programs.Count -ne 8 -or $programs.Count -ne 8)` 两个 8 → 7；
   - `$identity=@{version='0.1.0'}` 不变；`$pin`、`$pins.fixture` 不变；
   - 内嵌 wav sha256 `052824ea…702b` 不变（见 2.3）。
6. `frontend.yml` 的 GUI 步骤会从 `extracted/verdant-0.1.0-windows-x86_64/bin/verdant-gui.exe`
   取文件：Windows 目标下 gui 仍在 `bin/`（target.rs 的 `program_path` 只在非 Windows/mac 时才把
   gui/plughost 放 `libexec/verdant`），路径不变。
7. artifact 名 `windows-rc8-native` → `windows-rc9-native`。
8. `native-menu-windows.ps1` / `check-wave.py` / `check-desktop-cache.py` 无需改动。

### 3.3 与冻结提交的重新绑定

main 冻结后唯一要改的是「三元组」：Linux 改 `ci-rc6-linux/source.sha`（+`source.tree`）后 push
配方分支即触发；Windows 用 `gh workflow run` 传 `-f commit= -f tree= -f epoch=`。
`run.json`/`approved.json` 里与源码无关的字段都不用再动。

## 四、未完成的工作（阻塞）

1. 上述第三节的配方文件**尚未写入**（owner 2026-12-12 指令：停止本机写代码/测试）。
2. **GitHub Actions 验证未跑**：需要在云端（或继续在本机仅用 gh 触发远端 runner）执行
   - Linux：push 配方分支（含改好的 `ci-rc6-linux/source.sha`）触发 workflow，
     或 `gh workflow run rc9-linux-native.yml --ref ci/rc9-packaging-prep`；
     记录 run URL、artifact `rc9-linux-<sha>-<attempt>`、`evidence/linux-result.json` 中
     `status=verified`、baseline wav 匹配 `f5a591e4…`。
   - Windows：`gh workflow run frontend.yml --ref <配方分支> -f commit=861801f6… -f tree=02711c74… -f epoch=1796932779`；
     记录 run URL、artifact `windows-rc9-native`、离线防火墙验证与 `offline.ps1` 基线匹配。
3. 本机 main `861801f6` 上已有 `frontend` / `dsh-plugin` 两个 CI job 成功
   （run 48634670144 / 48634670143，headSha=861801f6），可作为 main 侧 CI 健康证据，
   但它们不是 with-voice 打包验证。
4. 阻塞原因：owner 指令要求开发只在 Crater 云端执行，Crater devbox 不可达。

## 五、main 冻结后的命令清单（供 owner 直接执行）

```sh
# 0) 冻结后取得三元组（在冻结提交上）
git fetch origin && git rev-parse origin/main          # -> COMMIT
git rev-parse 'origin/main^{tree}'                     # -> TREE
git show -s --format=%ct origin/main                   # -> EPOCH

# 1) Linux：把三元组写进配方分支并推送即触发（push 到 ci-rc6-linux/source.sha 的 paths 触发）
git checkout ci/rc9-packaging-prep
echo <COMMIT> > ci-rc6-linux/source.sha
echo <TREE>   > ci-rc6-linux/source.tree
git commit -am "rc9 linux: pin frozen main" && git push origin ci/rc9-packaging-prep
gh run watch --repo OpenGreendam/verdant            # 或 gh run list 找到该 run
gh run download <run-id> --repo OpenGreendam/verdant --name 'rc9-linux-<COMMIT短>-*' --dir rc9-evidence

# 2) Windows：workflow_dispatch 触发
gh workflow run frontend.yml --repo OpenGreendam/verdant --ref ci/rc9-packaging-prep \
  -f commit=<COMMIT> -f tree=<TREE> -f epoch=<EPOCH>
gh run list --repo OpenGreendam/verdant --workflow=frontend.yml --limit 1
gh run download <run-id> --repo OpenGreendam/verdant --name windows-rc9-native --dir rc9-windows-evidence
```

产物名与下载方式：

- Linux 归档仍在 workflow 内构建并通过 check，**release 资产由 release owner 另行发布**；
  本配方只上传 `evidence/` artifact（`rc9-linux-<sha>-<attempt>`，含 `linux-result.json`、
  `dist/verdant-0.1.0-linux-x86_64.tar.gz` 与 `.sha256`）。
  包内 `sha256sum -c` 已在 workflow 内做（`build-and-smoke.sh` 的 `(cd "$out/dist" && sha256sum -c …)`）。
- Windows 归档在 workflow 内经 `package`/`check`/`offline.ps1`/GUI 下拉四道验证，
  artifact 名 `windows-rc9-native`，内含 `windows-result.json`、`dist/*.zip|sha256`、
  GUI 截图与防火墙证据。
- 发布 release 本身不在本任务范围。