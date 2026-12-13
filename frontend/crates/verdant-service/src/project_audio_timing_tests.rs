//! In-memory PCM markers exercise the audible sample positions. These tests
//! make no voice-model or listening-quality claim.
use super::*;
use verdant_backend::{post::TimeMap,wire::PhonemeTimingNote};
use verdant_domain::model::GainPoint;

fn policy()->AssetPolicy{AssetPolicy::new(Vec::<std::path::PathBuf>::new()).unwrap()}

fn marker_source(at_zero:bool,prefix:f64,rate:u32)->(Project,PhraseSource){
    let mut project=Project::new_empty();
    project.tempo_map[0].micro_bpm=120_000_000;
    let note=Note::new(if at_zero{0}else{project.ppq*2},project.ppq,60);
    let tempo=TempoMap::new(&project.tempo_map,project.ppq).unwrap();
    let onset=tempo.seconds_at(note.start_tick as f64);
    let duration=tempo.seconds_at(note.end_tick()as f64)-onset;
    let start_seconds=onset-prefix;
    let rendered_prefix=(prefix*200.).round()/200.;
    let rendered_end=((prefix+duration)*200.).round()/200.;
    let source_nucleus=(rendered_prefix*rate as f64).round()as usize;
    let source_end=(rendered_end*rate as f64).round()as usize;
    let mut samples=vec![0.125;source_nucleus];
    samples.extend((source_nucleus..source_end).map(|frame|0.5+(frame%17)as f32/1000.));
    let source=PhraseSource{
        track:project.tracks[0].id.clone(),start_seconds,note_ids:vec![note.id.clone()],playback_key:None,
        phoneme_timing:Some(PhonemeTimingTrace{method:"vowel-anchor-v1".into(),notes:vec![PhonemeTimingNote{
            note_id:note.id.as_str().into(),note_onset_seconds:prefix,note_end_seconds:prefix+duration,
            first_segment_index:0,nucleus_segment_index:Some(1),nucleus_delay_seconds:0.,end_segment_index:2,
            prefix_seconds:prefix,tail_trim_seconds:0.,
        }]}),
        audio:VerifiedAudio{
            path:"synthetic-phone-boundary-markers.wav".into(),sha256:"synthetic in-memory PCM markers".into(),sample_rate:rate,
            samples:samples.into(),f0_tracks:Vec::new(),
            time_map:Some(TimeMap::new(vec![0.,rendered_prefix,rendered_end],vec![0.,prefix,prefix+duration]).unwrap()),
        },
    };
    project.tracks[0].notes.push(note);project.tracks[0].refresh_index();
    (project,source)
}

#[test]
fn velocity32_pcm_nucleus_and_endpoint_use_the_absolute_output_sample_grid(){
    let prefix=0.11*2f64.sqrt();
    for rate in [44_100,48_000]{
        let (project,source)=marker_source(false,prefix,rate);
        let prepared=prepare_timeline(&project,&[source.clone()],policy(),rate,Default::default(),None).unwrap();
        assert_eq!(prepared.preroll.length,0);
        let clip=&prepared.timeline.clips[0];
        let start=signed_sample_at(source.start_seconds,rate).unwrap()as u64;
        let nucleus=rate as u64;
        let end=(rate as u64*3)/2;
        let source_nucleus=(0.155*rate as f64).round()as usize;
        let local_nucleus=(nucleus-start)as usize;
        assert_eq!(clip.start,start);
        assert_eq!(clip.start+clip.samples.len()as u64,end,"the actual PCM must end at 1.5 s, including the former missing 27 frames at 48 kHz");
        assert_eq!(prepared.timeline.length,end);
        assert!((clip.samples[local_nucleus-1]-0.125).abs()<1e-6);
        assert_eq!(&clip.samples[local_nucleus..],&source.audio.samples[source_nucleus..],"already aligned vowel samples must not be filtered again");
    }
}

#[test]
fn negative_origin_keeps_complete_preroll_and_starts_the_vowel_at_score_zero(){
    let prefix=0.11*2f64.sqrt();
    for rate in [44_100,48_000]{
        let (project,mut source)=marker_source(true,prefix,rate);
        source.playback_key=Some((0,"same verified marker digest".into()));
        let prepared=prepare_timeline(&project,&[source.clone()],policy(),rate,Default::default(),None).unwrap();
        let prefix_frames=signed_sample_at(source.start_seconds,rate).unwrap().unsigned_abs();
        assert_eq!((prepared.preroll.length,prepared.phrase_count),(prefix_frames,1));
        let lead=&prepared.preroll.clips[0];let vowel=&prepared.timeline.clips[0];
        assert_eq!((lead.start,lead.samples.len()as u64,lead.track),(0,prefix_frames,0));
        assert_eq!((vowel.start,vowel.samples.len(),vowel.track),(0,rate as usize/2,0));
        assert_eq!(prepared.timeline.length,rate as u64/2);
        let source_nucleus=(0.155*rate as f64).round()as usize;
        assert_eq!(&*vowel.samples,&source.audio.samples[source_nucleus..]);
        assert!(lead.samples.iter().all(|sample|(*sample-0.125).abs()<1e-6));
        let cached=prepare_timeline(&project,&[source.clone()],policy(),rate,prepared.phrase_pcm.for_sources(&[source],rate),None).unwrap();
        assert_eq!(&*cached.preroll.clips[0].samples,&*lead.samples,"publishing the cached full phrase must not drop or apply the prefix twice");
        assert_eq!(&*cached.timeline.clips[0].samples,&*vowel.samples);
    }
}

#[test]
fn aligned_neutral_and_untraced_pcm_use_the_original_samples(){
    for velocity in [None,Some(64)]{
        let (mut project,source)=marker_source(false,0.11,48_000);
        project.tracks[0].notes[0].pronunciation.consonant_velocity=velocity;
        let tempo=TempoMap::new(&project.tempo_map,project.ppq).unwrap();
        let notes=vec![&project.tracks[0].notes[0]];
        let aligned=prepare_phrase_pcm(&source.audio,&notes,&tempo,source.start_seconds,source.phoneme_timing.as_ref(),48_000).unwrap();
        assert!(Arc::ptr_eq(&aligned,&source.audio.samples),"aligned neutral audio must bypass filtering and allocation");
    }
    let (project,source)=marker_source(false,0.11*2f64.sqrt(),48_000);
    let tempo=TempoMap::new(&project.tempo_map,project.ppq).unwrap();
    let legacy=prepare_phrase_pcm(&source.audio,&[&project.tracks[0].notes[0]],&tempo,source.start_seconds,None,48_000).unwrap();
    assert!(Arc::ptr_eq(&legacy,&source.audio.samples),"a legacy artifact without explicit timing must keep its existing PCM clock");
}

#[test]
fn retiming_combines_rate_conversion_with_phone_boundaries_and_restores_zero_frame_gaps(){
    let (project,source)=marker_source(false,0.11*2f64.sqrt(),16_000);
    let tempo=TempoMap::new(&project.tempo_map,project.ppq).unwrap();
    for rate in [44_100,48_000]{
        let pcm=prepare_phrase_pcm(&source.audio,&[&project.tracks[0].notes[0]],&tempo,source.start_seconds,source.phoneme_timing.as_ref(),rate).unwrap();
        let start=signed_sample_at(source.start_seconds,rate).unwrap();
        let nucleus=rate as usize-start as usize;
        assert_eq!(start+pcm.len()as i64,(rate as i64*3)/2);
        assert!((pcm[nucleus-1]-0.125).abs()<1e-6);
        assert!(pcm[nucleus]>0.49,"the first vowel sample must occur at the authored beat after rate conversion");
    }
    let mut audio=source.audio;
    audio.sample_rate=48_000;
    audio.samples=[vec![0.25;4800],vec![0.75;4800]].concat().into();
    audio.time_map=Some(TimeMap::new(vec![0.,0.1,0.1,0.2],vec![0.,0.1,0.101,0.201]).unwrap());
    let origin=0.123456789;
    let (pcm,_)=retime_phrase_pcm(&audio,origin,48_000).unwrap();
    let local=|time| (signed_sample_at(origin+time,48_000).unwrap()-signed_sample_at(origin,48_000).unwrap())as usize;
    assert_eq!(pcm.len(),local(0.201));
    assert!(pcm[..local(0.1)].iter().all(|&sample|sample==0.25));
    assert!(pcm[local(0.1)..local(0.101)].iter().all(|&sample|sample==0.));
    assert!(pcm[local(0.101)..].iter().all(|&sample|sample==0.75));
}

#[test]
fn dyn_inside_a_retimed_vowel_uses_the_corrected_clock_once(){
    let (mut project,mut source)=marker_source(false,0.11*2f64.sqrt(),48_000);
    let note=&mut project.tracks[0].notes[0];
    note.curves.gain_millidecibel_points=vec![
        GainPoint{id:"quiet-onset".into(),tick:0,millidecibels:-12_000,unknown:Default::default()},
        GainPoint{id:"loud-inside-vowel".into(),tick:192,millidecibels:0,unknown:Default::default()},
    ];
    let raw=Arc::make_mut(&mut source.audio.samples);
    raw[(0.155*48_000f64).round()as usize..].fill(0.5);
    let tempo=TempoMap::new(&project.tempo_map,project.ppq).unwrap();
    let pcm=prepare_phrase_pcm(&source.audio,&[&project.tracks[0].notes[0]],&tempo,source.start_seconds,source.phoneme_timing.as_ref(),48_000).unwrap();
    let start=signed_sample_at(source.start_seconds,48_000).unwrap();
    let at=|seconds|pcm[(signed_sample_at(seconds,48_000).unwrap()-start)as usize];
    assert!((at(0.9)-0.125*10f32.powf(-12./20.)).abs()<1e-6,"the anticipatory consonant owns the incoming note's initial DYN");
    assert!((at(1.)-0.5*10f32.powf(-12./20.)).abs()<1e-6);
    assert!((at(1.05)-0.5*10f32.powf(-6./20.)).abs()<1e-6,"DYN halfway to an interior note point must not be remapped through the old acoustic clock");
    assert!((at(1.1)-0.5).abs()<1e-6);
}

#[test]
fn physical_pcm_keeps_score_clock(){
    use verdant_backend::post::PhysicalPcmClock;
    let (_,source)=marker_source(true,0.037619,48_000);
    let mut audio=source.audio;
    let origin=-0.037619;
    let clock=PhysicalPcmClock{origin_seconds:origin,rest_intervals:vec![[0.081081,0.082081]]};
    let mut map=TimeMap::new(vec![0.,0.085,0.085,0.125],vec![0.,0.081081,0.082081,0.125216]).unwrap();
    let count=clock.frame(0.125216,48_000).unwrap();
    let lo=clock.frame(0.081081,48_000).unwrap();
    let hi=clock.frame(0.082081,48_000).unwrap();
    let mut samples=(0..count).map(|i|(i as f64*std::f64::consts::TAU*440./48000.).sin()as f32).collect::<Vec<_>>();
    samples[lo..hi].fill(0.);
    audio.samples=samples.into();
    map.pcm_clock=Some(clock.clone());
    audio.time_map=Some(map);
    let (same,physical)=retime_phrase_pcm(&audio,origin,48_000).unwrap();
    assert!(Arc::ptr_eq(&same,&audio.samples),"already physical PCM must never be warped");
    assert_eq!(physical.render_seconds[1],lo as f64/48000.);
    let (converted,_)=retime_phrase_pcm(&audio,origin,44_100).unwrap();
    assert_eq!(converted.len(),clock.frame(0.125216,44_100).unwrap());
    let lo44=clock.frame(0.081081,44_100).unwrap();
    let hi44=clock.frame(0.082081,44_100).unwrap();
    assert!(converted[lo44..hi44].iter().all(|x|*x==0.));
    assert!(retime_phrase_pcm(&audio,origin+0.001,48_000).is_err());
}
