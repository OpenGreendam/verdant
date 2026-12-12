#!/usr/bin/env python3
"""Render a real CLI/worker VEL comparison with an already admitted voice.

Uses only Python's standard library. The output directory must be new; all
projects, requests, results, job receipts and WAVs remain there for review.
Checks timing and deterministic neutral output, with an optional dry vowel
matrix for pitch, energy and spectral brightness. No listening score is inferred.
"""

import argparse
import array
import copy
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import wave
import zipfile


def vowel_metrics(samples, hz):
    # Retain the central 70%. Locate a full period, then refine over several
    # periods to reduce the effect of noise and time-varying harmonic gains.
    trim = round(len(samples) * 0.15)
    x = samples[trim:-trim]
    power = sum(v * v for v in x)
    assert power > len(x), 'silent vowel'
    brightness = sum((a - b) ** 2 for a, b in zip(x, x[1:])) / power

    def correlation(lag):
        a, b = x[:-lag], x[lag:]
        return sum(u * v for u, v in zip(a, b)) / math.sqrt(
            sum(u * u for u in a) * sum(v * v for v in b))

    period = 48000 / hz
    # Measure periodicity between adjacent cycles. The long lag used for
    # sub-sample frequency estimation spans half the vowel, so its correlation
    # also measures changes in timbre between the attack and the release.
    confidence, lag = max((correlation(k), k) for k in
                          range(round(period * 0.85), round(period * 1.16)))
    cycles = max(1, len(x) // (2 * lag))
    radius = max(3, round(period * 0.2))
    peak = max(range(lag * cycles - radius, lag * cycles + radius + 1), key=correlation)
    left, center, right = (correlation(peak + d) for d in (-1, 0, 1))
    offset = (right - left) / (2 * (2 * center - left - right))
    measured = 48000 * cycles / (peak + offset)
    return dict(hz=measured, cents=1200 * math.log2(measured / hz), correlation=confidence,
                refinement_correlation=center, refinement_cycles=cycles,
                rms_db=10 * math.log10(power / len(x) / 32768 ** 2),
                brightness_db=10 * math.log10(brightness))


def assert_physical_cache(workspace):
    files = sorted((workspace / "cache").glob("*/native.npz"))
    assert files, f"no verified phrase artifacts in {workspace}"
    for path in files:
        with zipfile.ZipFile(path) as archive:
            names = set(archive.namelist())
            assert "pcm_score_origin_seconds_v1.npy" in names, path
            assert "pcm_score_rest_intervals_v1.npy" in names, path


def pitch_matrix(request, template, worker, output, physical_clock=False):
    # Independent neutral /a/ notes with no PIT, DYN, vibrato or effects.
    # Compare each with a matched integral-hop note from the same voice.
    cases = [(midi, ms) for midi in (57, 69, 78)
             for ms in (162.162, 126.486, 81.081, 43.135, 50.919)]
    results = []
    for bpm in (125, 185):
        project = copy.deepcopy(template)
        ppq = project['ppq']
        project['tempo_map'][0]['micro_bpm'] = bpm * 1000000
        project['render_preferences']['phoneme_timing'] = {'method': 'vowel-anchor-v1'}
        notes = []
        for index, (midi, ms) in enumerate(cases):
            duration = round(ms / 5) * 5 if bpm == 125 else ms
            notes.append(dict(id=f'pitch-{index}', start_tick=(index + 1) * ppq,
                              duration_tick=round(duration * bpm * ppq / 60000),
                              midi_note=midi, lyric='a', pronunciation=dict(
                                  pinyin='a1', source='manual', consonant_velocity=64)))
        project['tracks'][0]['notes'] = notes
        path = output / f'pitch-{bpm}.verp'
        wav = path.with_suffix('.wav')
        request(f'new-{bpm}', 'project.new', dict(output=str(path), project=project))
        plan = request(f'plan-{bpm}', 'render.plan', dict(path=str(path), **worker))
        phrases = [p for track in plan['plans'] for p in track['phrases']]
        assert not any(track['blocked'] for track in plan['plans'])
        assert {n for p in phrases for n in p['note_ids']} == {n['id'] for n in notes}
        assert all(p['route'] == 'verdant-voice' and p['score']['phoneme_timing'] for p in phrases)
        rendered = request(f'render-{bpm}', 'render', dict(path=str(path), output=str(wav),
            workspace=str(output / f'jobs-{bpm}'), encoding='Pcm16', sample_rate=48000,
            channels=1, effects=False, seed=42, **worker))
        if physical_clock:
            assert_physical_cache(output / f'jobs-{bpm}')
        with wave.open(str(wav), 'rb') as audio:
            assert (audio.getsampwidth(), audio.getnchannels(), audio.getframerate()) == (2, 1, 48000)
            pcm = array.array('h', audio.readframes(audio.getnframes()))
        if sys.byteorder != 'little':
            pcm.byteswap()
        frames_per_tick = 48000 * 60 / (ppq * bpm)
        rows = []
        for note in notes:
            start = rendered['score_zero_frame'] + round(note['start_tick'] * frames_per_tick)
            length = round(note['duration_tick'] * frames_per_tick)
            hz = 440 * 2 ** ((note['midi_note'] - 69) / 12)
            row = vowel_metrics(pcm[start:start + length], hz)
            rows.append(dict(target=hz, frames=length, **row))
        results.append(rows)
    (output / 'pitch.json').write_text(json.dumps(results, indent=2), encoding='utf-8')
    for ref, row in zip(*results):
        print('dry vowel', json.dumps(row), 'grid reference', json.dumps(ref), flush=True)
    for ref, row in zip(*results):
        assert ref['correlation'] > 0.5 and abs(ref['cents']) < 5, ref
        assert row['correlation'] > 0.5 and abs(row['cents']) < 5, row
        assert abs(row['rms_db'] - ref['rms_db']) < 6, (ref, row)
        assert abs(row['brightness_db'] - ref['brightness_db']) < 6, (ref, row)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--pitch-matrix', action='store_true')
    parser.add_argument('--physical-clock', action='store_true', help='require negotiated physical PCM in every verified cache artifact')
    for name in ("cli", "worker", "voice-registry", "onnxruntime-library", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    cli = args.cli.resolve()
    worker = {
        "worker": str(args.worker.resolve()),
        "voice_registry": str(args.voice_registry.resolve()),
        "onnxruntime_library": str(args.onnxruntime_library.resolve()),
        "timeout_seconds": 120,
    }
    env = os.environ.copy()
    env.update(VERDANT_STATE_DIR=str(output / "state"),
               VERDANT_USER_DATA_DIR=str(output / "data"),
               VERDANT_CACHE_DIR=str(output / "cache"))

    def request(name, op, params):
        message = {"protocol": "verdant-cli/1", "request_id": name,
                   "op": op, "params": params}
        (output / f"{name}.request.json").write_text(
            json.dumps(message, ensure_ascii=False, indent=2), encoding="utf-8")
        process = subprocess.run([str(cli), "request", "--json"],
                                 input=json.dumps(message), text=True,
                                 capture_output=True, env=env, timeout=150)
        (output / f"{name}.response.json").write_text(process.stdout, encoding="utf-8")
        (output / f"{name}.stderr.txt").write_text(process.stderr, encoding="utf-8")
        response = json.loads(process.stdout)
        if process.returncode or not response.get("ok"):
            raise RuntimeError(f"{name}: {response}")
        return response["result"]

    admitted = request("voice", "voice.verify", worker)
    if args.physical_clock:
        assert admitted["capabilities"]["physical_score_clock"] == "score-clock-v1", admitted
    base = output / "base.verp"
    request("new-base", "project.new", {"output": str(base)})
    template = request("inspect-base", "project.inspect", {"path": str(base)})["project"]
    if args.pitch_matrix:
        pitch_matrix(request, template, worker, output, args.physical_clock)
    samples, rows = {}, []
    for scenario, start_tick in (("regular", 1920), ("opening", 0), ("overlap", 24)):
        scenario_rows = []
        for label, velocity in (("none", None), ("32", 32), ("64", 64), ("96", 96)):
            name = f"{scenario}-{label}"
            project = copy.deepcopy(template)
            note = {"id": "vel-note-1", "start_tick": start_tick, "duration_tick": 960,
                    "midi_note": 60, "lyric": "sa", "pronunciation": {
                        "pinyin": "sa1", "source": "manual"}}
            if velocity is not None:
                note["pronunciation"]["consonant_velocity"] = velocity
            project["tracks"][0]["notes"] = [note]
            if scenario == "overlap":
                project["tracks"][0]["notes"].insert(0, {
                    "id": "previous-vowel", "start_tick": 0, "duration_tick": 24,
                    "midi_note": 67, "lyric": "a", "pronunciation": {"pinyin": "a1", "source": "manual"}})
            expected_start, expected_end = start_tick / 1920, (start_tick + 960) / 1920
            path = output / f"vel-{name}.verp"
            request(f"new-{name}", "project.new", {"output": str(path), "project": project})
            plan = request(f"plan-{name}", "render.plan", {"path": str(path), **worker})
            assert all(not track["blocked"] for track in plan["plans"]), plan["plans"]
            phrases = [phrase for track in plan["plans"] for phrase in track["phrases"]]
            assert len(phrases) == (2 if scenario == "overlap" else 1), phrases
            phrase = next(phrase for phrase in phrases if "vel-note-1" in phrase["note_ids"])
            segments = phrase["score"]["segments"]
            assert len(segments) == 2, segments
            timing = phrase["score"]["phoneme_timing"]["notes"][0]
            vowel_start = phrase["start_seconds"] + segments[0]["duration_seconds"]
            note_start = phrase["start_seconds"] + timing["note_onset_seconds"]
            note_end = phrase["start_seconds"] + timing["note_end_seconds"]
            assert timing.get("nucleus_delay_seconds", 0) == 0
            assert abs(vowel_start - expected_start) < 1e-10
            assert abs(note_start - expected_start) < 1e-10 and abs(note_end - expected_end) < 1e-10
            assert phrase["start_tick"] == start_tick and phrase["end_tick"] == start_tick + 960
            if scenario != "regular":
                assert phrase["start_seconds"] < 0, "the lead must really precede score zero"
            wav = output / f"vel-{name}.wav"
            workspace = output / f"jobs-{name}"  # Every variant is a fresh synthesis.
            rendered = request(f"render-{name}", "render", {
                "path": str(path), "output": str(wav), "workspace": str(workspace),
                "encoding": "Pcm16", "sample_rate": 48000, "channels": 1,
                "effects": False, "seed": 42, **worker,
            })
            verified = request(f"verify-{name}", "job.verify", {
                "workspace": str(workspace), "job_id": rendered["job_id"],
            })
            assert verified["artifacts_verified"], verified
            if args.physical_clock:
                assert_physical_cache(workspace)
            with wave.open(str(wav), "rb") as audio:
                assert (audio.getsampwidth(), audio.getnchannels(), audio.getframerate()) == (2, 1, 48000)
                frames = audio.getnframes()
                pcm = audio.readframes(frames)
            values = array.array("h", pcm)
            if sys.byteorder != "little":
                values.byteswap()
            origin = rendered["score_zero_frame"]
            assert origin == max(0, -round(min(p["start_seconds"] for p in phrases) * 48000))
            assert frames == round(expected_end * 48000) + origin and any(values)
            samples[name] = pcm
            row = {"scenario": scenario, "velocity": velocity,
                   "consonant_seconds": segments[0]["duration_seconds"],
                   "vowel_seconds": segments[1]["duration_seconds"],
                   "phrase_start_seconds": phrase["start_seconds"],
                   "planned_vowel_onset_seconds": vowel_start,
                   "note_start_seconds": note_start, "note_end_seconds": note_end,
                   "output_frames": frames, "sample_rate": 48000,
                   "score_zero_frame": origin, "vowel_file_frame": origin + round(expected_start * 48000),
                   "peak_pcm16": max(abs(value) for value in values),
                   "rms_pcm16": math.sqrt(sum(value * value for value in values) / frames),
                   "wav_sha256": hashlib.sha256(wav.read_bytes()).hexdigest(),
                   "pcm_sha256": hashlib.sha256(pcm).hexdigest(), "artifacts_verified": True}
            rows.append(row)
            scenario_rows.append(row)
            print(json.dumps(row, ensure_ascii=False), flush=True)
            if scenario == "opening" and velocity == 64:
                selected = output / "opening-64-selection.wav"
                selection = request("render-selection", "render", {
                    "path": str(path), "output": str(selected), "workspace": str(workspace),
                    "encoding": "Pcm16", "sample_rate": 48000, "channels": 1,
                    "effects": False, "seed": 42, "start_tick": 0, "end_tick": 960, **worker,
                })
                assert selection["score_zero_frame"] == 0
                with wave.open(str(selected), "rb") as audio:
                    assert audio.getnframes() == 24000
                    assert audio.readframes(24000) == pcm[origin * 2:], "selection shifted the vowel"
                if args.physical_clock:
                    full44 = output / "opening-64-44100.wav"
                    selection44 = output / "opening-64-44100-selection.wav"
                    params44 = {"path": str(path), "workspace": str(workspace),
                                "encoding": "Pcm16", "sample_rate": 44100, "channels": 1,
                                "effects": False, "seed": 42, **worker}
                    result44 = request("render-44100", "render", {**params44, "output": str(full44)})
                    origin44 = result44["score_zero_frame"]
                    assert origin44 == max(0, -round(min(p["start_seconds"] for p in phrases) * 44100))
                    selected44 = request("render-selection-44100", "render", {**params44,
                        "output": str(selection44), "start_tick": 0, "end_tick": 960})
                    assert selected44["score_zero_frame"] == 0
                    with wave.open(str(full44), "rb") as audio:
                        assert audio.getframerate() == 44100 and audio.getnframes() == origin44 + 22050
                        data44 = audio.readframes(audio.getnframes())
                    with wave.open(str(selection44), "rb") as audio:
                        assert audio.getframerate() == 44100 and audio.getnframes() == 22050
                        assert audio.readframes(22050) == data44[origin44 * 2:], "44.1 kHz selection shifted the vowel"
                    assert_physical_cache(workspace)
        assert scenario_rows[1]["consonant_seconds"] > scenario_rows[2]["consonant_seconds"] > scenario_rows[3]["consonant_seconds"]
        assert samples[f"{scenario}-none"] == samples[f"{scenario}-64"], "neutral VEL changed PCM"
        assert samples[f"{scenario}-32"] != samples[f"{scenario}-64"]
        assert samples[f"{scenario}-96"] != samples[f"{scenario}-64"]
    comparison = output / "VEL_32_64_96.wav"
    with wave.open(str(comparison), "wb") as audio:
        audio.setnchannels(1)
        audio.setsampwidth(2)
        audio.setframerate(48000)
        for label in ("32", "64", "96"):
            audio.writeframes(samples[f"regular-{label}"] + bytes(24000 * 2))
    summary = {"schema": "verdant-velocity-audio-probe/1", "seed": 42,
               "voice_catalog": admitted["capabilities"]["voices"],
               "neutral_pcm_identical": True, "all_variants_fresh_render": True,
               "physical_clock_verified": args.physical_clock,
               "selection_44100_verified": args.physical_clock,
               "comparisons": rows, "scenarios": ["regular", "opening", "overlap"],
               "selection_matches_full_after_preroll": True, "comparison_order": [32, 64, 96],
               "comparison_interval_seconds": 2,
               "scope": "CLI to real worker and ONNX audio; no perceptual-quality acceptance"}
    (output / "summary.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"PASS: {output / 'summary.json'}", flush=True)


if __name__ == "__main__":
    main()
