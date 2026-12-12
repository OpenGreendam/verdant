# Direct physical score-clock decoder (experimental)

This branch is deliberately not a default worker or release change. Main already
contains the short-term excitation F0 derivative compensation. That compensation
still rescales the complete waveform, including its formants and noise spectrum.

The experimental native API is
verdant_synthesis::voice::native_voice::score_clock::render_score.
It runs the existing native planner, native-reference controller and actual
canonical ONNX decoder. The derived decoder is admitted only for the exact
0.1.0 graph digest. Seven input edges are replaced with physical sample-grid
controls; learned weights and spectral/filter graph operations remain unchanged.
The graph is derived in memory, never written over the installed package.

Output is a distinct PhysicalPhrase on the 48 kHz authored clock, not a raw
acoustic-clock artifact. The existing PCM time retimer must NOT consume it.
Source control interpolation is restricted to each mapped interval and active /
voiced ownership. Activity masks restore collapsed gaps; the two oscillator
clocks integrate physical Hz rather than the TimeMap derivative. The spectral
filter lattice stays 200 Hz. The native voicing transition is approximately
2.5 ms; this is not a compensating loudness envelope.

Independent Python proof using the original release's actual worker-predicted
controls and actual pinned decoder: short steady vowels at 220/440/~740 Hz
retain pitch (measured errors below one cent in those cases); the old comparator
is scipy resample_poly of the raw PCM, modeling the original rate-change bug,
not the original Rust sinc implementation. This evidence does not validate the
Rust implementation or guarantee arbitrary pitch curves, consonants, timbre,
or subjective quality.

Remaining integration gates:
- Execute the native Rust real-graph regression with the admitted canonical
  voice and ONNX Runtime 1.23.2. Set VERDANT_SCORE_CLOCK_VOICE and
  VERDANT_SCORE_CLOCK_MANIFEST_SHA256 from the independently reviewed policy;
  run cargo test -p verdant-synthesis real_score_clock_decoder -- --ignored.
- Establish direct authored pitch trajectory evaluation at physical sample
  times, beyond the current interpolation of existing 200 Hz pitch samples.
- Establish acoustic transition/phase and spectral tests across short UV
  consonants, voiced islands, sub-hop events, long melismas and 2000 Hz.
- Add worker/service/CLI opt-in and a distinct cache identity and PCM clock,
  while preserving acoustic trace semantics. DYN must execute exactly once on
  the score clock. For 44.1 kHz use ordinary global sample-rate conversion,
  not segment-duration-dependent rate conversion; align exact absolute boundaries.
- Real full-song validation and quality review before default adoption.
