# Singing vowel body allocation audit — 2026-12-12

## Accepted change

The rc.9 change reserves a usable interior singing body when the original five-state duration allocation spends most of a short vowel on its surrounding observations. It builds on PR #50 at `e14c4ccfd14f47f95317df82b5b4658f6e6a3c03`.

The existing semantic candidate set and minimum temporal-delta-LSF ranking still select the sustain state. For a source phone with `N` frames, the selected state receives at least `min(ceil(N / 2), N - 4)` frames. Frames are transferred only when that floor is not already met. Each other state retains at least one frame. Donors are shortened in order of the smallest exact Gaussian removal cost, `(mean - count + 0.5) / variance`; arbitrary precision rational comparisons preserve deterministic ties.

The same reserve is applied on both sides of the model-duration reference. There is no new short/long switch. Long-note surplus still uses the existing sustain allocation. Already adequate sources remain unchanged. The total source-phone budget, every selected statistical record, and all five states are preserved. `model` mode, consonants, and unresolved phone identities retain their previous allocation.

This is a declared singing duration reconstruction. Five statistical states are not certified onset/nucleus/coda alignments, and the one-half reserve is not a claim that all phones have the same phonetics. The `plan_voice_score` description of the legacy allocation should be read as preserving the legacy planning path and model-mode allocator; singing-mode state durations now include this explicit reserve.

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
verdant-synthesis: 119 passed, 0 failed, 4 ignored
verdant-worker:     17 passed, 0 failed, 0 ignored
cargo build --locked --offline -p verdant-worker
success
```

The four ignored tests are existing explicit local-source-bank fixtures; they are not counted as passed. Separate real-voice worker experiments above use the verified canonical package.

The new tests include an exhaustive independent oracle for the bounded donor objective, exact frame conservation and positive five-state counts, continuity around the model-duration reference, unchanged adequate short/long sources, and model/consonant/unknown-identity bypasses. Existing continuation, native-reference, pitch, and output tests also pass.

Across 12 before/after worker requests, sample count, decoder `f0_hz`, `voiced`, `active`, native phone IDs, language IDs, frame ownership, and semantic arrays are exactly equal. Final-binary smoke renders of the connected and isolated short-vowel cases reproduce every NPZ array from the matrix-tested implementation, including raw PCM.

The tested final worker SHA-256 is `5200217e380492c46cc45bb42c3f3e8d9f3189fdbf7cd0d372bc958e07fb615f`. This identifies the local validation build, not future platform release binaries.

Existing cache identity already covers the change: worker `build.rs` records synthesis source hashes; capabilities includes those records and the worker executable hash; backend `render_digest` includes these capability file identities. An old PCM cache therefore cannot survive this changed duration implementation merely because the package version remains `0.1.0`. No additional cache-version mechanism was introduced.

This audit records objective timing and raw-energy evidence. It does not claim subjective listening approval, phonetic boundary ground truth, or universal constant-amplitude vowels. Full project render and release-platform CI remain separate acceptance steps.
