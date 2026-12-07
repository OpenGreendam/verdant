//! Persisted synthesis choices. Missing settings retain an older project's
//! original sound; the app explicitly selects `native_v10` for new projects.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Canonical option keys for the 7 legacy synthesis and research settings
/// folded into [`SynthesisOptions`].
pub const SYNTHESIS_OPTION_KEYS: [&str; 7] = [
    "synthesis",
    "vocoder_highband",
    "vocal_tract",
    "model_dynamics",
    "phoneme_timing",
    "consonant_dynamics",
    "output_transients",
];

/// Unified extensible synthesis options stored inside [`crate::model::RenderPreferences`].
///
/// Retains typed fields for Wave 1 workspace compatibility and 100% `.verp`
/// JSON round-trip fidelity, while providing uniform key-based access,
/// validation, and `BTreeMap<String, Value>` conversion.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SynthesisOptions {
    /// Explicit sound settings; absence preserves legacy rendering.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synthesis: Option<SynthesisSettings>,
    /// Independent post-vocoder protection. Does not opt a legacy project
    /// into Native synthesis settings or change its implicit vocoder seed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vocoder_highband: Option<VocoderHighbandSettings>,
    /// Independent envelope transform; never changes the authored note pitch
    /// or opts a legacy document into explicit synthesis settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vocal_tract: Option<VocalTractSettings>,
    /// Opt-in vowel dynamics; absence preserves the existing sound and seed policy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_dynamics: Option<ModelDynamicsSettings>,
    /// Optional vowel-onset anchoring; older projects retain their exact timing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phoneme_timing: Option<PhonemeTimingSettings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consonant_dynamics: Option<ConsonantDynamicsSettings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_transients: Option<OutputTransientsSettings>,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

impl SynthesisOptions {
    /// Validate all populated typed synthesis options.
    pub fn validate(&self) -> Result<(), String> {
        for result in [
            self.synthesis.as_ref().map(SynthesisSettings::validate),
            self.vocoder_highband.as_ref().map(VocoderHighbandSettings::validate),
            self.vocal_tract.as_ref().map(VocalTractSettings::validate),
            self.model_dynamics.as_ref().map(ModelDynamicsSettings::validate),
            self.phoneme_timing.as_ref().map(PhonemeTimingSettings::validate),
            self.consonant_dynamics.as_ref().map(ConsonantDynamicsSettings::validate),
            self.output_transients.as_ref().map(OutputTransientsSettings::validate),
        ]
        .into_iter()
        .flatten()
        {
            result?;
        }
        Ok(())
    }

    /// Read any known or extension option by key as JSON.
    pub fn get(&self, key: &str) -> Option<Value> {
        match key {
            "synthesis" => self.synthesis.as_ref().map(|v| serde_json::to_value(v).expect("synthesis serializes")),
            "vocoder_highband" => self.vocoder_highband.as_ref().map(|v| serde_json::to_value(v).expect("vocoder_highband serializes")),
            "vocal_tract" => self.vocal_tract.as_ref().map(|v| serde_json::to_value(v).expect("vocal_tract serializes")),
            "model_dynamics" => self.model_dynamics.as_ref().map(|v| serde_json::to_value(v).expect("model_dynamics serializes")),
            "phoneme_timing" => self.phoneme_timing.as_ref().map(|v| serde_json::to_value(v).expect("phoneme_timing serializes")),
            "consonant_dynamics" => self.consonant_dynamics.as_ref().map(|v| serde_json::to_value(v).expect("consonant_dynamics serializes")),
            "output_transients" => self.output_transients.as_ref().map(|v| serde_json::to_value(v).expect("output_transients serializes")),
            _ => self.unknown.get(key).cloned(),
        }
    }

    /// Set or clear any known or extension option by key, validating typed options.
    pub fn set(&mut self, key: &str, value: Option<Value>) -> Result<(), String> {
        if key.is_empty() || matches!(key, "protocol" | "route" | "native_seed") {
            return Err(format!("invalid synthesis option key {key:?}"));
        }
        fn decode_and_validate<T: for<'de> Deserialize<'de>>(
            value: Option<Value>,
            validate: impl FnOnce(&T) -> Result<(), String>,
        ) -> Result<Option<T>, String> {
            match value {
                None => Ok(None),
                Some(raw) => {
                    let parsed: T = serde_json::from_value(raw).map_err(|e| e.to_string())?;
                    validate(&parsed)?;
                    Ok(Some(parsed))
                }
            }
        }
        match key {
            "synthesis" => self.synthesis = decode_and_validate(value, SynthesisSettings::validate)?,
            "vocoder_highband" => self.vocoder_highband = decode_and_validate(value, VocoderHighbandSettings::validate)?,
            "vocal_tract" => self.vocal_tract = decode_and_validate(value, VocalTractSettings::validate)?,
            "model_dynamics" => self.model_dynamics = decode_and_validate(value, ModelDynamicsSettings::validate)?,
            "phoneme_timing" => self.phoneme_timing = decode_and_validate(value, PhonemeTimingSettings::validate)?,
            "consonant_dynamics" => self.consonant_dynamics = decode_and_validate(value, ConsonantDynamicsSettings::validate)?,
            "output_transients" => self.output_transients = decode_and_validate(value, OutputTransientsSettings::validate)?,
            _ => match value {
                Some(v) => { self.unknown.insert(key.to_string(), v); }
                None => { self.unknown.remove(key); }
            },
        }
        Ok(())
    }

    /// Snapshot all active known and extension options as an ordered map.
    pub fn to_map(&self) -> BTreeMap<String, Value> {
        let mut out = BTreeMap::new();
        for key in SYNTHESIS_OPTION_KEYS {
            if let Some(value) = self.get(key) {
                out.insert(key.to_string(), value);
            }
        }
        for (key, value) in &self.unknown {
            out.insert(key.clone(), value.clone());
        }
        out
    }

    /// Append JSON-pointer paths of preserved unknown keys inside `render_preferences`
    /// and all active option sub-objects.
    pub(crate) fn collect_unknown_keys(&self, out: &mut Vec<String>) {
        push_pointers(out, "/render_preferences", self.unknown.keys());
        if let Some(settings) = &self.synthesis {
            push_pointers(out, "/render_preferences/synthesis", settings.unknown.keys());
            if let Some(wideband) = &settings.wideband {
                push_pointers(out, "/render_preferences/synthesis/wideband", wideband.unknown.keys());
            }
            if let Some(correction) = &settings.phonetic_correction {
                push_pointers(out, "/render_preferences/synthesis/phonetic_correction", correction.unknown.keys());
            }
        }
        for (path, unknown) in [
            ("/render_preferences/vocoder_highband", self.vocoder_highband.as_ref().map(|s| &s.unknown)),
            ("/render_preferences/vocal_tract", self.vocal_tract.as_ref().map(|s| &s.unknown)),
            ("/render_preferences/model_dynamics", self.model_dynamics.as_ref().map(|s| &s.unknown)),
            ("/render_preferences/phoneme_timing", self.phoneme_timing.as_ref().map(|s| &s.unknown)),
            ("/render_preferences/consonant_dynamics", self.consonant_dynamics.as_ref().map(|s| &s.unknown)),
            ("/render_preferences/output_transients", self.output_transients.as_ref().map(|s| &s.unknown)),
        ] {
            if let Some(keys) = unknown {
                push_pointers(out, path, keys.keys());
            }
        }
    }
}

fn push_pointers<'a>(out: &mut Vec<String>, base: &str, keys: impl IntoIterator<Item = &'a String>) {
    out.extend(keys.into_iter().map(|key| {
        let key = key.replace('~', "~0").replace('/', "~1");
        format!("{base}/{key}")
    }));
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SynthesisSettings {
    #[serde(default)]
    pub vowel_balance_db: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wideband: Option<WidebandSettings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phonetic_correction: Option<PhoneticCorrectionSettings>,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidebandSettings {
    pub method: String,
    pub presence_db: f64,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhoneticCorrectionSettings {
    pub method: String,
    pub strength: f64,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VocoderHighbandSettings {
    pub method: String,
    pub strength: f64,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

/// Spectral-envelope transformation, independent of score F0 and synthesis presets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VocalTractSettings {
    pub method: String,
    pub ratio: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor_ratios: Option<[f64; 2]>,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

/// Optional model-derived attenuation of explicitly voiced vowel segments.
/// Independent of vocal-tract colour, authored pitch, and synthesis seed policy.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelDynamicsSettings {
    pub method: String,
    pub strength: f64,
    pub max_attenuation_db: f64,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

/// Score-to-phone alignment. Missing settings preserve syllable-start timing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhonemeTimingSettings {
    pub method: String,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

/// Optional attenuation of explicitly unvoiced consonants from model energy.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConsonantDynamicsSettings {
    pub method: String,
    pub strength: f64,
    pub max_attenuation_db: f64,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

/// Final reconstructed-waveform obstruent protection, independent of source energy.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutputTransientsSettings {
    pub method: String,
    pub strength: f64,
    pub max_attenuation_db: f64,
    #[serde(flatten)]
    pub unknown: Map<String, Value>,
}

fn validate_unit_strength(label: &str, method: &str, expected_method: &str, strength: f64) -> Result<(), String> {
    if method != expected_method {
        return Err(format!("unsupported {label} method {method:?}"));
    }
    if !strength.is_finite() || !(0.0..=1.0).contains(&strength) {
        return Err(format!("{label} strength must be finite and in 0..=1"));
    }
    Ok(())
}

fn validate_envelope(
    label: &str,
    method: &str,
    expected_method: &str,
    strength: f64,
    max_attenuation_db: f64,
) -> Result<(), String> {
    validate_unit_strength(label, method, expected_method, strength)?;
    if !max_attenuation_db.is_finite() || !(0.0..=12.0).contains(&max_attenuation_db) {
        return Err(format!("{label} max_attenuation_db must be finite and in 0..=12"));
    }
    Ok(())
}

impl ConsonantDynamicsSettings {
    pub fn unvoiced_model_envelope_v1() -> Self {
        Self { method: "unvoiced-model-envelope-v1".into(), strength: 0.25, max_attenuation_db: 6.0, unknown: Map::new() }
    }

    pub fn validate(&self) -> Result<(), String> {
        validate_envelope("consonant-dynamics", &self.method, "unvoiced-model-envelope-v1", self.strength, self.max_attenuation_db)
    }
}

impl OutputTransientsSettings {
    pub fn phoneme_output_envelope_v1() -> Self {
        Self { method: "phoneme-output-envelope-v1".into(), strength: 1., max_attenuation_db: 6., unknown: Map::new() }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.method != "phoneme-output-envelope-v1" || !self.strength.is_finite()
            || !(0.0..=1.0).contains(&self.strength) || !self.max_attenuation_db.is_finite()
            || !(0.0..=12.0).contains(&self.max_attenuation_db) {
            return Err("output transients require phoneme-output-envelope-v1, strength 0..1 and cap 0..12 dB".into());
        }
        Ok(())
    }
}

impl PhonemeTimingSettings {
    pub fn vowel_anchor_v1() -> Self {
        Self { method: "vowel-anchor-v1".into(), unknown: Map::new() }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.method != "vowel-anchor-v1" {
            return Err(format!("unsupported phoneme-timing method {:?}", self.method));
        }
        Ok(())
    }
}

impl ModelDynamicsSettings {
    /// An opt-in conservative preset; absent settings remain off.
    pub fn voiced_envelope_v1() -> Self {
        Self { method: "voiced-envelope-v1".into(), strength: 0.25, max_attenuation_db: 6.0, unknown: Map::new() }
    }

    pub fn validate(&self) -> Result<(), String> {
        validate_envelope("model-dynamics", &self.method, "voiced-envelope-v1", self.strength, self.max_attenuation_db)
    }
}

impl VocalTractSettings {
    pub fn bilinear_v1(ratio: f64) -> Self {
        Self { method: "bilinear-v1".into(), ratio, anchor_ratios: None, unknown: Map::new() }
    }

    pub fn anchored_warp_v1(ratio: f64, anchor_ratios: [f64; 2]) -> Self {
        Self { method: "anchored-warp-v1".into(), ratio, anchor_ratios: Some(anchor_ratios), unknown: Map::new() }
    }

    pub fn validate(&self) -> Result<(), String> {
        match self.method.as_str() {
            "bilinear-v1" if self.anchor_ratios.is_none() => {},
            "bilinear-v1" => return Err("bilinear-v1 does not accept anchor_ratios".into()),
            "anchored-warp-v1" => {
                let anchors = self.anchor_ratios.ok_or("anchored-warp-v1 requires two anchor_ratios")?;
                if anchors.iter().any(|value| !value.is_finite() || !(0.8..=1.25).contains(value)) {
                    return Err("vocal-tract anchor ratios must be finite and in 0.8..=1.25".into());
                }
            },
            _ => return Err(format!("unsupported vocal-tract method {:?}", self.method)),
        }
        if !self.ratio.is_finite() || !(0.8..=1.25).contains(&self.ratio) {
            return Err("vocal-tract ratio must be finite and in 0.8..=1.25".into());
        }
        Ok(())
    }
}

impl VocoderHighbandSettings {
    pub fn source_coherent_v1() -> Self {
        Self { method: "source-coherent-v1".into(), strength: 1.0, unknown: Map::new() }
    }

    pub fn validate(&self) -> Result<(), String> {
        validate_unit_strength("vocoder high-band", &self.method, "source-coherent-v1", self.strength)
    }
}

impl PhoneticCorrectionSettings {
    pub fn articulatory_v1() -> Self {
        Self { method: "articulatory-v1".into(), strength: 1.0, unknown: Map::new() }
    }

    pub fn validate(&self) -> Result<(), String> {
        validate_unit_strength("phonetic correction", &self.method, "articulatory-v1", self.strength)
    }
}

impl SynthesisSettings {
    pub fn native_v10() -> Self {
        Self { vowel_balance_db: 18.0, wideband: Some(WidebandSettings::native_v10()), phonetic_correction: None, unknown: Map::new() }
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.vowel_balance_db.is_finite() || !(0.0..=18.0).contains(&self.vowel_balance_db) {
            return Err("vowel_balance_db must be finite and in 0..=18".into());
        }
        if let Some(wideband) = &self.wideband {
            if wideband.method != "matched-balanced" {
                return Err(format!("unsupported wideband method {:?}", wideband.method));
            }
            if !wideband.presence_db.is_finite() || !(0.0..=24.0).contains(&wideband.presence_db) {
                return Err("wideband presence_db must be finite and in 0..=24".into());
            }
        }
        if let Some(correction) = &self.phonetic_correction {
            correction.validate()?;
        }
        Ok(())
    }
}

impl WidebandSettings {
    pub fn native_v10() -> Self {
        Self { method: "matched-balanced".into(), presence_db: 24.0, unknown: Map::new() }
    }
}
