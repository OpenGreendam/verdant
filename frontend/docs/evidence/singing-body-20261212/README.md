# Singing vowel body allocation audit — 2026-12-12

## Accepted change

The rc.9 change reserves a usable interior singing body when the original five-state duration allocation spends most of a short vowel on its surrounding observations. It builds on PR #50 at `e14c4ccfd14f47f95317df82b5b4658f6e6a3c03`.

The existing semantic candidate set and minimum temporal-delta-LSF ranking still select the sustain state. The additional reserve first requires that state's original static log-gain scalar to be at least the five-state mean weighted by the original model-reference counts. This relative qualification uses the fixed model reference, independently of the requested note length. If it fails, the previous allocation is retained; no replacement winner is selected and the existing long-note surplus rule is not changed.

For a qualified source phone with `N` frames, the selected state receives at least `min(ceil(N / 2), N - 4)` frames. Frames are transferred only when that floor is not already met. Each other state retains at least one frame. Donors are shortened in order of the smallest exact Gaussian removal cost, `(mean - count + 0.5) / variance`; arbitrary precision rational comparisons preserve deterministic ties. The reference-weighted gain mean and qualification are also calculated with exact rational arithmetic before conversion to a finite report value, avoiding overflow in intermediate `count * gain` products.

The same qualification and reserve are applied on both sides of the model-duration reference. There is no new short/long switch or absolute dB threshold. Long-note surplus still uses the existing sustain allocation, including when the added reserve is not qualified. Already adequate sources remain unchanged. The total source-phone budget, every selected statistical record, and all five states are preserved. `model` mode, consonants, and unresolved phone identities retain their previous allocation.

This is a declared singing duration reconstruction. Five statistical states are not certified onset/nucleus/coda alignments, and the one-half reserve is not a claim that all phones have the same phonetics. The `plan_voice_score` description of the legacy allocation should be read as preserving the legacy planning path and model-mode allocator; singing-mode state durations now include this explicit reserve.

The gain qualification is a relative source-scalar proxy, not a PCM energy guarantee, a voicing test, or a claim that the weighted gain sum can never decrease. In the reviewed 469 physical-source observations, it rejects 15 of 354 otherwise proposed transfers. All 60 controlled matrix targets retain qualification. Some qualified transfers still have a lower weighted source-gain sum; actual decoded audio remains necessary for validation.

No controller graph, decoder graph, native-reference strategy, source admission, global gain, or output amplitude envelope changed. A proposed extra open-vowel terminal-state cap was tested and **not adopted**.

## Source and measurement conditions

The real-voice experiments used the existing canonical voice package and unchanged graphs:

| Artifact | SHA-256 |
| --- | --- |
| Package manifest | `de58a73fe3c1747c525078468751713f19e5875c2813b1654624bd3936aaf240` |
| Native bank | `e2415c3917dd102861ce8043b0c0daf497b18a0903f7255f314baf72cb73bbc1` |
| Context controller | `fdc875f178a323a00949d12f7be4b045e31fe8b2aeef66a13589c6e53f8598b7` |
| Local controller | `08342dcb3d0dd53fb5e07fa3ad00d6a395bc00cbf1101d893fa9b125490b7ae6` |
| 48 kHz decoder | `8b6b7c584d1d2b0cd8550e38e3d303c24614e9a60f3689aea9320ad671f38412` |

Before/after requests used the same score, seed `10008`, phone/context identities, and authored pitch. They had no authored expression, DYN, effects, or track gain. Measurements used raw 48 kHz decoder samples **before** music headroom. Each acoustic frame is 5 ms.

The matrix covers `iang`, `uo`, `a`, `i`, and nasal-final `ang`, at MIDI 52, 60, and 72, with 80, 160, 320, and 1000 ms target budgets: 60 targets. Each target follows an 80 ms `e4` context, followed by a 100 ms gap except at the end. Step pitch keeps the controlled target pitch fixed. Real-phrase comparisons additionally retain their complete compiled context, and explicit continuations are measured as one physical source phone.

The energy diagnostic uses 20 ms RMS windows at 5 ms hops. “Core spread” below means the P95–P05 dB range over the middle 20–80% of the physical source phone. “Strong coverage” is the fraction of windows within 12 dB of that vowel's P90 window level. These diagnostics locate missing bodies and early decay; they are not naturalness or intelligibility scores. Normal attacks, diphthong motion, nasal endings, and releases need not have constant amplitude.

## Findings and limits

### Connected short `iang`

A 160 ms connected `iang` previously received `[11, 7, 4, 7, 3]` frames: only 20 ms in the selected steady candidate. The reserve produces `[8, 4, 16, 3, 1]`, retaining the 160 ms total and all five observations. Raw vowel RMS improved from −30.11 to −21.47 dBFS and strong coverage from 41.4% to 51.7%. The healthy isolated counterpart `[5, 3, 18, 4, 2]` and its PCM were unchanged.

This is a body-duration improvement, not a complete stability cure: the connected example still has a weak opening, and its middle-region spread increases from 31.92 to 39.31 dB when the recovered body becomes louder. In a revised connected project phrase, the longer 250 ms `iang` changes `[3, 16, 15, 9, 7]` to `[1, 14, 25, 8, 2]`; strong coverage improves 68.1% to 76.6%, while core spread is essentially unchanged (9.70 to 9.76 dB).

### Controlled matrix

| Target and budget | Core-spread change across three pitches | Other observation |
| --- | --- | --- |
| `iang`, 320 ms | −18.26 to −15.65 dB | Strong coverage increases; raw RMS is 0.58–0.89 dB lower, so this is not a loudness boost. |
| `a`, 320 ms | −26.31 to −24.31 dB | Strong coverage increases by 19.7 percentage points. |
| `uo`, 160 ms | −5.00 to −4.08 dB | Strong coverage increases by 3.45 points. |
| `ang`, 160 ms | −2.55 to −1.35 dB | Raw RMS improves 3.14–3.99 dB, with original nasal-final identity retained. |
| All five targets, 1000 ms | Absolute change below 0.10 dB | All 15 target state allocations are unchanged; small PCM differences can come from the changed preceding context. |

The matrix is not uniformly better on every scalar. At 80 ms, `uo` at the two higher pitches has 1.3–1.4 dB more core spread despite substantially recovered energy. The 320 ms `i` allocation itself is unchanged, but changed preceding-context input raises core spread by 1.11–1.23 dB and lowers RMS by 0.22–0.60 dB. These observations remain visible rather than being hidden by normalization or a pass threshold.

The final qualified implementation reran all 60 matrix targets and the two connected/isolated cases. Every emitted NPZ array, including raw PCM, is exactly equal to the earlier unqualified reserve implementation for these seven requests. The matrix improvements above therefore remain valid for the qualified implementation.

### Quiet steady-state counterexample and qualification

Whole-project inspection also ranked the lowest-energy complete lyrical vowels, rather than relying only on an absolute quiet-window alarm. It found a 125 ms `yi2` source whose least-moving candidate was a quiet entry observation. The unqualified reserve changed `[2, 5, 7, 7, 4]` to `[1, 13, 4, 3, 4]`, spending 65 ms on that observation and leaving only 35 ms across the next two states. Its selected static log-gain scalar is `3.568546`, below the original reference-weighted mean `4.04998495`. All three interior observations have high source voicing probability, so a voicing check alone would not detect this case.

The qualification correctly rejects that added reserve and restores `[2, 5, 7, 7, 4]`, including 70 ms across the next two observations. It does **not** restore the original PCM: the legal reserve changes on the two preceding vowels still change the frozen recurrent controller's context. With the exact same complete phrase payload and seed, raw `yi2` RMS is −26.36 dBFS in PR #50, −33.08 dBFS with the unqualified reserve, and −34.04 dBFS with the qualified reserve. Reporting only the recovered counts would conceal this remaining contextual regression.

An offline recurrent-controller sensitivity check reproduced both original controller traces with zero error. Restoring only the preceding original input conditions largely restored the target's control amplitude; restoring only the target's original latent conditions did not. This identifies a contextual response without establishing a general controller implementation error. No controller or reference clock was changed.

A separate performance diagnostic uses a stressed citation-tone `yi1` reading for this one lead syllable in an emphasized phrase. Its original dictionary sandhi reading remains documented as `yi2`; harmony and other occurrences are separate decisions. With the qualified runtime, the same `[2, 5, 7, 7, 4]` allocation, and exactly equal target F0, voiced/activity masks, phone/language identities, ownership, and semantic arrays, raw vowel RMS becomes −20.54 dBFS. The two 35 ms middle observations change from −38.17/−29.32 to −20.79/−16.52 dBFS. The three adjacent words change by +0.020, +0.284, and −0.032 dB in whole-vowel RMS, with no new missing body. This is explicit project-level singing diction, not a source-wide tone rewrite or an amplitude envelope. Final full-project acceptance is recorded separately from this same-payload diagnostic.

### Project phrasing versus engine allocation

An `e` vowel in “这” lost energy in an older split phrase. Closing its unintended gap to the next syllable in the project changes its selected context and resolves the problem before this engine change: the revised phrase has about 1.25 dB core spread; the reserve leaves its `[8, 39, 9, 8, 1]` counts unchanged. This is a project phrasing repair.

A healthy 645 ms `i` in “丽”, including its continuation, retains `[2, 6, 99, 7, 15]`. Its core spread is 0.95 dB before and 0.92 dB after. The natural 75 ms final observation is retained. Inspecting only the first note slice would have missed that release, so the audit uses the entire source phone.

A sustained phrase-final “吧” requires separate performance treatment. Closing a preceding accidental phrase gap does not fully repair its neutral-tone acoustic realization: a 455 ms source still has 29.53 dB core spread and loses strong energy about 230 ms before the end. The body reserve correctly does not change its already sufficient `[3, 12, 46, 8, 22]` allocation.

For diagnosis, changing only this syllable's tone-selected context from the dictionary neutral `ba5` (encoded `0`) to a stressed singing `ba1`, while keeping its initial/final phones, score, MIDI, PIT, and decoder target F0, reduces core spread to 2.92 dB and moves the last strong energy to about 60 ms before the end. That supports an explicit project-level stressed reading for this particular sustained particle. It does not justify rewriting all neutral-tone syllables.

An experimental open-vowel release cap changed that neutral realization to `[3, 12, 60, 8, 8]` but still left 23.21 dB core spread and an early decay roughly 220 ms before the end. It was removed. A separate local-controller input diagnostic reproduced the original trace exactly; replacing duration/progress alone did not remove the decay, while replacing the tone-selected acoustic latent conditions did. This supports the project-level explanation and provides no basis for a general controller/progress rewrite.

## Regression and identity checks

The final source passed:

```text
cargo test --locked --offline -p verdant-synthesis -p verdant-worker --lib
verdant-synthesis: 122 passed, 0 failed, 4 ignored
verdant-worker:     17 passed, 0 failed, 0 ignored
cargo build --locked --offline -p verdant-cli -p verdant-worker
success
```

The four ignored tests are existing explicit local-source-bank fixtures; they are not counted as passed. Separate real-voice worker experiments above use the verified canonical package.

The new tests include an exhaustive independent oracle for the bounded donor objective, exact frame conservation and positive five-state counts, continuity around the model-duration reference, unchanged adequate short/long sources, and model/consonant/unknown-identity bypasses. Three further regressions cover the real quiet `yi2` counterexample, gain-offset and requested-budget independence (including finite extreme inputs), and preservation of the nasal `ang` body improvement. Existing continuation, native-reference, pitch, and output tests also pass.

Across 12 before/after worker requests, sample count, decoder `f0_hz`, `voiced`, `active`, native phone IDs, language IDs, frame ownership, and semantic arrays are exactly equal. Final-binary smoke renders of the connected and isolated short-vowel cases reproduce every NPZ array from the matrix-tested implementation, including raw PCM.

The tested qualified worker SHA-256 is `b8871eb7effe244be5807ded73f8d7dc8d56b3ad22b0e301cc249b96b2959f04`; matching CLI SHA-256 is `e059289f4a86287a21bcedf630f736c6e392f6eacbc1c84c664febb14611ce8d`. The duration-source SHA-256 is `7a570f1c11dbdf63f517e734217d62ec400ba4eed91241c20f709bd27081eefd`. These identify the local validation build, not future platform release binaries. The build pins both the canonical bank above and bundled policy `0e94c67260a22a56ff2f38d41abadb60767ea8dccc81ad7737319b5b54bc9a15`.

Existing cache identity already covers the change: worker `build.rs` records synthesis source hashes; capabilities includes those records and the worker executable hash; backend `render_digest` includes these capability file identities. An old PCM cache therefore cannot survive this changed duration implementation merely because the package version remains `0.1.0`. No additional cache-version mechanism was introduced.

This audit records objective timing and raw-energy evidence. It does not claim subjective listening approval, phonetic boundary ground truth, or universal constant-amplitude vowels. Full project render and release-platform CI remain separate acceptance steps.
