# VEL 与严格元音对拍：2026-12-12 验证记录

## 结论与基线

基线为 `861801f6e50b1a1fb89e7e9501465f6e1e992a20`（OpenGreendam/verdant main）。基线已有 BRE/BRI/CLE/GEN/OPE/GWL 的 `vocaloid-controls-v1` 输出处理；VEL 没有合成时长通路，VSQX/VPR 的 note velocity 还和 MIDI 键盘力度共用保存字段。

本次实现独立的 `pronunciation.consonant_velocity`，先改变首音节字头辅音的合成长度，再物化音素时序。元音拍点是硬约束，不能用 `nucleus_delay_seconds` 解决前导不足。新计划中有核音符的该值恒为零。

参数方向参考 [Yamaha VOCALOID7 Reference Manual，第39、49页](https://rsc-net.vocaloid.com/assets/pdf_files/cc/VOCALOID7_Reference_Manual_ENG.pdf)。`2^((64-VEL)/64)` 是 Verdant 自己的工程策略，没有宣称复刻原厂曲线。

## 完成的路径

- 领域模型、校验、序列化、journal、撤销/重做和歌词重写保留 VEL。真实 MIDI force 仍独立。
- 后端只缩放首字头，不向本音符元音交换预算。手工音素比例优先；元音起始、无可调首字头及延音不制造新字头。
- 首元音固定在原谱拍点；歌首使用负时间预滚，相邻串行时序无法保留元音下限时分成重叠请求，保留延音链。超出真实请求上限时仍阻塞。
- 旧工程中有效的显式 VEL 自动启用同一锚定合同，包含改回64、改用手工时长的情况。
- 播放、完整导出和选区导出共享实际 PCM 校正。原生5 ms声学帧通过已验证 time map 校正到输出采样位置；已对齐区间直接复制。
- 完整导出保留负前缀并报告 `score_zero_frame`。实时预滚固定谱面时钟，在既有轨道与主总线处理；count-in与字头右对齐。前缀刚结束时暂停再恢复不重复辅音。
- 音素预算编辑表保留应用VEL前的手工预算；F0显示使用与实际校正音频相同的 authored 时钟。
- VSQX3/4、VPR导入导出映射独立VEL；旧来源qualified metadata仍可往返。其他格式丢失VEL时给出loss报告。

## 源码测试

Rust `1.98.1`，Linux x86_64 云端构建，使用锁定依赖。

```sh
VERDANT_VOICE_BANK_SHA256=e2415c3917dd102861ce8043b0c0daf497b18a0903f7255f314baf72cb73bbc1 \
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 \
cargo test --locked -p verdant-domain -p verdant-backend -p verdant-exchange \
  -p verdant-audio -p verdant-service -p verdant-app -p verdant-cli --no-fail-fast
```

结果：**1035 passed / 0 failed / 2 ignored**，74个测试目标结果。两项ignored为既有真实外部插件宿主测试，分别需要 `verdant-plughost` 或额外CLAP乐器fixture。本轮没有把它们算作通过。新CLI和worker正常构建成功。

新增/更新的回归包括首字头、英文辅音簇、假名多音节、极短音符、手工比例、词典默认、无字头no-op、64回调、跨格式隔离、GUI真实控件事务、暂停边界、DYN、44.1/48 kHz PCM marker及显示viewport。旧测试中允许元音延迟的期望按新合同更新；最低时长、预算、原谱边界和无效输入拒绝仍保留。

## 真实声库与PCM

使用官方 [v0.1.0-rc.8 Linux with-voice包](https://github.com/OpenGreendam/verdant/releases/tag/v0.1.0-rc.8)，通过正常安装流程与编译期bank pin准入，manifest显示 `verdant-voice` / `0.1.0`。未修改声库政策或训练权重。

| 项目 | SHA-256 |
| --- | --- |
| 下载归档 | `d1cd944d6bd7556a9ccc6b208e496ad234045bd14bf2989213a81f1668c88623` |
| Bank | `e2415c3917dd102861ce8043b0c0daf497b18a0903f7255f314baf72cb73bbc1` |
| Manifest | `de58a73fe3c1747c525078468751713f19e5875c2813b1654624bd3936aaf240` |
| ONNX Runtime 1.23.2 | `718c3fb0785d5ea06061b92c32ce4ad35be1bd4c71ae6192efe06f1ab21f0f8a` |
| 本轮CLI | `3e031568f0f655c2fef1cc1a6123b225333a8496008c23f19d717d4a14723e40` |
| 本轮worker | `b9f87ced5ab03486cfde6932cce017ea88458359e6fbeb65eb56ef882ef409f8` |

通过正式CLI执行12次独立缓存的真实合成：普通音符、歌首、密集相邻音符，每组unset/32/64/96。再执行一次歌首选区导出。48 kHz、单声道PCM16、seed42，全部产物的job校验通过。

普通场景为 `sa1`，C4、120 BPM，音符1.0–1.5 s：

| VEL | 计划辅音(ms) | 计划元音(ms) | 元音映射后文件帧 | WAV总帧数 |
| --- | ---: | ---: | ---: | ---: |
| 32 | 155.563492 | 500.000000 | 48000 | 72000 |
| 64 | 110.000000 | 500.000000 | 48000 | 72000 |
| 96 | 77.781746 | 500.000000 | 48000 | 72000 |

表中的元音分界来自已物化计划与已验证time map，不以声学识别或主观试听猜测。实际PCM marker测试单独验证目标采样边界。首次非中性真实probe曾产生71973帧，暴露了只改计划而未校正声学帧的缺陷；修复后同一VEL32输出72000帧。

三个场景中unset与64的PCM均逐样本相同；32/96均改变了实际PCM。歌首VEL32输出31467帧，其中 `score_zero_frame=7467`，元音依然从谱面0开始；完整WAV包含拍前辅音。歌首64的选区输出逐样本等于完整输出去掉5280帧预滚后的24000帧。

密集场景前一元音只有12.5 ms，后字头跨过前一音符；两者分别物化为可重叠请求，后元音仍在0.0125 s，音符末端仍在0.5125 s。

### 产物指纹

| 场景 | VEL | WAV SHA-256 |
| --- | --- | --- |
| `regular` | unset | `dbbb4891b8ad304ac4da40c1047c2be82e16f6fe100e435905506422f0647c5e` |
| `regular` | 32 | `2aec67e49521c6a55a81350e0893b45d3da0cc73f427396acd7aa220a190cacd` |
| `regular` | 64 | `dbbb4891b8ad304ac4da40c1047c2be82e16f6fe100e435905506422f0647c5e` |
| `regular` | 96 | `b53858e3039405f7040f5e861a83f8b06088813147ee3d5b203bfc9d1126f20f` |
| `opening` | unset | `a72285f26f0c67312508ece7716017a23146882b9a49305dff1bc88b9e8d09fa` |
| `opening` | 32 | `912c52caf83b57af2f73735d0ed198c3aaaaaf93239689a2137c96789e99c4da` |
| `opening` | 64 | `a72285f26f0c67312508ece7716017a23146882b9a49305dff1bc88b9e8d09fa` |
| `opening` | 96 | `8d46272a3313374462be7bdae7d6d2ed55bd110f4019323748877cd6ac0c0ac3` |
| `overlap` | unset | `315de1096e4fa397be30fe921ae7f9e6caedec3fb003f0e242e3bc783e5d5b8e` |
| `overlap` | 32 | `27fe584ab955616734f3783a31e8ba6f92f0d06eb2b730fc567771a791e50c39` |
| `overlap` | 64 | `315de1096e4fa397be30fe921ae7f9e6caedec3fb003f0e242e3bc783e5d5b8e` |
| `overlap` | 96 | `3767c04d74e2faed46aeeadba68fcfd0e3df6dcdc5f560bfff00ab4801f68c25` |

## 重现与限制

运行 [真实音频探针](../../../../tools/consonant-velocity/README.md)，其输出保留请求、响应、工程、WAV、job校验及 `summary.json`。试听拼接按VEL32、64、96排列，每两秒一组。

本次通过的是参数通路、时序、实际PCM及工程状态验证；没有进行主观音质评分。极短音符重叠区的自然度仍需试听评估。当前引擎的声库、跨语言映射及音素最短帧限制没有因此获得新的音质保证。严格对拍会改变此前元音落拍延后或声学取整有偏差的旧工程边界音频，不承诺与旧错误输出逐样本一致。
