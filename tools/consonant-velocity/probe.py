#!/usr/bin/env python3
"""Render a real CLI/worker VEL comparison with an already admitted voice.

Uses only Python's standard library. The output directory must be new; all
projects, requests, results, job receipts and WAVs remain there for review.
This checks timing and deterministic neutral output, not perceptual quality.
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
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
    base = output / "base.verp"
    request("new-base", "project.new", {"output": str(base)})
    template = request("inspect-base", "project.inspect", {"path": str(base)})["project"]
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
               "comparisons": rows, "scenarios": ["regular", "opening", "overlap"],
               "selection_matches_full_after_preroll": True, "comparison_order": [32, 64, 96],
               "comparison_interval_seconds": 2,
               "scope": "CLI to real worker and ONNX audio; no perceptual-quality acceptance"}
    (output / "summary.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"PASS: {output / 'summary.json'}", flush=True)


if __name__ == "__main__":
    main()
