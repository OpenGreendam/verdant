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


## Research-driven revision: source/filter clocks rather than waveform warping

The long-term reference is the model already shipped, not an imported general
time stretcher. Compare the independent F0, spectral envelope and aperiodicity
streams in WORLD (Morise et al., 2016, DOI:10.1587/transinf.2015EDP7457);
STRAIGHT (Kawahara 2006, DOI:10.1250/ast.27.349); explicit sine-source and
filter networks in NSF (Wang et al., 2020, DOI:10.1109/TASLP.2019.2956145);
independent frequency/amplitude envelopes, Nyquist handling and carried phase
in DDSP (Engel et al., ICLR 2020, https://github.com/magenta/ddsp/blob/main/ddsp/core.py);
and periodic/aperiodic source separation in PeriodNet
(Hono et al., 2021, DOI:10.1109/ACCESS.2021.3118033). Sinsy (2021,
DOI:10.1109/TASLP.2021.3104165) and NNSVS (Yamamoto et al., arXiv:2210.15987)
separate score timing, phoneme duration, acoustics and vocoding. SiFi-GAN
(Yoneyama and Toda, 2026, DOI:10.1587/transinf.2025EDP7142) is a possible
future learned-filter baseline, not a requirement to retrain this voice.

Our native-reference controller already produces absolute-frequency spectral
controls (129 harmonic-filter logits, 65 noise log gains, amplitude and
16 semantic features) separately from the decoder target F0. Preserve that
separation: the native reference is not a pitch-correction knob. An authored
control track is now parsed once by the SAME sampler used by the acoustic
planner and evaluated at physical sample centers. No second interpolation
of its 5 ms acoustic-center samples. Voiced/UV remains an explicit gate; UV
does not mean silence. For this experimental path the already-conditioned
native frame voicing is still an upper bound; a voiced island lost at the
controller grid cannot be restored merely by changing excitation.

Both oscillators now use one phase integral: the 16 kHz increment is the sum
of three 48 kHz increments. Float32 rounding residual is carried across
samples, and both graph phase outputs remain verified. This avoids separate
resampling/integration drift; it does not prove matching filter group delay.

Independent local ONNX excitation-only ablation on the retained real /a/
controls (no learned weights changed): a 3 ms excursion and multiple bends
yielded old draft oscillator-track max/RMS error 139.895/14.655 cents, compared
with 0.000102/0.000026 cents for directly sampled physical F0 in the Python
reference; phase difference at corresponding 16/48 kHz boundaries decreased
from 0.003534 cycles to about 1.6e-9 cycles. These are INPUT-clock metrics,
not waveform pitch measurements. Both actual waveforms were generated;
global RMS differed by only 0.009 dB. On the aligned steady /a/ control the
original draft's real waveform residual was about -167 dBFS (150 dB SNR).
This narrow ablation does not cover multilingual articulation or prove
perceptual equivalence.

The previous Rust CI passed two deterministic tests and the ignored real
canonical graph regression (https://github.com/OpenGreendam/verdant/actions/runs/48959740997).
New tests cover sub-hop authored PIT/UV, shared long-run phase, and actual
PCM pitch on two plateaus of a control curve. The backend wire track is
piecewise linear in Hz; this is not yet analytic note/PIT evaluation.
No source, formant, amplitude or timing compensation is applied to the user's
PIT. The normal worker is still unchanged.

### Production design constraints

- Keep the 200 Hz learned controller lattice; the sample-domain phase clock
  and exact activity/UV ownership are independent. Do not interpolate
  categorical phone/state flags, do not restart phases at same-phone
  continuation slices. Derive continuous controls across genuine
  same-source voiced spans rather than inventing new note-level envelopes.
- Audit the current graph's actual 16 kHz reconstruction and high-band
  group delay, Nyquist behavior and voiced gate at short islands. Compare
  log-spectral-envelope distance and high-band periodic/noise energy as well
  as F0. A silence mask is not evidence of correct transient articulation.
- For a future native voice ABI, export explicit physical excitation/phase,
  activity and spectral inputs from the graph producer. The present pinned
  graph derivation is an experiment, not a generic ONNX rewriter or the
  eventual package contract. No arbitrary ONNX graph is admitted.
- Production integration needs a versioned PCM clock and cache contract:
  raw acoustic trace map stays diagnostic; already score-clock PCM must not
  go through the old retimer. Convert sample rate globally (not per phone)
  and enforce score boundary/sample-count semantics after conversion,
  including preroll and selection identity. Preserve DYN once.
- Validation gate: real graph identity/null test; steady pitch/transition
  matrices across duration and F0 including 2000 Hz; UV/rest/short
  consonants; continuation/long vibrato; high-band spectral consistency;
  44.1/48 kHz export identity; full-song waveform and human listening.
  Do not promote from Draft on oscillator metrics alone.


## Default integration

Current GUI/CLI negotiate score-clock-v1 automatically with an admitted
canonical decoder. The worker advertises this only for the exact pinned
graph, and the backend sends the absolute score-clock origin as part of the
render payload (and therefore cache identity). Old clients without that
capability continue to request acoustic-clock PCM. C0 is unchanged.
The acoustic F0 map remains in native.npz; independent PCM origin and rest
interval fields declare that the WAV is already score-clock materialized.
Artifact/cache admission verifies its actual length and rests. The service
does not perform per-phone resampling on these WAVs; only ordinary sample
rate conversion is permitted, followed by exact endpoint/rest accounting.
Expression and transient DSP use mapped variable-duration control cells.
DYN keeps its original owner and executes once. No user PIT is modified.
The ONNX graph is still the existing digest-pinned in-memory derivation.
This change is not a claim that high register voice quality is solved.
